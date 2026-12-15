# Hook and Injection

## Key Map

| Key | Lowercase | Uppercase |
|-----|-----------|-----------|
| A | ą | Ą |
| C | ć | Ć |
| E | ę | Ę |
| L | ł | Ł |
| N | ń | Ń |
| O | ó | Ó |
| S | ś | Ś |
| X | ź | Ź |
| Z | ż | Ż |

`X` gives `ź` because `Z` gives `ż`. The table is in `src/keymap/polish.rs`.

## Trigger

| Trigger | Active when | Uppercase when |
|---------|-------------|----------------|
| Right Alt (default) | Right Alt is down | Left or Right Shift is down |
| Right Shift | Right Shift is down | Left Shift is down |

The user picks the trigger in the tray menu. See `tray-and-autostart.md`.

## Hook

`src/platform/windows/hook.rs` installs a `WH_KEYBOARD_LL` hook on the main thread.

1. Events with `LLKHF_INJECTED` pass through. This skips the events of `SendInput`.
2. Only `WM_KEYDOWN` and `WM_SYSKEYDOWN` are checked.
3. The hook reads Right Alt, Right Shift, and Left Shift with `GetAsyncKeyState`.
4. The hook maps the virtual key code to a `TriggerKey`. Other keys pass through.
5. The callback in `src/app.rs` returns `Replace` or `PassThrough`.
6. On `Replace`, the hook injects the letter and returns 1. The original key is suppressed.

The hook uses virtual key codes, not characters. So `Right-Alt` + `A` gives `ą` in any active layout, for example Russian.

## Injection

`src/platform/windows/injector.rs` sends one `SendInput` batch:

1. Key-up events for each held modifier (Right/Left Alt, Shift, Ctrl).
2. The letter as `KEYEVENTF_UNICODE` down and up.
3. Key-down events that restore the released modifiers, in reverse order.

Rules:

- Console hosts such as `cmd.exe` drop the letter without the release and restore steps.
- Synthetic modifier events carry the scan code. Right Alt and Right Ctrl also carry `KEYEVENTF_EXTENDEDKEY`. Without them the Russian layout froze.
- While Right Alt is down, Windows reports a phantom Left Ctrl (AltGr). The injector skips Left Ctrl then. A restored Left Ctrl would stay stuck.
