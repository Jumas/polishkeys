# Linux Setup (XKB)

Linux has no polishkeys binary. A user-level XKB option gives the same key combos. The README holds the user steps.

## Files

| File | Content |
|------|---------|
| `~/.config/xkb/symbols/polishkeys` | Symbols `us`: level 3 of A, C, E, L, N, O, S, X, Z gives the Polish letters |
| `~/.config/xkb/rules/evdev` | Includes the system rules and adds the option `polishkeys:us` |

The symbols file includes `level3(ralt_switch)`. So Right-Alt becomes `AltGr` in all layouts.

## Scope

- The option changes only the `us` layout. Other layouts (for example `ru`) stay unchanged.
- `us` must be the first layout in the list.
- Tested on KDE Plasma 6 with Wayland.

## KDE

- The option is set with `kwriteconfig6` in `~/.config/kxkbrc` (`Options`, `ResetOldOptions`).
- The KDE keyboard settings page does not show the option. "Apply" on that page can remove it.
- A change needs a new login.

## Right Shift Trigger

- The line `key <RTSH> { [ ISO_Level3_Shift ], type[group1]="ONE_LEVEL" };` makes Right Shift a level 3 key.
- With the `include` line kept, both Right Alt and Right Shift work.
- Without the `include` line, only Right Shift works, and Right Alt is a regular Alt again.
- Right Shift then no longer acts as a Shift key.
- Some keyboards do not register Left Shift + Right Shift + a letter (ghosting).
