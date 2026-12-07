use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use czkawka_core::common::consts::DEFAULT_THREAD_SIZE;
use czkawka_core::common::model::{CheckingMethod, HashType};
use czkawka_core::common::progress_data::ProgressData;
use czkawka_core::common::tool_data::CommonData;
use czkawka_core::common::traits::{ResultEntry, Search};
use czkawka_core::common::{format_time, split_path, split_path_compare};
use czkawka_core::tools::duplicate::{DuplicateEntry, DuplicateFinder, DuplicateFinderParameters, Info as DuplicateInfo};
use czkawka_core::tools::empty_folder::{EmptyFolder, FolderEntry};
use humansize::{BINARY, format_size};
use log::{error, info};
use rayon::prelude::*;
use slint::{ComponentHandle, Model, SharedString, VecModel, Weak};
use sysinfo::Disks;

use crate::common::{MAX_INT_DATA_DUPLICATE_FILES, MAX_INT_DATA_EMPTY_FOLDERS, MAX_STR_DATA_DUPLICATE_FILES, MAX_STR_DATA_EMPTY_FOLDERS, split_u64_into_i32s};
use crate::connect_scan::{
    MessagesData, PlainRow, RowContent, ScanData, content_detection_from_index, flat_rows_checked, get_dt_timestamp_string, get_text_messages, grouped_rows_recommended,
    reset_selection_at_end, rows_into_model, set_common_settings,
};
use crate::settings::{collect_base_settings, collect_combo_box_settings, collect_settings};
use crate::{ActiveTab, Callabler, GuiState, MainWindow, Settings, SimpleDirEntry, SimpleTool, flk};

/// Default exclusion globs for simple mode - system areas a home user should never scan.
const SIMPLE_EXCLUDED_ITEMS: &[&str] = &[
    "*/Windows/*",
    "*/$Recycle.Bin/*",
    "*/System Volume Information/*",
    "*/Program Files/*",
    "*/Program Files (x86)/*",
    "*/ProgramData/*",
    "*/AppData/*",
];

static SIMPLE_PAUSE_FLAG: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);

fn set_simple_pause_flag(flag: Option<Arc<AtomicBool>>) {
    *SIMPLE_PAUSE_FLAG.lock().expect("Mutex poisoned") = flag;
}

fn get_simple_pause_flag() -> Option<Arc<AtomicBool>> {
    SIMPLE_PAUSE_FLAG.lock().expect("Mutex poisoned").clone()
}

pub(crate) fn connect_simple_mode(
    app: &MainWindow,
    shared_models: &Arc<Mutex<crate::SharedModels>>,
    stop_flag: &Arc<AtomicBool>,
    progress_sender: &crossbeam_channel::Sender<ProgressData>,
) {
    connect_simple_mode_toggled(app);
    connect_simple_dir_changes(app);
    connect_simple_scan(app, shared_models, stop_flag, progress_sender);
    connect_simple_result_actions(app);
}

/// Windows shell folder that opens the recycle bin in Explorer.
const OPEN_RECYCLE_BIN_COMMAND: &str = "shell:RecycleBinFolder";

fn connect_simple_mode_toggled(app: &MainWindow) {
    let weak = app.as_weak();
    app.global::<Callabler>().on_simple_mode_toggled(move || {
        let app = weak.upgrade().expect("MainWindow dropped while callback is still live");
        let settings = app.global::<Settings>();
        settings.set_simple_mode(!settings.get_simple_mode());
    });
}

fn connect_simple_dir_changes(app: &MainWindow) {
    let weak = app.as_weak();
    app.global::<Callabler>().on_simple_refresh_disks(move || {
        let app = weak.upgrade().expect("MainWindow dropped while callback is still live");
        refresh_simple_dirs(&app);
    });

    let weak = app.as_weak();
    app.global::<Callabler>().on_simple_add_dir(move || {
        let app = weak.upgrade().expect("MainWindow dropped while callback is still live");
        app.global::<GuiState>().set_file_dialog_open(true);
        let folders = rfd::FileDialog::new().pick_folders();
        app.global::<GuiState>().set_file_dialog_open(false);
        let Some(folders) = folders else {
            return;
        };
        // Window may already be closed - nothing to do then.
        let _ = weak.upgrade_in_event_loop(move |app| {
            add_manual_dirs(&app, folders);
        });
    });

    let weak = app.as_weak();
    app.global::<Callabler>().on_simple_remove_dir(move |idx| {
        let app = weak.upgrade().expect("MainWindow dropped while callback is still live");
        edit_simple_dir_row(&app, idx, |model, idx| {
            let _ = model.remove_row(idx);
        });
    });

    let weak = app.as_weak();
    app.global::<Callabler>().on_simple_toggle_dir(move |idx, checked| {
        let app = weak.upgrade().expect("MainWindow dropped while callback is still live");
        edit_simple_dir_row(&app, idx, |model, idx| {
            if let Some(mut row) = model.row_data(idx) {
                row.checked = checked;
                model.set_row_data(idx, row);
            }
        });
    });
}

