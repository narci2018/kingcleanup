// Remove console window in Windows OS
#![windows_subsystem = "windows"]
#![allow(clippy::allow_attributes)]
#![allow(clippy::indexing_slicing)]

use std::process;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, unbounded};
use czkawka_core::common::basic_gui_cli::process_cli_args;
use czkawka_core::common::config_cache_path::{print_infos_and_warnings, set_config_cache_path};
use czkawka_core::common::ffmpeg_utils::{check_if_ffprobe_ffmpeg_exists, get_working_hardware_encoders};
use czkawka_core::common::image::register_image_decoding_hooks;
use czkawka_core::common::logger::{filtering_messages, print_version_mode, setup_logger};
use czkawka_core::common::progress_data::ProgressData;
use czkawka_core::tools::video_optimizer::HardwareEncoder;
use file_actions::connect_clean_exif::connect_clean;
use file_actions::connect_delete::{connect_delete_button, connect_trash_button};
use file_actions::connect_hardlink::connect_hardlink;
use file_actions::connect_move::connect_move;
use file_actions::connect_optimize_video::connect_optimize_video;
use file_actions::connect_rename::connect_rename;
use file_actions::connect_symlink::connect_symlink;
use log::{error, info};
use slint::{Timer, TimerMode, VecModel};

use crate::clear_outdated_video_thumbnails::clear_outdated_video_thumbnails;
use crate::common::{check_if_all_included_dirs_are_referenced, check_if_there_are_any_included_folders};
use crate::connect_build_info::{apply_build_info, connect_build_info, start_build_info_background_probes};
use crate::connect_clean_cache::connect_clean_cache;
use crate::connect_compare::connect_compare;
use crate::connect_directories_changes::connect_add_remove_directories;
use crate::connect_open::connect_open_items;
use crate::connect_progress_receiver::connect_progress_gathering;
use crate::connect_row_selection::connect_row_selections;
use crate::connect_save::connect_save;
use crate::connect_scan::connect_scan_button;
use crate::connect_select::connect_select;
use crate::connect_show_confirmation::connect_show_confirmation;
use crate::connect_show_preview::connect_show_preview;
use crate::connect_simple::connect_simple_mode;
use crate::connect_sort::{connect_sort, connect_sort_column};
use crate::connect_stop::connect_stop_button;
use crate::connect_tab_changed::connect_tab_changed;
use crate::connect_translation::connect_translations;
use crate::create_calculate_task_size::create_calculate_task_size;
use crate::disk_usage::connect_disk_usage;
use crate::help::connect_help;
use crate::save_on_exit::SaveOnExit;
use crate::set_initial_gui_info::set_initial_gui_infos;
use crate::set_initial_scroll_list_data_indexes::set_initial_scroll_list_data_indexes;
// TODO - at start this should be used, to be sure that rust models are in sync with slint models
// currently I need to do this manually - https://github.com/slint-ui/slint/issues/7632
// use crate::set_initial_gui_info::set_initial_gui_infos;
use crate::settings::{connect_changing_settings_preset, create_default_settings_files, load_initial_settings_from_file, save_all_settings_to_file, set_initial_settings_to_gui};
use crate::shared_models::SharedModels;
use crate::tools_visibility::connect_tools_visibility;

mod audio_player;
mod clear_outdated_video_thumbnails;
mod common;
mod connect_build_info;
mod connect_clean_cache;
mod connect_compare;
mod connect_directories_changes;
mod connect_open;
mod connect_progress_receiver;
mod connect_rfd;
mod connect_row_selection;
mod connect_save;
mod connect_scan;
mod connect_select;
mod connect_show_confirmation;
mod connect_show_preview;
mod connect_simple;
mod connect_sort;
mod connect_stop;
mod connect_tab_changed;
mod connect_translation;
mod create_calculate_task_size;
mod disk_usage;
mod file_actions;
mod gpu_info;
mod help;
mod localizer_krokiet;
#[cfg(target_os = "macos")]
mod macos_path;
mod model_operations;
mod notification_manager;
mod renderer_selection;
mod save_on_exit;
mod set_initial_gui_info;
mod set_initial_scroll_list_data_indexes;
mod settings;
mod shared_models;
mod simpler_model;
#[cfg(test)]
mod test_common;
mod tools_visibility;

