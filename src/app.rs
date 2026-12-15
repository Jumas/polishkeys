use crate::config::{self, AppConfig, ModifierKey};
use crate::errors::Result;
use crate::keymap::{KeyMap, PolishKeyMap};
use crate::platform::{HookAction, KeyEvent, PlatformBackend};

pub struct App {
    config: AppConfig,
    backend: Box<dyn PlatformBackend>,
}

impl App {
    pub fn new(config: AppConfig, backend: Box<dyn PlatformBackend>) -> Self {
        Self { config, backend }
    }

    pub fn run(&mut self) -> Result<()> {
        log::info!("Starting polishkeys...");
        log::info!("Trigger modifier: {}", self.config.trigger_modifier.label());

        let callback = Box::new(move |event: KeyEvent| -> HookAction {
            let m = &event.modifiers;
            // With Right Shift as the trigger, only Left Shift can request uppercase.
            let (is_mod_active, uppercase) = match config::active_trigger() {
                ModifierKey::RightAlt => (m.right_alt, m.left_shift || m.right_shift),
                ModifierKey::RightShift => (m.right_shift, m.left_shift),
            };

            if is_mod_active {
                if let Some(ch) = PolishKeyMap.lookup(event.key, uppercase) {
                    return HookAction::Replace { replacement: ch };
                }
            }

            HookAction::PassThrough
        });

        self.backend.install_hook(callback)?;
        log::info!("Global keyboard hook installed.");

        self.backend.run_event_loop()?;

        log::info!("Shutting down...");
        self.backend.teardown()?;

        Ok(())
    }
}
