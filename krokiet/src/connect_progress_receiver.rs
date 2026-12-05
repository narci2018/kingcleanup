use std::thread;
use std::time::{Duration, Instant};

use crossbeam_channel::Receiver;
use czkawka_core::common::progress_data::ProgressData;
use slint::ComponentHandle;

use crate::{MainWindow, ProgressToSend};

// A scan of a large tree can emit thousands of progress messages per second.
// Forwarding every message into the Slint event loop floods it with property
// writes and re-renders, starving user input. Coalesce them: keep only the
// newest message and wake the UI at a fixed ~10 Hz.
const PROGRESS_UI_INTERVAL: Duration = Duration::from_millis(100);

pub(crate) fn connect_progress_gathering(app: &MainWindow, progress_receiver: Receiver<ProgressData>) {
    let a = app.as_weak();

    thread::spawn(move || {
        loop {
            let Ok(mut progress_data) = progress_receiver.recv() else {
                return; // Channel closed, so exit the thread since app closing
            };

            // Drain everything queued behind the first message, keeping only
            // the freshest snapshot; a closed channel after a scan ends must
            // still flush the final message below.
            while let Ok(newer) = progress_receiver.try_recv() {
                progress_data = newer;
            }

            let deadline = Instant::now() + PROGRESS_UI_INTERVAL;
            loop {
                match progress_receiver.recv_deadline(deadline) {
                    Ok(newer) => progress_data = newer,
                    Err(crossbeam_channel::RecvTimeoutError::Timeout) => break,
                    Err(crossbeam_channel::RecvTimeoutError::Disconnected) => {
                        // Flush the last snapshot before the sender side died.
                        break;
                    }
                }
            }

            let data = progress_data;
            if a.upgrade_in_event_loop(move |app| {
                let display = data.to_display();
                app.set_progress_datas(ProgressToSend {
                    all_progress: display.all_progress,
                    current_progress: display.current_progress.unwrap_or(-1),
                    current_progress_size: display.current_progress_size.unwrap_or(-1),
                    step_name: display.label.into(),
                });
            })
            .is_err()
            {
                return; // App window gone - stop the thread
            }
        }
    });
}