// Slint's generated code triggers many clippy lints (unwrap_used, indexing_slicing, ...)
// that we enforce ourselves but cannot influence in third-party generated code.
#[allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction, clippy::cargo, unused_qualifications)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

fn main() {
    #[cfg(target_os = "macos")]
    macos_path::add_homebrew_to_path();
    #[cfg(target_os = "macos")]
    notification_manager::set_macos_notification_sender();
    renderer_selection::apply_preferred_renderer();
    register_image_decoding_hooks();
    let config_cache_path_set_result = set_config_cache_path("Czkawka", "Krokiet");
    let cli_args = process_cli_args("Krokiet", "krokiet_gui", std::env::args().skip(1).collect());

    let (base_settings, custom_settings, preset_to_load) = load_initial_settings_from_file(cli_args.as_ref());
    if base_settings.use_manual_application_scale {
        // SAFETY:
        // set_var is safe when using on single threaded context
        unsafe {
            std::env::set_var("SLINT_SCALE_FACTOR", format!("{:.2}", base_settings.manual_application_scale));
        }
    }

    setup_logger(false, "krokiet", filtering_messages);
    print_version_mode("Krokiet");
    print_infos_and_warnings(config_cache_path_set_result.infos, config_cache_path_set_result.warnings);
    print_krokiet_features();
    gpu_info::log_session_info();

    create_default_settings_files();

    let save_on_exit = SaveOnExit::default();
    #[cfg(target_os = "macos")]
    if let Err(e) = save_on_exit::install_quit_hook(&save_on_exit) {
        error!("Error during selecting Slint backend: {e}");
        if let Some(exit_code) = renderer_selection::restart_with_next_renderer() {
            process::exit(exit_code);
        }
        show_critical_error(e.to_string());
        return;
    }

    let app = match MainWindow::new() {
        Ok(app) => app,
        Err(e) => {
            error!("Error during creating main window: {e}");
            if let Some(exit_code) = renderer_selection::restart_with_next_renderer() {
                process::exit(exit_code);
            }
            show_critical_error(e.to_string());
            return;
        }
    };

    gpu_info::log_graphics_info_on_renderer_setup(app.window());

    #[cfg(feature = "audio")]
    app.global::<GuiState>().set_audio_feature_enabled(true);

    app.global::<GuiState>().set_notifications_feature_enabled(true);

    let (progress_sender, progress_receiver): (Sender<ProgressData>, Receiver<ProgressData>) = unbounded();
    let stop_flag: Arc<AtomicBool> = Arc::default();

    zeroing_all_models(&app);

    let shared_models = SharedModels::new_shared();

    // Create audio player for scan completion notifications
    let audio_player = Arc::new(crate::audio_player::AudioPlayer::new());

    set_initial_gui_infos(&app);

    set_initial_scroll_list_data_indexes(&app);

    let original_preset_idx = base_settings.default_preset;
    let cli_tool = cli_args.as_ref().and_then(|c| c.tool);
    let cli_start_scan = cli_args.as_ref().is_some_and(|c| c.start_scan);
    let cli_exit_after_scan = cli_args.as_ref().is_some_and(|c| c.exit_after_scan);
    let explicit_cli_preset_used = cli_args.as_ref().is_some_and(|c| c.preset.is_some());
    set_initial_settings_to_gui(&app, &base_settings, &custom_settings, cli_args, preset_to_load);

    if let Some(tool) = cli_tool {
        app.global::<GuiState>().set_active_tab(ActiveTab::from_tool_type(tool));
        app.global::<Callabler>().invoke_tab_changed();
    }

    if cli_start_scan && (!check_if_there_are_any_included_folders(&app) || check_if_all_included_dirs_are_referenced(&app)) {
        error!("Cannot start the requested scan: no included folders are configured, or all included folders are marked as referenced.");
        process::exit(1);
    }

    update_available_hardware_encoders(&app);
    apply_build_info(&app);
    connect_build_info(&app);
    start_build_info_background_probes(&app);

    connect_delete_button(&app, progress_sender.clone(), stop_flag.clone());
    connect_trash_button(&app, progress_sender.clone(), stop_flag.clone());
    connect_scan_button(&app, progress_sender.clone(), stop_flag.clone(), Arc::clone(&shared_models), Arc::clone(&audio_player));
    connect_simple_mode(&app, &shared_models, &stop_flag, &progress_sender);
    connect_simple::init_simple_dirs(&app);
    connect_disk_usage(&app, Arc::clone(&shared_models));
    connect_stop_button(&app, stop_flag.clone());
    connect_open_items(&app);
    connect_progress_gathering(&app, progress_receiver);
    connect_add_remove_directories(&app);
    connect_show_preview(&app, Arc::clone(&shared_models));
    connect_compare(&app, Arc::clone(&shared_models));
    connect_translations(&app);
    connect_tools_visibility(&app);
    connect_help(&app);
    connect_changing_settings_preset(&app);
    connect_select(&app, &shared_models);
    connect_move(&app, progress_sender.clone(), stop_flag.clone());
    connect_rename(&app, progress_sender.clone(), stop_flag.clone());
    connect_optimize_video(&app, progress_sender.clone(), stop_flag.clone());
    connect_clean(&app, progress_sender.clone(), stop_flag.clone());
    connect_hardlink(&app, progress_sender.clone(), stop_flag.clone());
    connect_symlink(&app, progress_sender, stop_flag);
    connect_save(&app, Arc::clone(&shared_models));
    connect_row_selections(&app);
    connect_sort(&app);
    connect_sort_column(&app);
    let (task_sender, task_receiver) = std::sync::mpsc::channel();
    connect_tab_changed(&app, task_sender.clone());
    create_calculate_task_size(task_receiver);
    connect_clean_cache(&app, task_sender);
    connect_show_confirmation(&app, Arc::clone(&shared_models));

    clear_outdated_video_thumbnails(&app);

    // Popups gather their size, after starting/closing popup at least once
    // This is simpler solution, than setting sizes of popups manually for each language
    app.invoke_initialize_popup_sizes();

    let _exit_after_scan_timer = cli_exit_after_scan.then(|| {
        let weak = app.as_weak();
        let timer = Timer::default();
        timer.start(TimerMode::Repeated, Duration::from_millis(200), move || {
            let Some(app) = weak.upgrade() else { return };
            if !app.get_scanning() {
                slint::quit_event_loop().expect("event loop must be running while this timer fires");
            }
        });
        timer
    });

    if cli_start_scan {
        app.set_scanning(true);
        app.set_text_summary_text(app.global::<Translations>().get_searching_text());
        let active_tab = app.global::<GuiState>().get_active_tab();
        app.invoke_scan_starting(active_tab);
    }

    let app_weak = app.as_weak();
    app.global::<Callabler>().on_quit_app(move || {
        // Settings are persisted by the save_on_exit hook that runs after app.run() returns.
        slint::quit_event_loop().expect("event loop must still be running when the user closes the window");
    });

    // Bottom-right resize grip (no-frame window has no OS resize borders).
    #[cfg(target_os = "windows")]
    {
        let app_weak_resize = app_weak.clone();
        app.global::<Callabler>().on_window_resize(move |width, height| {
        use raw_window_handle::HasWindowHandle;
        let Some(app) = app_weak_resize.upgrade() else { return };
        let window_handle = app.window().window_handle();
        let Ok(handle) = window_handle.window_handle() else { return };
        let raw_window_handle::RawWindowHandle::Win32(win) = handle.as_raw() else { return };
        const SWP_NOMOVE: u32 = windows_sys::Win32::UI::WindowsAndMessaging::SWP_NOMOVE;
        const SWP_NOZORDER: u32 = windows_sys::Win32::UI::WindowsAndMessaging::SWP_NOZORDER;
        const SWP_NOACTIVATE: u32 = windows_sys::Win32::UI::WindowsAndMessaging::SWP_NOACTIVATE;
        let scale = app.window().scale_factor() as f64;
        // Clamped in Slint; keep the guard here too since the grip lives in UI code.
        let (w, h) = (width as f64 * scale, height as f64 * scale);
        let (w, h) = (w.max(380.0).min(16000.0), h.max(300.0).min(16000.0));
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::SetWindowPos(
                win.hwnd.get() as *mut core::ffi::c_void,
                core::ptr::null_mut(),
                0,
                0,
                w as i32,
                h as i32,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    });
    }

    // Title-bar drag: the Slint side reports a press with the cursor position
    // inside the window; from there a timer polls GetCursorPos and moves the
    // window so the grab point stays under the cursor. Polling (instead of an
    // OS modal drag loop) survives the pointer leaving the window and leaves
    // the Slint event loop fully responsive. Left OR right button both drag
    // (the tick polls whichever button started the drag). Dragging a
    // maximized window follows the native convention: moving past a small
    // threshold restores the window and keeps dragging it under the cursor.
    // drag_state and drag_timer are bound OUTSIDE the cfg block below on
    // purpose: dropping a Slint Timer removes it from the event loop (impl
    // Drop in i-slint-core timers.rs). A timer scoped to the block died the
    // moment the block ended - before app.run() started - so the drag tick
    // never fired and the window could not be moved.
    #[cfg(target_os = "windows")]
    let drag_state: Rc<RefCell<Option<(*mut core::ffi::c_void, f64, f64, u32, bool)>>> = Rc::new(RefCell::new(None));
    #[cfg(target_os = "windows")]
    let drag_timer = Rc::new(Timer::default());
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::Foundation::{POINT, RECT};
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetCursorPos, GetSystemMetrics, GetWindowRect, SetWindowPos, ShowWindow,
            SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
            SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SW_RESTORE,
        };

        let app_weak_drag = app_weak.clone();
        // Drag diagnostics: append-only log in %TEMP% proving at runtime that
        // the tick fires and presses arrive (the release build has no console).
        static DRAG_TICK_LOGGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        fn drag_diag_log(msg: &str) {
            use std::io::Write as _;
            let path = std::env::temp_dir().join("krokiet_drag_diag.log");
            if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
                let ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                let _ = writeln!(file, "[{ts}ms] {msg}");
            }
        }
        // Frameless windows lack the native guard that keeps at least part of
        // the caption grabbable. Without this clamp a drag past the top edge of
        // the virtual screen strands the window with no handle to recover it.
        fn clamp_drag_pos(raw_x: f64, raw_y: f64, w: i32, h: i32) -> (i32, i32) {
            unsafe {
                let vx = GetSystemMetrics(SM_XVIRTUALSCREEN) as f64;
                let vy = GetSystemMetrics(SM_YVIRTUALSCREEN) as f64;
                let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN) as f64;
                let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN) as f64;
                let keep_x = 120.0;
                let min_x = vx - w as f64 + keep_x;
                let max_x = vx + vw - keep_x;
                let x = if min_x > max_x { (min_x + max_x) / 2.0 } else { raw_x.clamp(min_x, max_x) };
                // Keep the whole 46px title bar inside the virtual screen.
                let min_y = vy;
                let max_y = vy + vh - 60.0;
                let y = if min_y > max_y { min_y } else { raw_y.clamp(min_y, max_y) };
                if (x - raw_x).abs() > 0.5 || (y - raw_y).abs() > 0.5 {
                    drag_diag_log(&format!(
                        "CLAMP_HIT: raw=({raw_x:.0},{raw_y:.0}) clamped=({x:.0},{y:.0})"
                    ));
                }
                (x.round() as i32, y.round() as i32)
            }
        }
        {
            let app_weak_tick = app_weak_drag.clone();
            let drag_state_tick = drag_state.clone();
            drag_timer.start(TimerMode::Repeated, Duration::from_millis(16), move || {
                // Persistent timer: started once and never stopped. Idle ticks
                // (no drag in progress) cost a single RefCell borrow. Stopping
                // the timer on release would leave no way to restart it, since
                // on_window_title_drag only flips the state.
                if !DRAG_TICK_LOGGED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                    drag_diag_log("TICK_FIRST: drag timer tick fired (timer alive in event loop)");
                }
                let Some((hwnd, off_x, off_y, button, from_maximized)) = *drag_state_tick.borrow() else { return };
                static DRAG_ACTIVE_LOGGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
                if !DRAG_ACTIVE_LOGGED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                    drag_diag_log("TICK_ACTIVE: drag state present, polling button");
                }
                let vk = if button == 2 { VK_RBUTTON } else { VK_LBUTTON };
                let released = (unsafe { GetAsyncKeyState(vk as i32) } as u16 & 0x8000) == 0;
                if released {
                    // Button released - drag finished. Clear the state; the
                    // timer keeps ticking harmlessly until next drag.
                    *drag_state_tick.borrow_mut() = None;
                    return;
                }
                let Some(app) = app_weak_tick.upgrade() else {
                    *drag_state_tick.borrow_mut() = None;
                    return;
                };
                let mut cursor = POINT { x: 0, y: 0 };
                unsafe {
                    if GetCursorPos(&mut cursor) == 0 {
                        return;
                    }
                }
                let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                unsafe {
                    if GetWindowRect(hwnd, &mut rect) == 0 {
                        return;
                    }
                }
                if app.window().is_maximized() {
                    // Native convention: a maximized window stays put while
                    // the press is a plain click; once the cursor travels past
                    // a small threshold the window restores to its normal size
                    // and keeps following the cursor.
                    if !from_maximized {
                        // Drag started before a double-click maximize toggle
                        // fired - never move a window being double-clicked.
                        return;
                    }
                    let moved_x = cursor.x as f64 - (rect.left as f64 + off_x);
                    let moved_y = cursor.y as f64 - (rect.top as f64 + off_y);
                    if moved_x.hypot(moved_y) <= 6.0 {
                        return;
                    }
                    // Grab point position as a ratio of the maximized width,
                    // re-applied to the restored width (native behavior).
                    let grab_ratio = if rect.right > rect.left {
                        (off_x / (rect.right - rect.left) as f64).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    unsafe {
                        ShowWindow(hwnd, SW_RESTORE);
                    }
                    let mut restored = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                    unsafe {
                        if GetWindowRect(hwnd, &mut restored) == 0 {
                            *drag_state_tick.borrow_mut() = None;
                            return;
                        }
                    }
                    let restored_w = (restored.right - restored.left) as f64;
                    let restored_h = (restored.bottom - restored.top) as f64;
                    let new_off_x = grab_ratio * restored_w;
                    let new_off_y = off_y.min(restored_h);
                    let (pos_x, pos_y) = clamp_drag_pos(
                        cursor.x as f64 - new_off_x,
                        cursor.y as f64 - new_off_y,
                        restored.right - restored.left,
                        restored.bottom - restored.top,
                    );
                    unsafe {
                        SetWindowPos(
                            hwnd,
                            core::ptr::null_mut(),
                            pos_x,
                            pos_y,
                            0,
                            0,
                            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                        );
                    }
                    *drag_state_tick.borrow_mut() = Some((hwnd, new_off_x, new_off_y, button, false));
                    return;
                }
                let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                unsafe {
                    if GetWindowRect(hwnd, &mut rect) == 0 { return; }
                }
                let (pos_x, pos_y) = clamp_drag_pos(
                    cursor.x as f64 - off_x,
                    cursor.y as f64 - off_y,
                    rect.right - rect.left,
                    rect.bottom - rect.top,
                );
                unsafe {
                    SetWindowPos(
                        hwnd,
                        core::ptr::null_mut(),
                        pos_x,
                        pos_y,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
            });
        }
        app.global::<Callabler>().on_window_title_drag(move |grab_x, grab_y, button| {
            use raw_window_handle::HasWindowHandle;
            drag_diag_log(&format!("CB_ENTER: window_title_drag x={grab_x} y={grab_y} button={button}"));
            let Some(app) = app_weak_drag.upgrade() else {
                drag_diag_log("CB_EXIT: app upgrade failed");
                return;
            };
            let window_handle = app.window().window_handle();
            let Ok(handle) = window_handle.window_handle() else {
                drag_diag_log("CB_EXIT: window_handle unavailable");
                return;
            };
            let raw_window_handle::RawWindowHandle::Win32(win) = handle.as_raw() else {
                drag_diag_log("CB_EXIT: not a Win32 handle");
                return;
            };
            let hwnd = win.hwnd.get() as *mut core::ffi::c_void;
            let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            unsafe {
                if GetWindowRect(hwnd, &mut rect) == 0 {
                    drag_diag_log("CB_EXIT: GetWindowRect failed");
                    return;
                }
            }
            let scale = app.window().scale_factor() as f64;
            let off_x = rect.left as f64 + grab_x as f64 * scale;
            let off_y = rect.top as f64 + grab_y as f64 * scale;
            let maximized = app.window().is_maximized();
            *drag_state.borrow_mut() = Some((hwnd, off_x, off_y, button as u32, maximized));
            drag_diag_log(&format!(
                "CB_STATE_SET: x={grab_x:.0} y={grab_y:.0} hwnd={hwnd:p} off=({off_x:.0},{off_y:.0}) button={button} maximized={maximized} (y>=46 => whole-window drag)"
            ));
        });
    }

    save_on_exit.set(move || {
        let app = app_weak.upgrade().expect("MainWindow dropped before settings were saved");
        save_all_settings_to_file(&app, original_preset_idx, explicit_cli_preset_used);
    });

    // A bad window position saved by an earlier frameless build (e.g. title
    // bar off the top of the screen) would otherwise be restored verbatim and
    // strand the window with nothing grabbable. Pull it back into the virtual
    // screen before the event loop starts.
    #[cfg(target_os = "windows")]
    {
        use raw_window_handle::HasWindowHandle;
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetSystemMetrics, GetWindowRect, SetWindowPos, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
            SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
        };
        let wh = app.window().window_handle();
        if let Ok(handle) = wh.window_handle() {
            if let raw_window_handle::RawWindowHandle::Win32(win) = handle.as_raw() {
                let hwnd = win.hwnd.get() as *mut core::ffi::c_void;
                let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                unsafe {
                    if GetWindowRect(hwnd, &mut rect) != 0 {
                        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
                        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
                        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
                        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
                        let w = rect.right - rect.left;
                        let h = rect.bottom - rect.top;
                        let keep_x = 120;
                        let min_x = vx - w + keep_x;
                        let max_x = vx + vw - keep_x;
                        let min_y = vy;
                        let max_y = vy + vh - 60;
                        let x = if min_x > max_x { (min_x + max_x) / 2 } else { rect.left.clamp(min_x, max_x) };
                        let y = if min_y > max_y { min_y } else { rect.top.clamp(min_y, max_y) };
                        if x != rect.left || y != rect.top {
                            SetWindowPos(hwnd, core::ptr::null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
                        }
                    }
                }
            }
        }
    }

    match app.run() {
        Ok(()) => save_on_exit.run(),
        Err(e) => {
            error!("Error during running the application: {e}");
            show_critical_error(e.to_string());
        }
    }
    notification_manager::wait_for_pending_notifications();
}

