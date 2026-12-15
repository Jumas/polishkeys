pub mod autostart;
pub mod hook;
pub mod injector;
pub mod message_loop;
pub mod settings;
pub mod startup_task;
pub mod tray;

use crate::errors::Result;
use crate::platform::{HookCallback, PlatformBackend};
use hook::HookManager;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, GetLastError, HANDLE,
};
use windows_sys::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
};
use windows_sys::Win32::System::Threading::{CreateMutexW, GetCurrentProcess, OpenProcessToken};

pub struct WindowsBackend {
    hook_manager: HookManager,
}

impl WindowsBackend {
    pub fn new() -> Self {
        Self {
            hook_manager: HookManager::new(),
        }
    }
}

impl PlatformBackend for WindowsBackend {
    fn install_hook(&mut self, callback: HookCallback) -> Result<()> {
        self.hook_manager.install(callback)
    }

    fn run_event_loop(&self) -> Result<()> {
        // Dropped after the loop ends, which removes the icon.
        let _tray = tray::Tray::create()?;
        autostart::maybe_prompt();
        message_loop::run()
    }

    fn teardown(&mut self) -> Result<()> {
        self.hook_manager.uninstall()
    }
}

impl Default for WindowsBackend {
    fn default() -> Self {
        Self::new()
    }
}

/// Holds the named mutex that marks the running instance.
pub struct SingleInstance(HANDLE);

impl Drop for SingleInstance {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CloseHandle(self.0) };
        }
    }
}

/// Returns None if another polishkeys process already runs in this session.
pub fn acquire_single_instance() -> Option<SingleInstance> {
    let name = settings::wide("Local\\polishkeys_single_instance");
    unsafe {
        let handle = CreateMutexW(null(), 0, name.as_ptr());
        // A non-elevated process gets ERROR_ACCESS_DENIED for a mutex that an
        // elevated instance created.
        let taken = matches!(GetLastError(), ERROR_ALREADY_EXISTS | ERROR_ACCESS_DENIED);
        let guard = SingleInstance(handle);
        (!taken).then_some(guard)
    }
}

pub fn is_elevated() -> bool {
    unsafe {
        let mut token: HANDLE = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut size = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            (&mut elevation as *mut TOKEN_ELEVATION).cast(),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut size,
        );
        CloseHandle(token);
        ok != 0 && elevation.TokenIsElevated != 0
    }
}
