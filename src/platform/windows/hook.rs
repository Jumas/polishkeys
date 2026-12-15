use super::injector;
use crate::errors::{AppError, Result};
use crate::keymap::TriggerKey;
use crate::platform::{HookAction, HookCallback, KeyEvent, Modifiers};
use std::sync::{PoisonError, RwLock};
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_A, VK_C, VK_E, VK_L, VK_LSHIFT, VK_N, VK_O, VK_RMENU,
    VK_RSHIFT, VK_S, VK_X, VK_Z,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HHOOK, KBDLLHOOKSTRUCT, LLKHF_INJECTED, SetWindowsHookExW, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
};

static HOOK_CALLBACK: RwLock<Option<HookCallback>> = RwLock::new(None);

pub struct HookManager {
    handle: Option<HHOOK>,
}

unsafe impl Send for HookManager {}
unsafe impl Sync for HookManager {}

impl Default for HookManager {
    fn default() -> Self {
        Self::new()
    }
}

impl HookManager {
    pub fn new() -> Self {
        Self { handle: None }
    }

    pub fn install(&mut self, callback: HookCallback) -> Result<()> {
        {
            let mut cb = HOOK_CALLBACK
                .write()
                .unwrap_or_else(PoisonError::into_inner);
            *cb = Some(callback);
        }

        let hook = unsafe {
            SetWindowsHookExW(
                WH_KEYBOARD_LL,
                Some(low_level_keyboard_proc),
                std::ptr::null_mut(),
                0,
            )
        };

        if hook.is_null() {
            return Err(AppError::last_os_error("SetWindowsHookExW failed"));
        }

        self.handle = Some(hook);
        Ok(())
    }

    pub fn uninstall(&mut self) -> Result<()> {
        if let Some(hook) = self.handle.take() {
            let result = unsafe { UnhookWindowsHookEx(hook) };
            if result == 0 {
                return Err(AppError::last_os_error("UnhookWindowsHookEx failed"));
            }
            let mut cb = HOOK_CALLBACK
                .write()
                .unwrap_or_else(PoisonError::into_inner);
            *cb = None;
        }
        Ok(())
    }
}

impl Drop for HookManager {
    fn drop(&mut self) {
        let _ = self.uninstall();
    }
}

unsafe extern "system" fn low_level_keyboard_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    if n_code >= 0 {
        let kb_struct = unsafe { *(l_param as *const KBDLLHOOKSTRUCT) };

        // Ignore events injected by our own SendInput to prevent loops/race conditions
        if (kb_struct.flags & LLKHF_INJECTED) != 0 {
            return unsafe { CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param) };
        }

        if w_param as u32 == WM_KEYDOWN || w_param as u32 == WM_SYSKEYDOWN {
            let vk_code = kb_struct.vkCode as u16;
            let right_alt = is_key_down(VK_RMENU);
            let right_shift = is_key_down(VK_RSHIFT);

            // The callback decides which of the two is the active trigger.
            if right_alt || right_shift {
                if let Some(trigger) = vk_to_trigger(vk_code) {
                    let event = KeyEvent {
                        key: trigger,
                        modifiers: Modifiers {
                            right_alt,
                            left_shift: is_key_down(VK_LSHIFT),
                            right_shift,
                        },
                    };

                    log::debug!("Trigger detected: {:?}", event);

                    let cb_guard = HOOK_CALLBACK.read().unwrap_or_else(PoisonError::into_inner);
                    if let Some(callback) = cb_guard.as_ref() {
                        let action = callback(event);
                        if let HookAction::Replace { replacement } = action {
                            log::debug!("Injecting '{}'", replacement);

                            // Inject the character synchronously so that we capture the exact physical modifier state
                            // and restore it before the user can physically release the keys.
                            if let Err(e) = injector::send_unicode(replacement) {
                                log::error!("Failed to inject character: {}", e);
                            }

                            // Suppress original keystroke
                            return 1;
                        } else {
                            log::debug!("Callback requested PassThrough");
                        }
                    }
                } else {
                    log::trace!("Modifier held, but key (VK: {}) is not a trigger", vk_code);
                }
            }
        }
    }

    unsafe { CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param) }
}

fn is_key_down(vk: VIRTUAL_KEY) -> bool {
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

fn vk_to_trigger(vk: u16) -> Option<TriggerKey> {
    match vk {
        VK_A => Some(TriggerKey::A),
        VK_C => Some(TriggerKey::C),
        VK_E => Some(TriggerKey::E),
        VK_L => Some(TriggerKey::L),
        VK_N => Some(TriggerKey::N),
        VK_O => Some(TriggerKey::O),
        VK_S => Some(TriggerKey::S),
        VK_X => Some(TriggerKey::X),
        VK_Z => Some(TriggerKey::Z),
        _ => None,
    }
}