fn with_simple_dirs_model(app: &MainWindow, f: impl FnOnce(&VecModel<SimpleDirEntry>)) {
    let model = app.global::<GuiState>().get_simple_dirs();
    if let Some(model) = model.as_any().downcast_ref::<VecModel<SimpleDirEntry>>() {
        f(model);
    }
}

fn edit_simple_dir_row(app: &MainWindow, idx: i32, f: impl FnOnce(&slint::VecModel<SimpleDirEntry>, usize)) {
    if idx >= 0 {
        with_simple_dirs_model(app, |model| {
            if (idx as usize) < model.row_count() {
                f(model, idx as usize);
            }
        });
    }
}

/// Lists fixed drives (Windows drive-letter roots) with space info, system drive checked by default.
fn collect_disks() -> Vec<SimpleDirEntry> {
    let mut entries = Vec::new();
    let Ok(disks) = Disks::new_with_refreshed_list() else {
        return entries;
    };
    for disk in &disks {
        let mount = disk.mount_point();
        if disk.total_space() == 0 || disk.is_removable() {
            continue;
        }
        entries.push(SimpleDirEntry {
            path: mount.to_string_lossy().to_string().into(),
            is_disk: true,
            free_space_str: format_size(disk.available_space(), BINARY).into(),
            total_space_str: format_size(disk.total_space(), BINARY).into(),
            checked: mount.to_string_lossy().to_uppercase().starts_with('C'),
        });
    }
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    entries
}

fn refresh_simple_dirs(app: &MainWindow) {
    let mut entries = collect_disks();
    // Keep manual folders (is_disk == false) and their check state across refreshes.
    let mut kept = Vec::new();
    with_simple_dirs_model(app, |model| {
        for i in 0..model.row_count() {
            if let Some(row) = model.row_data(i)
                && !row.is_disk
            {
                kept.push(row);
            }
        }
    });
    entries.extend(kept);
    app.global::<GuiState>().set_simple_dirs(slint::ModelRc::new(VecModel::from(entries)));
}

/// Called once from main.rs after the window exists - seeds the initial dir list.
pub(crate) fn init_simple_dirs(app: &MainWindow) {
    let entries = collect_disks();
    app.global::<GuiState>().set_simple_dirs(slint::ModelRc::new(VecModel::from(entries)));
}

fn add_manual_dirs(app: &MainWindow, folders: Vec<PathBuf>) {
    with_simple_dirs_model(app, |model| {
        let existing: std::collections::HashSet<String> = (0..model.row_count()).filter_map(|i| model.row_data(i)).map(|d| d.path.to_string()).collect();
        for folder in folders {
            if existing.contains(&folder.to_string_lossy().into_owned()) {
                continue;
            }
            model.push(SimpleDirEntry {
                path: folder.to_string_lossy().to_string().into(),
                is_disk: false,
                free_space_str: SharedString::new(),
                total_space_str: SharedString::new(),
                checked: true,
            });
        }
    });
}

fn get_checked_dirs(app: &MainWindow) -> Vec<PathBuf> {
    let model = app.global::<GuiState>().get_simple_dirs();
    let checked = model.iter().filter(|d| d.checked).map(|d| PathBuf::from(d.path.to_string())).collect::<Vec<_>>();
    if checked.is_empty() {
        vec![home::home_dir().unwrap_or_else(|| PathBuf::from("."))]
    } else {
        checked
    }
}

