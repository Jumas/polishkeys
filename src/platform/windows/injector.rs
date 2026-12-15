use crate::errors::{AppError, Result};
use std::mem::size_of;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC, MapVirtualKeyW, SendInput, VK_LCONTROL,
    VK_LMENU, VK_LSHIFT, VK_RCONTROL, VK_RMENU, VK_RSHIFT,
};

fn is_key_down(vk: u16) -> bool {
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

/// Returns true if `vk` is a right-side key that requires `KEYEVENTF_EXTENDEDKEY`.
fn is_extended_key(vk: u16) -> bool {
    matches!(vk, VK_RMENU | VK_RCONTROL)
}

fn create_vk_input(vk: u16, key_up: bool) -> INPUT {
    let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) as u16 };
    let mut flags = 0u32;
    if key_up {
        flags |= KEYEVENTF_KEYUP;
    }
    if is_extended_key(vk) {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

pub fn send_unicode(ch: char) -> Result<()> {
    let mut inputs: Vec<INPUT> = Vec::new();

    // 1. Temporarily release any held modifiers (fixes issues in cmd.exe / terminal emulators).
    //    We track which modifiers were released so we can selectively restore them.
    let mut release_vks = Vec::new();
    let check_vks = [
        VK_RMENU,
        VK_LMENU,
        VK_LSHIFT,
        VK_RSHIFT,
        VK_LCONTROL,
        VK_RCONTROL,
    ];

    let right_alt_held = is_key_down(VK_RMENU);

    for &vk in &check_vks {
        // When Right Alt is physically held, Windows internally represents it
        // as AltGr (Ctrl+Alt), so GetAsyncKeyState(VK_LCONTROL) returns
        // "pressed" even though the user isn't touching Ctrl. If we release
        // and restore this phantom as a real VK_LCONTROL, it creates a genuine
        // Ctrl press that persists after the user lets go of Right Alt. The
        // physical AltGr release only clears the *phantom*, not our synthetic
        // one, leaving Ctrl permanently stuck.
        if vk == VK_LCONTROL && right_alt_held {
            continue;
        }

        if is_key_down(vk) {
            inputs.push(create_vk_input(vk, true)); // Key UP
            release_vks.push(vk);
        }
    }

    // 2. Inject the unicode character
    let mut utf16_buf = [0u16; 2];
    let encoded = ch.encode_utf16(&mut utf16_buf);

    for utf16_unit in encoded {
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: 0,
                    wScan: *utf16_unit,
                    dwFlags: KEYEVENTF_UNICODE,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: 0,
                    wScan: *utf16_unit,
                    dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
    }

    // 3. Restore all modifier keys that were temporarily released.
    //
    //    cmd.exe and other console hosts require the full release, inject, restore
    //    cycle for modifiers; omitting the restore causes unicode input to be
    //    silently dropped. The Russian-layout input freeze was caused by missing
    //    scan codes and KEYEVENTF_EXTENDEDKEY on the synthetic events, not by
    //    the restore itself. Both are now handled correctly in create_vk_input.
    for &vk in release_vks.iter().rev() {
        inputs.push(create_vk_input(vk, false)); // Key DOWN
    }

    let result = unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            size_of::<INPUT>() as i32,
        )
    };

    if result == 0 {
        return Err(AppError::last_os_error("SendInput failed"));
    }

    Ok(())
}
