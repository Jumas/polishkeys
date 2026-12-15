//! Per-user settings, stored in the HKCU registry hive.

use crate::config::ModifierKey;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_VALUE_TYPE,
    RRF_RT_REG_DWORD, RegCloseKey, RegCreateKeyExW, RegDeleteKeyValueW, RegGetValueW,
    RegSetValueExW,
};

const SETTINGS_KEY: &str = "Software\\polishkeys";
const TRIGGER_VALUE: &str = "Trigger";
const NEVER_ASK_VALUE: &str = "AutostartNeverAsk";

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = env!("CARGO_PKG_NAME");

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn read_trigger() -> Option<ModifierKey> {
    read_dword(SETTINGS_KEY, TRIGGER_VALUE).and_then(ModifierKey::from_u32)
}

pub fn write_trigger(trigger: ModifierKey) {
    write_value(
        SETTINGS_KEY,
        TRIGGER_VALUE,
        REG_DWORD,
        &(trigger as u32).to_ne_bytes(),
    );
}

pub fn autostart_never_ask() -> bool {
    read_dword(SETTINGS_KEY, NEVER_ASK_VALUE) == Some(1)
}

pub fn set_autostart_never_ask() {
    write_value(
        SETTINGS_KEY,
        NEVER_ASK_VALUE,
        REG_DWORD,
        &1u32.to_ne_bytes(),
    );
}

/// Earlier builds autostarted through the Run key without elevation.
/// Returns true if such an entry existed and was removed.
pub fn remove_legacy_run_entry() -> bool {
    let status = unsafe {
        RegDeleteKeyValueW(
            HKEY_CURRENT_USER,
            wide(RUN_KEY).as_ptr(),
            wide(RUN_VALUE).as_ptr(),
        )
    };
    status == ERROR_SUCCESS
}

fn read_dword(key: &str, value: &str) -> Option<u32> {
    let mut data = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            wide(value).as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut data as *mut u32).cast(),
            &mut size,
        )
    };
    (status == ERROR_SUCCESS).then_some(data)
}

fn write_value(key: &str, value: &str, kind: REG_VALUE_TYPE, data: &[u8]) -> bool {
    let mut hkey: HKEY = null_mut();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            0,
            null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            null(),
            &mut hkey,
            null_mut(),
        )
    };
    if status != ERROR_SUCCESS {
        log::warn!("Cannot open HKCU\\{} (error {})", key, status);
        return false;
    }
    let status = unsafe {
        RegSetValueExW(
            hkey,
            wide(value).as_ptr(),
            0,
            kind,
            data.as_ptr(),
            data.len() as u32,
        )
    };
    unsafe { RegCloseKey(hkey) };
    if status != ERROR_SUCCESS {
        log::warn!("Cannot write HKCU\\{}\\{} (error {})", key, value, status);
        return false;
    }
    true
}