fn connect_simple_scan(app: &MainWindow, shared_models: &Arc<Mutex<crate::SharedModels>>, stop_flag: &Arc<AtomicBool>, progress_sender: &crossbeam_channel::Sender<ProgressData>) {
    let weak = app.as_weak();
    let shared_models = Arc::clone(shared_models);
    let stop_flag_scan = Arc::clone(stop_flag);
    let progress_sender_scan = progress_sender.clone();
    app.global::<Callabler>().on_simple_scan_started(move || {
        let app = weak.upgrade().expect("MainWindow dropped while callback is still live");
        let dirs = get_checked_dirs(&app);
        let simple_tool = app.global::<GuiState>().get_simple_tool();
        app.global::<GuiState>().set_simple_paused(false);
        app.set_scanning(true);
        app.set_stop_requested(false);
        app.set_text_summary_text("".into());

        let scan_data = ScanData {
            progress_sender: progress_sender_scan.clone(),
            stop_flag: Arc::clone(&stop_flag_scan),
            custom_settings: collect_settings(&app),
            basic_settings: collect_base_settings(&app),
            combo_box_items: collect_combo_box_settings(&app),
            shared_models: Arc::clone(&shared_models),
            audio_player: Arc::new(crate::audio_player::AudioPlayer::new()),
            disk_usage_content_detection: content_detection_from_index(1),
            disk_usage_ignore_excluded_items: false,
            disk_usage_ignore_excluded_directories: false,
        };

        // Fresh flags per scan; pausing resumes the core loops, stopping breaks them out.
        let pause_flag = Arc::new(AtomicBool::new(false));
        set_simple_pause_flag(Some(Arc::clone(&pause_flag)));
        stop_flag_scan.store(false, Ordering::Relaxed);

        match simple_tool {
            SimpleTool::Duplicates => scan_simple_duplicates(app.as_weak(), scan_data, dirs, pause_flag),
            SimpleTool::EmptyFolders => scan_simple_empty_folders(app.as_weak(), scan_data, dirs, pause_flag),
        }
    });

    let weak = app.as_weak();
    app.global::<Callabler>().on_simple_pause_toggled(move || {
        let app = weak.upgrade().expect("MainWindow dropped while callback is still live");
        let paused = !app.global::<GuiState>().get_simple_paused();
        app.global::<GuiState>().set_simple_paused(paused);
        if let Some(flag) = get_simple_pause_flag() {
            flag.store(paused, Ordering::Relaxed);
        }
    });

    let weak = app.as_weak();
    let stop_flag_stop = Arc::clone(stop_flag);
    app.global::<Callabler>().on_simple_scan_stopping(move || {
        let app = weak.upgrade().expect("MainWindow dropped while callback is still live");
        app.set_stop_requested(true);
        // Unpause first so paused loops can observe the stop flag.
        if let Some(flag) = get_simple_pause_flag() {
            flag.store(false, Ordering::Relaxed);
        }
        stop_flag_stop.store(true, Ordering::Relaxed);
        info!("Simple scan: stop requested");
    });
}

/// Result-page actions: per-row keep toggle, keep-all-newest, delete (via the shared trash popup).
fn connect_simple_result_actions(app: &MainWindow) {
    let weak = app.as_weak();
    app.global::<Callabler>().on_simple_toggle_result_row(move |row_idx, checked| {
        let app = weak.upgrade().expect("MainWindow dropped while callback is still live");
        if row_idx >= 0 {
            set_row_checked(&app, row_idx as usize, checked);
        }
    });

    let weak = app.as_weak();
    app.global::<Callabler>().on_simple_keep_row(move |row_idx| {
        let app = weak.upgrade().expect("MainWindow dropped while callback is still live");
        if row_idx < 0 {
            return;
        }
        keep_single_row(&app, row_idx as usize);
    });

    let weak = app.as_weak();
    app.global::<Callabler>().on_simple_keep_all_newest(move || {
        let app = weak.upgrade().expect("MainWindow dropped while callback is still live");
        // Newest row per group is spared - reuse the expert "select all except newest" logic
        // through the existing global callback (it operates on the active tab's model).
        app.global::<GuiState>().set_active_tab(crate::ActiveTab::DuplicateFiles);
        app.global::<Callabler>().invoke_select_items(crate::SelectMode::SelectAllExceptNewest);
        app.global::<GuiState>().set_active_tab(crate::ActiveTab::DuplicateFiles);
    });

    let weak = app.as_weak();
    app.global::<Callabler>().on_simple_delete_requested(move || {
        let app = weak.upgrade().expect("MainWindow dropped while callback is still live");
        // Show the shared delete-confirmation popup; the confirmed action moves items to the recycle bin.
        app.global::<GuiState>().set_active_tab(crate::ActiveTab::DuplicateFiles);
        app.invoke_show_action_popup(crate::PopupRequest::Trash, "".into());
        app.global::<GuiState>().set_active_tab(crate::ActiveTab::DuplicateFiles);
    });

    app.global::<Callabler>().on_simple_open_recycle_bin(move || {
        // Opens the Windows recycle bin shell folder.
        let _ = std::process::Command::new("explorer").arg(OPEN_RECYCLE_BIN_COMMAND).spawn();
    });

    // After a delete finishes, show the recycle-bin hint on the simple results page.
    let weak = app.as_weak();
    app.on_processing_ended(move |_summary| {
        let app = weak.upgrade().expect("MainWindow dropped while callback is still live");
        if app.global::<Settings>().get_simple_mode() {
            app.global::<GuiState>().set_simple_trash_hint_shown(true);
        }
    });
}

