// Release builds run from the tray without a console window.
// Debug builds keep the console for logs and Ctrl+C.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use polishkeys::app::App;
use polishkeys::config;
use polishkeys::logging;
use polishkeys::platform;
use std::process;

fn main() {
    let config = config::load();
    logging::init(config.log_level);

    #[cfg(target_os = "windows")]
    let Some(instance) = platform::windows::acquire_single_instance() else {
        log::info!("Another instance is already running, exiting.");
        return;
    };

    // Without elevation the hook misses input to elevated windows.
    // The autostart task can start this exe elevated without a UAC prompt.
    #[cfg(target_os = "windows")]
    let instance =
        if !platform::windows::is_elevated() && platform::windows::startup_task::is_registered() {
            drop(instance);
            if platform::windows::startup_task::run() {
                log::info!("Restarted elevated through the autostart task.");
                return;
            }
            match platform::windows::acquire_single_instance() {
                Some(instance) => instance,
                None => return,
            }
        } else {
            instance
        };

    #[cfg(target_os = "windows")]
    let backend = Box::new(platform::windows::WindowsBackend::new());

    #[cfg(not(target_os = "windows"))]
    compile_error!("Currently only Windows is supported in this build.");

    let mut app = App::new(config, backend);

    // Get the ID of the main thread so we can send WM_QUIT to its message queue.
    #[cfg(target_os = "windows")]
    let main_thread_id = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };

    // Set up a simple Ctrl+C handler for graceful shutdown on Windows console
    ctrlc::set_handler(move || {
        log::info!("Received Ctrl+C, exiting...");
        #[cfg(target_os = "windows")]
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::PostThreadMessageW(
                main_thread_id,
                windows_sys::Win32::UI::WindowsAndMessaging::WM_QUIT,
                0,
                0,
            );
        }
    })
    .unwrap_or_else(|e| log::warn!("Error setting Ctrl-C handler: {}", e));

    if let Err(e) = app.run() {
        log::error!("Application error: {}", e);
        process::exit(1);
    }

    // Release the mutex first, or the elevated instance exits as a duplicate.
    #[cfg(target_os = "windows")]
    if platform::windows::autostart::restart_requested() {
        drop(instance);
        platform::windows::startup_task::run();
    }
}