pub fn show_critical_error(error: String) {
    rfd::MessageDialog::new()
        .set_title(flk!("rust_init_error_title"))
        .set_description(&flk!("rust_init_error_message", error_message = error))
        .show();
}

pub(crate) fn zeroing_all_models(app: &MainWindow) {
    app.set_empty_folder_model(Rc::new(VecModel::default()).into());
    app.set_empty_files_model(Rc::new(VecModel::default()).into());
    app.set_similar_images_model(Rc::new(VecModel::default()).into());
    app.set_duplicate_files_model(Rc::new(VecModel::default()).into());
    app.set_similar_music_model(Rc::new(VecModel::default()).into());
    app.set_big_files_model(Rc::new(VecModel::default()).into());
    app.set_bad_extensions_model(Rc::new(VecModel::default()).into());
    app.set_bad_names_model(Rc::new(VecModel::default()).into());
    app.set_broken_files_model(Rc::new(VecModel::default()).into());
    app.set_similar_videos_model(Rc::new(VecModel::default()).into());
    app.set_invalid_symlinks_model(Rc::new(VecModel::default()).into());
    app.set_temporary_files_model(Rc::new(VecModel::default()).into());
    app.set_video_optimizer_model(Rc::new(VecModel::default()).into());
}

#[allow(clippy::allow_attributes)]
#[allow(unfulfilled_lint_expectations)] // Happens only on release build
#[expect(clippy::vec_init_then_push)]
#[expect(unused_mut)]
pub(crate) fn print_available_hw_accelerations() {
    let hw_accels = czkawka_core::common::ffmpeg_utils::get_available_hw_accelerations();
    info!("Available HW accelerations({}): [{}]", hw_accels.len(), hw_accels.join(", "));
}