fn set_row_checked(app: &MainWindow, idx: usize, checked: bool) {
    let model = crate::ActiveTab::DuplicateFiles.get_tool_model(app);
    let Some(vec_model) = model.as_any().downcast_ref::<VecModel<crate::SingleMainListModel>>() else {
        return;
    };
    if let Some(mut row) = vec_model.row_data(idx)
        && !row.header_row
    {
        row.checked = checked;
        vec_model.set_row_data(idx, row);
    }
}

/// Clicked row is kept (unchecked); every other file row in its group is marked for deletion.
fn keep_single_row(app: &MainWindow, idx: usize) {
    let model = crate::ActiveTab::DuplicateFiles.get_tool_model(app);
    let row_count = model.row_count();
    if idx >= row_count {
        return;
    }
    let is_header = |i: usize| i < row_count && model.row_data(i).is_some_and(|r| r.header_row);
    let Some(group_start) = (0..=idx).rev().find(|&i| is_header(i)) else {
        return;
    };
    let mut group_end = row_count;
    for i in (group_start + 1)..row_count {
        if is_header(i) {
            group_end = i;
            break;
        }
    }
    let Some(vec_model) = model.as_any().downcast_ref::<VecModel<crate::SingleMainListModel>>() else {
        return;
    };
    for i in (group_start + 1)..group_end {
        if let Some(mut row) = vec_model.row_data(i) {
            row.checked = i != idx;
            vec_model.set_row_data(i, row);
        }
    }
}

fn scan_simple_duplicates(a: Weak<MainWindow>, sd: ScanData, dirs: Vec<PathBuf>, pause_flag: Arc<AtomicBool>) {
    thread::Builder::new()
        .stack_size(DEFAULT_THREAD_SIZE)
        .spawn(move || {
            let started = std::time::Instant::now();
            info!("Simple duplicate scan started on {} root dirs", dirs.len());
            // A panic anywhere in the scan would otherwise leave the UI stuck on
            // the "scanning" stage forever, with the stop button looking dead.
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_simple_duplicates(&sd, dirs, pause_flag)));
            match outcome {
                Ok((rows, messages_data, info, items_found, groups_number, lost_space, stopped)) => {
                    info!("Simple duplicate scan finished in {:?} (stopped={stopped})", started.elapsed());
                    // Window may already be closed - nothing to do then.
                    let _ = a.upgrade_in_event_loop(move |app| {
                        write_simple_duplicates_results(&app, rows, messages_data, info, items_found, groups_number, lost_space, stopped);
                    });
                }
                Err(panic) => {
                    let reason = panic
                        .downcast_ref::<&str>()
                        .map(|s| (*s).to_string())
                        .or_else(|| panic.downcast_ref::<String>().cloned())
                        .unwrap_or_else(|| "unknown panic".to_string());
                    let _ = a.upgrade_in_event_loop(move |app| {
                        fail_simple_scan(&app, &reason);
                    });
                }
            }
        })
        .expect("Cannot start scan thread");
}

