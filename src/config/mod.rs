pub mod types;

use std::sync::atomic::{AtomicU8, Ordering};

pub use types::{AppConfig, ModifierKey};

// The tray menu changes the trigger while the keyboard hook reads it.
static ACTIVE_TRIGGER: AtomicU8 = AtomicU8::new(ModifierKey::RightAlt as u8);

pub fn load() -> AppConfig {
    let mut config = AppConfig::default();

    #[cfg(target_os = "windows")]
    if let Some(trigger) = crate::platform::windows::settings::read_trigger() {
        config.trigger_modifier = trigger;
    }

    set_active_trigger(config.trigger_modifier);
    config
}

pub fn active_trigger() -> ModifierKey {
    ModifierKey::from_u32(ACTIVE_TRIGGER.load(Ordering::Relaxed) as u32)
        .unwrap_or(ModifierKey::RightAlt)
}

pub fn set_active_trigger(trigger: ModifierKey) {
    ACTIVE_TRIGGER.store(trigger as u8, Ordering::Relaxed);
}
