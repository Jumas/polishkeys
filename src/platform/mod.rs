use crate::errors::Result;
use crate::keymap::TriggerKey;

/// What the hook should do with the intercepted event.
pub enum HookAction {
    /// Suppress the original key and inject `replacement`.
    Replace { replacement: char },
    /// Let the original key through unchanged.
    PassThrough,
}

/// A raw key event coming from the OS hook.
#[derive(Debug)]
pub struct KeyEvent {
    pub key: TriggerKey,
    pub modifiers: Modifiers,
}

/// Modifiers currently held.
#[derive(Debug, Default)]
pub struct Modifiers {
    pub right_alt: bool,
    pub left_shift: bool,
    pub right_shift: bool,
}

/// Callback the platform invokes when a trigger combo is detected.
/// Its `HookAction` says whether to replace the key or pass it through.
pub type HookCallback = Box<dyn Fn(KeyEvent) -> HookAction + Send + Sync + 'static>;

/// Platform-agnostic backend contract.
pub trait PlatformBackend: Send {
    /// Install the global keyboard hook / event tap.
    fn install_hook(&mut self, callback: HookCallback) -> Result<()>;

    /// Start the platform event loop (blocking).
    fn run_event_loop(&self) -> Result<()>;

    /// Cleanly tear down hooks and free OS resources.
    fn teardown(&mut self) -> Result<()>;
}

#[cfg(target_os = "windows")]
pub mod windows;
