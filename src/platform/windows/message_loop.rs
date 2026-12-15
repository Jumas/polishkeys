use crate::errors::{AppError, Result};
use std::os::windows::io::AsRawHandle;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use windows_sys::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::INFINITE;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW,
    PostQuitMessage, QS_ALLINPUT, TranslateMessage, WM_QUIT,
};

static JOB_RUNNING: AtomicBool = AtomicBool::new(false);

pub fn run() -> Result<()> {
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    loop {
        let ret = unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) };
        if ret == 0 {
            // WM_QUIT received
            break;
        } else if ret == -1 {
            return Err(AppError::last_os_error("GetMessageW failed"));
        } else {
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
    Ok(())
}

/// Runs `job` on a worker thread and dispatches messages until it ends.
/// Returns None if another job still runs.
///
/// The keyboard hook runs on this thread. Windows removes a low-level hook
/// that does not answer in time, for example while a UAC prompt waits.
pub fn run_pumping<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    if JOB_RUNNING.swap(true, Ordering::AcqRel) {
        return None;
    }
    let worker = std::thread::spawn(job);
    let handle = worker.as_raw_handle() as HANDLE;
    let mut quit_code = None;
    loop {
        let ret = unsafe { MsgWaitForMultipleObjects(1, &handle, 0, INFINITE, QS_ALLINPUT) };
        // Anything else means the thread ended or the wait failed.
        if ret != WAIT_OBJECT_0 + 1 {
            break;
        }
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        while unsafe { PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) } != 0 {
            if msg.message == WM_QUIT {
                quit_code = Some(msg.wParam as i32);
                continue;
            }
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
    let result = worker.join().ok();
    JOB_RUNNING.store(false, Ordering::Release);
    // The main loop must still see an Exit chosen during the job.
    if let Some(code) = quit_code {
        unsafe { PostQuitMessage(code) };
    }
    result
}
