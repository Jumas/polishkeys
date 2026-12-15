use polishkeys::keymap::{KeyMap, PolishKeyMap, TriggerKey};

#[test]
fn test_polish_lowercase() {
    let map = PolishKeyMap;
    assert_eq!(map.lookup(TriggerKey::A, false), Some('ą'));
    assert_eq!(map.lookup(TriggerKey::C, false), Some('ć'));
    assert_eq!(map.lookup(TriggerKey::E, false), Some('ę'));
    assert_eq!(map.lookup(TriggerKey::L, false), Some('ł'));
    assert_eq!(map.lookup(TriggerKey::N, false), Some('ń'));
    assert_eq!(map.lookup(TriggerKey::O, false), Some('ó'));
    assert_eq!(map.lookup(TriggerKey::S, false), Some('ś'));
    assert_eq!(map.lookup(TriggerKey::X, false), Some('ź'));
    assert_eq!(map.lookup(TriggerKey::Z, false), Some('ż'));
}

#[test]
fn test_polish_uppercase() {
    let map = PolishKeyMap;
    assert_eq!(map.lookup(TriggerKey::A, true), Some('Ą'));
    assert_eq!(map.lookup(TriggerKey::C, true), Some('Ć'));
    assert_eq!(map.lookup(TriggerKey::E, true), Some('Ę'));
    assert_eq!(map.lookup(TriggerKey::L, true), Some('Ł'));
    assert_eq!(map.lookup(TriggerKey::N, true), Some('Ń'));
    assert_eq!(map.lookup(TriggerKey::O, true), Some('Ó'));
    assert_eq!(map.lookup(TriggerKey::S, true), Some('Ś'));
    assert_eq!(map.lookup(TriggerKey::X, true), Some('Ź'));
    assert_eq!(map.lookup(TriggerKey::Z, true), Some('Ż'));
}
