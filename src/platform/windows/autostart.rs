//! Autostart: the first-run prompt and the tray On/Off actions.

use super::message_loop::run_pumping;
use super::settings::{self, wide};
use super::startup_task;
use super::tray::load_app_icon;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{
    ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx, TASKDIALOG_BUTTON,
    TASKDIALOGCONFIG, TDF_ALLOW_DIALOG_CANCELLATION, TDF_USE_HICON_MAIN, TaskDialogIndirect,
};
use windows_sys::Win32::UI::WindowsAndMessaging::PostQuitMessage;

const BTN_YES: i32 = 100;
const BTN_NO: i32 = 101;
const BTN_NEVER: i32 = 102;

static RESTART_ELEVATED: AtomicBool = AtomicBool::new(false);

/// True after the user created the task from a non-elevated instance.
/// main() then exits and starts the task.
pub fn restart_requested() -> bool {
    RESTART_ELEVATED.load(Ordering::Relaxed)
}

/// Asks once per launch until the user says Yes or "don't ask again".
pub fn maybe_prompt() {
    // A non-elevated Run entry would start first and block the task through
    // the single-instance check, so it is removed and the user is asked again.
    if settings::remove_legacy_run_entry() {
        log::info!("Removed the old Run key autostart entry.");
    } else if settings::autostart_never_ask() || is_enabled() != Some(false) {
        return;
    }

    let title = wide(env!("CARGO_PKG_NAME"));
    let instruction = wide("Launch polishkeys automatically when Windows starts?");
    let content = wide(
        "polishkeys starts with administrator rights so that it also works in \
         elevated windows. Windows asks for permission once.",
    );
    let yes = wide("Yes");
    let no = wide("No");
    let never = wide("No, and don't ask again");
    let buttons = [
        TASKDIALOG_BUTTON {
            nButtonID: BTN_YES,
            pszButtonText: yes.as_ptr(),
        },
        TASKDIALOG_BUTTON {
            nButtonID: BTN_NO,
            pszButtonText: no.as_ptr(),
        },
        TASKDIALOG_BUTTON {
            nButtonID: BTN_NEVER,
            pszButtonText: never.as_ptr(),
        },
    ];

    let mut result = 0i32;
    let hr = unsafe {
        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES,
        };
        InitCommonControlsEx(&icc);

        let mut cfg: TASKDIALOGCONFIG = std::mem::zeroed();
        cfg.cbSize = std::mem::size_of::<TASKDIALOGCONFIG>() as u32;
        cfg.hInstance = GetModuleHandleW(null());
        cfg.dwFlags = TDF_USE_HICON_MAIN | TDF_ALLOW_DIALOG_CANCELLATION;
        cfg.Anonymous1.hMainIcon = load_app_icon();
        cfg.pszWindowTitle = title.as_ptr();
        cfg.pszMainInstruction = instruction.as_ptr();
        cfg.pszContent = content.as_ptr();
        cfg.cButtons = buttons.len() as u32;
        cfg.pButtons = buttons.as_ptr();
        cfg.nDefaultButton = BTN_YES;

        TaskDialogIndirect(&cfg, &mut result, null_mut(), null_mut())
    };
    if hr < 0 {
        log::warn!("Autostart prompt failed (HRESULT {:#x})", hr);
        return;
    }

    match result {
        // If the user declines UAC, the prompt shows again on the next launch.
        BTN_YES => {
            enable();
        }
        // Ask again on the next launch.
        BTN_NO => {}
        // "Don't ask again", or the dialog was closed with Esc or X.
        _ => settings::set_autostart_never_ask(),
    }
}

/// None while another autostart change still runs.
pub fn is_enabled() -> Option<bool> {
    run_pumping(startup_task::is_registered)
}

/// Creates the task. Restarts elevated if this process is not.
pub fn enable() {
    if run_pumping(startup_task::register) == Some(true) && !super::is_elevated() {
        // The task elevates this session too, not only the next logon.
        RESTART_ELEVATED.store(true, Ordering::Relaxed);
        unsafe { PostQuitMessage(0) };
    }
}

pub fn disable() {
    run_pumping(startup_task::unregister);
}