#[allow(clippy::type_complexity)]
fn run_simple_duplicates(sd: &ScanData, dirs: Vec<PathBuf>, pause_flag: Arc<AtomicBool>) -> (Vec<PlainRow>, MessagesData, DuplicateInfo, usize, usize, u64, bool) {
    let params = DuplicateFinderParameters::new(CheckingMethod::Hash, HashType::Blake3, true, 512 * 1024, 256 * 1024, false);
    let mut tool = DuplicateFinder::new(params);
    set_common_settings(&mut tool, &sd.custom_settings, &sd.stop_flag);
    // Simple mode ignores expert-only filters: the persisted expert
    // minimum file size (16KB default) silently hides small files,
    // which reads as "no duplicates" for legit small duplicates.
    tool.set_minimal_file_size(0);
    tool.set_maximal_file_size(u64::MAX);
    tool.set_included_paths(dirs);
    tool.set_excluded_items(SIMPLE_EXCLUDED_ITEMS.iter().map(|s| s.to_string()).collect());
    tool.set_pause_flag(pause_flag);
    tool.search(&sd.stop_flag, Some(&sd.progress_sender));

    let stopped = tool.get_stopped_search();
    let mut vector = tool.get_files_sorted_by_hash().values().flatten().cloned().map(|items| (None, items)).collect::<Vec<_>>();

    for (_first, vec) in &mut vector {
        vec.par_sort_unstable_by(|a, b| split_path_compare(a.path.as_path(), b.path.as_path()));
    }
    // Newest file of every group first - it stays unchecked (recommended
    // to keep) while all older duplicates start checked for deletion.
    for (_first, vec) in &mut vector {
        vec.sort_unstable_by(|a, b| {
            b.get_modified_date()
                .cmp(&a.get_modified_date())
                .then_with(|| split_path_compare(a.path.as_path(), b.path.as_path()))
        });
    }

    let (critical, messages) = get_text_messages(&tool);
    let info = tool.get_information();
    let (items_found, groups_number, lost_space) = (info.number_of_duplicated_files_by_hash, info.number_of_groups_by_hash, info.lost_space_by_hash);
    sd.shared_models.lock().expect("Mutex poisoned").shared_duplication_state = Some(tool);

    let messages_data = MessagesData { critical, messages };
    vector.reverse();
    let rows = grouped_rows_recommended(vector, |fe| prepare_data_model_simple_duplicates(&fe));
    (rows, messages_data, info, items_found, groups_number, lost_space, stopped)
}

fn scan_simple_empty_folders(a: Weak<MainWindow>, sd: ScanData, dirs: Vec<PathBuf>, pause_flag: Arc<AtomicBool>) {
    thread::Builder::new()
        .stack_size(DEFAULT_THREAD_SIZE)
        .spawn(move || {
            let mut tool = EmptyFolder::new();
            set_common_settings(&mut tool, &sd.custom_settings, &sd.stop_flag);
            tool.set_included_paths(dirs);
            tool.set_excluded_items(SIMPLE_EXCLUDED_ITEMS.iter().map(|s| s.to_string()).collect());
            tool.set_pause_flag(pause_flag);
            tool.search(&sd.stop_flag, Some(&sd.progress_sender));

            let stopped = tool.get_stopped_search();
            let mut vector = tool.get_empty_folder_list().values().cloned().collect::<Vec<_>>();
            vector.par_sort_unstable_by(|a, b| split_path_compare(a.path.as_path(), b.path.as_path()));

            let (critical, messages) = get_text_messages(&tool);
            let info = tool.get_information();
            sd.shared_models.lock().expect("Mutex poisoned").shared_empty_folders_state = Some(tool);

            let messages_data = MessagesData { critical, messages };
            let rows = flat_rows_checked(vector, |fe| prepare_data_model_simple_empty_folders(&fe));
            // Window may already be closed - nothing to do then.
            let _ = a.upgrade_in_event_loop(move |app| {
                write_simple_empty_folders_results(&app, rows, messages_data, info, stopped);
            });
        })
        .expect("Cannot start scan thread");
}

fn prepare_data_model_simple_duplicates(fe: &DuplicateEntry) -> RowContent {
    let (directory, file) = split_path(fe.get_path());
    let data_model_str_arr: [SharedString; MAX_STR_DATA_DUPLICATE_FILES] = [
        format_size(fe.size, BINARY).into(),
        file.into(),
        directory.into(),
        get_dt_timestamp_string(fe.get_modified_date()).into(),
    ];
    let data_model_str = data_model_str_arr.to_vec();
    let modification_split = split_u64_into_i32s(fe.get_modified_date());
    let size_split = split_u64_into_i32s(fe.size);
    let data_model_int_arr: [i32; MAX_INT_DATA_DUPLICATE_FILES] = [modification_split.0, modification_split.1, size_split.0, size_split.1];
    let data_model_int = data_model_int_arr.to_vec();
    (data_model_str, data_model_int)
}

fn prepare_data_model_simple_empty_folders(fe: &FolderEntry) -> RowContent {
    let (directory, file) = split_path(&fe.path);
    let data_model_str_arr: [SharedString; MAX_STR_DATA_EMPTY_FOLDERS] = [file.into(), directory.into(), get_dt_timestamp_string(fe.get_modified_date()).into()];
    let data_model_str = data_model_str_arr.to_vec();
    let modification_split = split_u64_into_i32s(fe.get_modified_date());
    let data_model_int_arr: [i32; MAX_INT_DATA_EMPTY_FOLDERS] = [modification_split.0, modification_split.1];
    let data_model_int = data_model_int_arr.to_vec();
    (data_model_str, data_model_int)
}

