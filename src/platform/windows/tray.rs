//! Notification area icon with the version, the trigger choice, autostart, and Exit.

use super::autostart;
use super::settings::{self, wide};
use crate::config::{self, ModifierKey};
use crate::errors::{AppError, Result};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU32, Ordering};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, ChangeWindowMessageFilterEx, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyMenu, DestroyWindow, GetCursorPos, HICON, KillTimer, LoadIconW, MF_CHECKED, MF_GRAYED,
    MF_POPUP, MF_SEPARATOR, MF_STRING, MSGFLT_ALLOW, PostMessageW, PostQuitMessage, RegisterClassW,
    RegisterWindowMessageW, SetForegroundWindow, SetTimer, TPM_BOTTOMALIGN, TPM_LEFTALIGN,
    TPM_RIGHTBUTTON, TrackPopupMenu, WM_COMMAND, WM_CONTEXTMENU, WM_NULL, WM_RBUTTONUP, WM_TIMER,
    WM_USER, WNDCLASSW,
};

/// Resource id of the icon that `build.rs` embeds.
pub const IDI_APP: u16 = 101;

const APP_TITLE: &str = concat!(env!("CARGO_PKG_NAME"), " v", env!("CARGO_PKG_VERSION"));
const CLASS_NAME: &str = "polishkeys_tray_window";
const TRAY_ID: u32 = 1;
const WM_TRAY_CALLBACK: u32 = WM_USER + 1;
const IDM_EXIT: usize = 1001;
const IDM_TRIGGER_BASE: usize = 1010;
const IDM_AUTOSTART_ON: usize = 1020;
const IDM_AUTOSTART_OFF: usize = 1021;
const RETRY_TIMER_ID: usize = 1;
const RETRY_INTERVAL_MS: u32 = 2000;

// Explorer broadcasts this message after a restart; the icon must be added again.
static WM_TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

pub struct Tray {
    hwnd: HWND,
}

impl Tray {
    pub fn create() -> Result<Self> {
        let class_name = wide(CLASS_NAME);
        let hwnd = unsafe {
            let hinstance = GetModuleHandleW(null());
            let mut wc: WNDCLASSW = std::mem::zeroed();
            wc.lpfnWndProc = Some(tray_wnd_proc);
            wc.hInstance = hinstance;
            wc.lpszClassName = class_name.as_ptr();
            RegisterClassW(&wc);

            WM_TASKBAR_CREATED.store(
                RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
                Ordering::Relaxed,
            );

            // A hidden top-level window, not HWND_MESSAGE: a message-only window
            // cannot take the foreground, so the popup menu would not close on
            // an outside click.
            CreateWindowExW(
                0,
                class_name.as_ptr(),
                class_name.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                hinstance,
                null(),
            )
        };
        if hwnd.is_null() {
            return Err(AppError::last_os_error("CreateWindowExW for tray failed"));
        }

        // Explorer runs without elevation. UIPI drops its broadcast to an
        // elevated process unless the message is allowed explicitly.
        let msg = WM_TASKBAR_CREATED.load(Ordering::Relaxed);
        if msg != 0
            && unsafe { ChangeWindowMessageFilterEx(hwnd, msg, MSGFLT_ALLOW, null_mut()) } == 0
        {
            log::warn!(
                "Cannot allow TaskbarCreated: {}",
                std::io::Error::last_os_error()
            );
        }

        // At logon the taskbar may not exist yet. Failing here stopped autostart.
        if add_icon(hwnd) {
            log::info!("Tray icon added.");
        } else {
            log::warn!(
                "Tray icon not added yet ({}), retrying.",
                std::io::Error::last_os_error()
            );
            start_retry(hwnd);
        }
        Ok(Self { hwnd })
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = self.hwnd;
            nid.uID = TRAY_ID;
            Shell_NotifyIconW(NIM_DELETE, &nid);
            DestroyWindow(self.hwnd);
        }
    }
}

pub fn load_app_icon() -> HICON {
    unsafe { LoadIconW(GetModuleHandleW(null()), IDI_APP as usize as *const u16) }
}

