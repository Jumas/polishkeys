pub mod polish;
pub mod types;

pub use polish::PolishKeyMap;
pub use types::TriggerKey;

pub trait KeyMap: Send + Sync {
    fn lookup(&self, trigger: TriggerKey, shift: bool) -> Option<char>;
}
