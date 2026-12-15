/// Physical key identifier (US QWERTY baseline).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TriggerKey {
    A,
    C,
    E,
    L,
    N,
    O,
    S,
    X,
    Z,
}

/// The result of a successful keymap lookup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MappedChar {
    pub lowercase: char,
    pub uppercase: char,
}
