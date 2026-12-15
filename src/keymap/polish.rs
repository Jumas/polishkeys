use super::KeyMap;
use super::types::{MappedChar, TriggerKey};

pub struct PolishKeyMap;

impl KeyMap for PolishKeyMap {
    fn lookup(&self, trigger: TriggerKey, shift: bool) -> Option<char> {
        POLISH_TABLE
            .iter()
            .find(|(k, _)| *k == trigger)
            .map(|(_, mapped)| {
                if shift {
                    mapped.uppercase
                } else {
                    mapped.lowercase
                }
            })
    }
}

/// The canonical Polish diacritics table.
///
/// RAlt + A → ą / Ą
/// RAlt + C → ć / Ć
/// RAlt + E → ę / Ę
/// RAlt + L → ł / Ł
/// RAlt + N → ń / Ń
/// RAlt + O → ó / Ó
/// RAlt + S → ś / Ś
/// RAlt + X → ź / Ź   (X is used because Z is taken by ż)
/// RAlt + Z → ż / Ż
static POLISH_TABLE: &[(TriggerKey, MappedChar)] = &[
    (
        TriggerKey::A,
        MappedChar {
            lowercase: 'ą',
            uppercase: 'Ą',
        },
    ),
    (
        TriggerKey::C,
        MappedChar {
            lowercase: 'ć',
            uppercase: 'Ć',
        },
    ),
    (
        TriggerKey::E,
        MappedChar {
            lowercase: 'ę',
            uppercase: 'Ę',
        },
    ),
    (
        TriggerKey::L,
        MappedChar {
            lowercase: 'ł',
            uppercase: 'Ł',
        },
    ),
    (
        TriggerKey::N,
        MappedChar {
            lowercase: 'ń',
            uppercase: 'Ń',
        },
    ),
    (
        TriggerKey::O,
        MappedChar {
            lowercase: 'ó',
            uppercase: 'Ó',
        },
    ),
    (
        TriggerKey::S,
        MappedChar {
            lowercase: 'ś',
            uppercase: 'Ś',
        },
    ),
    (
        TriggerKey::X,
        MappedChar {
            lowercase: 'ź',
            uppercase: 'Ź',
        },
    ),
    (
        TriggerKey::Z,
        MappedChar {
            lowercase: 'ż',
            uppercase: 'Ż',
        },
    ),
];