// Panic fallback: the scan thread died, so nothing will ever publish results.
// Without this the UI stays on the "scanning" stage forever and the stop
// button has nothing to cancel - which is exactly how a hung scan looks.
fn fail_simple_scan(app: &MainWindow, reason: &str) {
    error!("Simple scan thread panicked: {reason}");
    app.set_scanning(false);
    app.set_processing(false);
    app.set_stop_requested(false);
    app.invoke_scan_ended(flk!("rust_scan_stopped").into());
}

fn write_simple_duplicates_results(app: &MainWindow, rows: Vec<PlainRow>, messages_data: MessagesData, info: DuplicateInfo, items_found: usize, groups: usize, lost_space: u64, stopped: bool) {
    let scanning_time_str = format_time(info.scanning_time);

    app.set_duplicate_files_model(rows_into_model(rows));
    app.set_scanning(false);
    app.set_processing(false);
    app.set_stop_requested(false);
    // A stopped scan shows partial data - entering the results stage would
    // render the "nothing found" empty card over incomplete data.
    if !stopped {
        app.global::<GuiState>().set_simple_scan_finished(true);
    }
    if let Some(critical) = messages_data.critical {
        app.invoke_scan_ended(critical.into());
    } else if stopped {
        let result_message = flk!("rust_scan_stopped");
        app.invoke_scan_ended(result_message.into());
    } else {
        let result_message = if lost_space > 0 {
            flk!(
                "rust_found_duplicate_files",
                items_found = items_found,
                groups = groups,
                size = format_size(lost_space, BINARY),
                time = scanning_time_str
            )
        } else {
            flk!(
                "rust_found_duplicate_files_no_lost_space",
                items_found = items_found,
                groups = groups,
                time = scanning_time_str
            )
        };
        app.invoke_scan_ended(result_message.into());
    }
    app.global::<GuiState>().set_info_text(messages_data.messages.into());
    app.global::<GuiState>().set_active_tab(crate::ActiveTab::DuplicateFiles);
    reset_selection_at_end(app, crate::ActiveTab::DuplicateFiles);
    // restore_selection_at_end cleared the checked counter - restore it to the
    // number of pre-checked rows (recommended deletions) written into the model.
    let checked_count = count_checked_rows(app, crate::ActiveTab::DuplicateFiles);
    crate::connect_row_selection::checker::set_number_of_enabled_items(app, ActiveTab::DuplicateFiles, checked_count);
}

fn write_simple_empty_folders_results(app: &MainWindow, rows: Vec<PlainRow>, messages_data: MessagesData, info: czkawka_core::tools::empty_folder::Info, stopped: bool) {
    let scanning_time_str = format_time(info.scanning_time);

    app.set_empty_folder_model(rows_into_model(rows));
    app.set_scanning(false);
    app.set_processing(false);
    app.set_stop_requested(false);
    if !stopped {
        app.global::<GuiState>().set_simple_scan_finished(true);
    }
    if let Some(critical) = messages_data.critical {
        app.invoke_scan_ended(critical.into());
    } else if stopped {
        let result_message = flk!("rust_scan_stopped");
        app.invoke_scan_ended(result_message.into());
    } else {
        let result_message = flk!("rust_found_empty_folders", items_found = info.number_of_empty_folders, time = scanning_time_str);
        app.invoke_scan_ended(result_message.into());
    }
    app.global::<GuiState>().set_info_text(messages_data.messages.into());
    app.global::<GuiState>().set_active_tab(crate::ActiveTab::EmptyFolders);
    reset_selection_at_end(app, crate::ActiveTab::EmptyFolders);
    // reset_selection_at_end cleared the checked counter - restore it to the
    // number of pre-checked rows (all empty folders start checked for deletion).
    let checked_count = count_checked_rows(app, crate::ActiveTab::EmptyFolders);
    crate::connect_row_selection::checker::set_number_of_enabled_items(app, ActiveTab::EmptyFolders, checked_count);
}

/// Counts checked rows in the current tool model - used to sync the checked
/// counter after pre-checked results are written.
fn count_checked_rows(app: &MainWindow, active_tab: ActiveTab) -> u64 {
    let model = active_tab.get_tool_model(app);
    model
        .iter()
        .filter(|row| row.checked && !row.header_row)
        .count() as u64
}
