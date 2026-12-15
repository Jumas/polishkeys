#[derive(Debug, Clone)]
pub struct AppConfig {
    /// The modifier key that activates diacritics.
    /// Default: RightAlt
    pub trigger_modifier: ModifierKey,

    /// Log level filter.
    /// Default: Info
    pub log_level: log::LevelFilter,
}

/// Persisted as a numeric value, so keep the discriminants stable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ModifierKey {
    RightAlt = 0,
    RightShift = 1,
}

impl ModifierKey {
    pub const ALL: [ModifierKey; 2] = [ModifierKey::RightAlt, ModifierKey::RightShift];

    pub fn from_u32(v: u32) -> Option<Self> {
        match v {
            0 => Some(ModifierKey::RightAlt),
            1 => Some(ModifierKey::RightShift),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ModifierKey::RightAlt => "Right Alt",
            ModifierKey::RightShift => "Right Shift",
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            trigger_modifier: ModifierKey::RightAlt,
            log_level: log::LevelFilter::Info,
        }
    }
}