fn add_icon(hwnd: HWND) -> bool {
    unsafe {
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = TRAY_ID;
        nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY_CALLBACK;
        nid.hIcon = load_app_icon();
        for (dst, src) in nid.szTip.iter_mut().zip(APP_TITLE.encode_utf16().take(127)) {
            *dst = src;
        }
        // NIM_ADD fails if an earlier call timed out but added the icon anyway.
        Shell_NotifyIconW(NIM_ADD, &nid) != 0 || Shell_NotifyIconW(NIM_MODIFY, &nid) != 0
    }
}

fn start_retry(hwnd: HWND) {
    if unsafe { SetTimer(hwnd, RETRY_TIMER_ID, RETRY_INTERVAL_MS, None) } == 0 {
        log::warn!(
            "Cannot start tray retry timer: {}",
            std::io::Error::last_os_error()
        );
    }
}

fn on_icon_added(hwnd: HWND) {
    unsafe { KillTimer(hwnd, RETRY_TIMER_ID) };
    log::info!("Tray icon added.");
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TRAY_CALLBACK => {
            let event = lparam as u32;
            if event == WM_RBUTTONUP || event == WM_CONTEXTMENU {
                show_menu(hwnd);
            }
            0
        }
        WM_COMMAND => {
            on_command(wparam & 0xFFFF);
            0
        }
        WM_TIMER if wparam == RETRY_TIMER_ID => {
            if add_icon(hwnd) {
                on_icon_added(hwnd);
            }
            0
        }
        _ if msg != 0 && msg == WM_TASKBAR_CREATED.load(Ordering::Relaxed) => {
            if add_icon(hwnd) {
                on_icon_added(hwnd);
            } else {
                start_retry(hwnd);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn on_command(id: usize) {
    if id == IDM_EXIT {
        log::info!("Exit selected from tray menu.");
        unsafe { PostQuitMessage(0) };
        return;
    }
    if id == IDM_AUTOSTART_ON || id == IDM_AUTOSTART_OFF {
        let want = id == IDM_AUTOSTART_ON;
        // A user who chose here does not need the first-run prompt again.
        settings::set_autostart_never_ask();
        if autostart::is_enabled() == Some(!want) {
            if want {
                autostart::enable();
            } else {
                autostart::disable();
            }
        }
        return;
    }
    if let Some(&trigger) = id
        .checked_sub(IDM_TRIGGER_BASE)
        .and_then(|i| ModifierKey::ALL.get(i))
    {
        config::set_active_trigger(trigger);
        settings::write_trigger(trigger);
        log::info!("Trigger modifier changed to {}", trigger.label());
    }
}

fn show_menu(hwnd: HWND) {
    unsafe {
        let menu = CreatePopupMenu();
        let submenu = CreatePopupMenu();
        if menu.is_null() || submenu.is_null() {
            return;
        }

        AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, wide(APP_TITLE).as_ptr());

        let active = config::active_trigger();
        for (i, trigger) in ModifierKey::ALL.iter().enumerate() {
            let flags = if *trigger == active {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING
            };
            AppendMenuW(
                submenu,
                flags,
                IDM_TRIGGER_BASE + i,
                wide(trigger.label()).as_ptr(),
            );
        }
        AppendMenuW(menu, MF_POPUP, submenu as usize, wide("Trigger").as_ptr());

        let autostart_menu = CreatePopupMenu();
        if !autostart_menu.is_null() {
            // Unknown while an earlier change still waits for UAC.
            let state = autostart::is_enabled();
            for (id, label, on) in [
                (IDM_AUTOSTART_ON, "On", true),
                (IDM_AUTOSTART_OFF, "Off", false),
            ] {
                let flags = match state {
                    Some(enabled) if enabled == on => MF_STRING | MF_CHECKED,
                    Some(_) => MF_STRING,
                    None => MF_STRING | MF_GRAYED,
                };
                AppendMenuW(autostart_menu, flags, id, wide(label).as_ptr());
            }
            AppendMenuW(
                menu,
                MF_POPUP,
                autostart_menu as usize,
                wide("Autostart").as_ptr(),
            );
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, IDM_EXIT, wide("Exit").as_ptr());

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        // Without the foreground switch and the WM_NULL post, the menu
        // does not close when the user clicks outside it.
        SetForegroundWindow(hwnd);
        TrackPopupMenu(
            menu,
            TPM_BOTTOMALIGN | TPM_LEFTALIGN | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            hwnd,
            null(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        // Destroys the submenu too.
        DestroyMenu(menu);
    }
}