/// Probe which hardware encoders actually work on this machine and restrict the combo-box
/// model to those. Runs in a background thread with per-encoder timeouts so driver issues
/// or device initialization problems cannot stall the event loop. If ffmpeg is absent the
/// default hardcoded list is kept.
fn update_available_hardware_encoders(app: &MainWindow) {
    let settings = app.global::<Settings>();
    let current_value = settings.get_video_optimizer_sub_hardware_encoder_value().to_string();

    let app_weak = app.as_weak();
    std::thread::spawn(move || {
        print_available_hw_accelerations();
        if !check_if_ffprobe_ffmpeg_exists() {
            return;
        }
        let working = get_working_hardware_encoders();
        info!(
            "Working HW encoders({}): [{}]",
            working.len(),
            working.iter().map(|e| e.as_display_name()).collect::<Vec<_>>().join(", ")
        );

        let _ = slint::invoke_from_event_loop(move || {
            let Some(app) = app_weak.upgrade() else { return };
            let settings = app.global::<Settings>();
            let current_encoder = current_value.to_lowercase().parse::<HardwareEncoder>().unwrap_or_default();

            let all_encoders: Vec<HardwareEncoder> = std::iter::once(HardwareEncoder::None).chain(working).collect();
            let new_index = all_encoders.iter().position(|&e| e == current_encoder).unwrap_or(0) as i32;
            let config: Vec<slint::SharedString> = all_encoders.iter().map(|e| slint::SharedString::from(e.as_display_name())).collect();

            settings.set_video_optimizer_sub_hardware_encoder_config(Rc::new(VecModel::from(config)).into());
            settings.set_video_optimizer_sub_hardware_encoder_index(new_index);
        });
    });
}

#[allow(clippy::allow_attributes)]
#[allow(clippy::vec_init_then_push)]
pub(crate) fn print_krokiet_features() {
    let mut features: Vec<&str> = Vec::new();

    #[cfg(feature = "audio")]
    features.push("audio");
    #[cfg(feature = "software")]
    features.push("software");
    #[cfg(feature = "femtovg")]
    features.push("femtovg");
    #[cfg(feature = "winit_femtovg")]
    features.push("winit_femtovg");
    #[cfg(feature = "winit_software")]
    features.push("winit_software");
    #[cfg(feature = "femtovg_wgpu")]
    features.push("femtovg_wgpu");
    #[cfg(feature = "vello")]
    features.push("vello");

    info!("Krokiet features({}): [{}]", features.len(), features.join(", "));
}
