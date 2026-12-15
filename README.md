# polishkeys

Type Polish letters on Windows without a Polish keyboard layout.

polishkeys is a small, free tray utility. Hold `Right-Alt` and press a letter: `Right-Alt` + `A` gives `ą`, `Right-Alt` + `L` gives `ł`. It works in any keyboard layout that is active, for example English or Russian. You do not add or switch layouts.

Platform: Windows. On Linux, a keyboard setup gives the same keys without a program. See [Linux Setup (XKB)](#linux-setup-xkb).

<p align="center">
  <img src="docs/letters.png" alt="The Polish letters ą, ć, ę, ł, ń, ó, ś, ź, ż and their Right-Alt key combos" width="720">
</p>

## Why polishkeys

Windows ships the Polish (Programmers) layout, and it works well for many people. It does not fit every setup:

- It is one more layout in the switch cycle. With English, Russian, and Polish you switch between three layouts.
- You must switch to it before you type a Polish letter, and switch back after.

polishkeys keeps your layouts as they are. It adds only the nine Polish letters on top of them.

## Features

- Nine Polish letters on `Right-Alt` + letter, uppercase with `Shift`.
- Works in every active keyboard layout.
- `Right-Shift` as an alternative trigger, for apps that open a menu on `Alt`.
- Tray icon with the version, the trigger choice, autostart, and Exit.
- Optional start with Windows, with administrator rights, so it also works in elevated windows.
- One small exe. No installer, no network access, no settings files.

## Keys

| Combo | Lowercase | Uppercase (with `Shift`) |
| --- | --- | --- |
| `Right-Alt` + `A` | ą | Ą |
| `Right-Alt` + `C` | ć | Ć |
| `Right-Alt` + `E` | ę | Ę |
| `Right-Alt` + `L` | ł | Ł |
| `Right-Alt` + `N` | ń | Ń |
| `Right-Alt` + `O` | ó | Ó |
| `Right-Alt` + `S` | ś | Ś |
| `Right-Alt` + `X` | ź | Ź |
| `Right-Alt` + `Z` | ż | Ż |

`X` gives `ź` because `Z` gives `ż`.

## Install (Windows)

1. Download `polishkeys-x86_64-pc-windows-msvc.zip` from the [latest release](https://github.com/Jumas/polishkeys/releases/latest).
2. Optional: compare the SHA256 hash of the zip with the `.sha256` file of the release:
   ```powershell
   Get-FileHash .\polishkeys-x86_64-pc-windows-msvc.zip -Algorithm SHA256
   ```
3. Extract `polishkeys.exe` to `C:\Program Files\polishkeys`. Windows asks for administrator rights.
4. Start `polishkeys.exe`.

Use a folder that only administrators can change. The autostart task runs the exe with administrator rights. In a user folder, any program could replace the exe and get these rights.

The exe is not signed. Windows SmartScreen can show "Windows protected your PC". Click **More info**, then **Run anyway**. Some antivirus programs also warn about apps with a keyboard hook. You can check the source and build the exe yourself, see [Build](#build).

On the first start, polishkeys asks whether to start with Windows. See [Autostart](#autostart).

## Usage

polishkeys runs in the background and shows an icon in the notification area. Type as usual. Only the trigger + one of the nine letters is changed. All other keys pass through.

<p align="center">
  <img src="docs/tray.png" alt="The polishkeys icon with the tooltip &quot;polishkeys v0.1.2&quot; in the Windows notification area" width="413">
</p>

Only one instance runs at a time. A second start exits at once.

To exit, right-click the tray icon and select **Exit**.

### Trigger Key

Some applications open their menu when you press `Alt`. In that case, use `Right-Shift` as the trigger:

1. Right-click the polishkeys icon in the notification area.
2. Open **Trigger** and select **Right Shift**.

The change takes effect at once and stays after a restart. With `Right-Shift` as the trigger, hold `Left-Shift` for uppercase (for example `Left-Shift` + `Right-Shift` + `A` gives `Ą`).

## Autostart

On the first start, polishkeys asks whether to start with Windows:

- **Yes** creates the Task Scheduler task `polishkeys`. Windows shows a UAC prompt once.
- **No** asks again on the next start.
- **No, and don't ask again** does not ask again.

The task starts polishkeys at logon with administrator rights. Without them, Windows blocks the keyboard hook in elevated windows (for example an app run as administrator).

If you start polishkeys without administrator rights and the task exists, polishkeys restarts itself through the task. No UAC prompt appears.

To change autostart later:

1. Right-click the tray icon.
2. Open **Autostart** and select **On** or **Off**.

The task does not appear in Task Manager > Startup apps. Find it in Task Scheduler (`taskschd.msc`).

To show the first-start prompt again, run:

```powershell
reg delete "HKCU\Software\polishkeys" /v AutostartNeverAsk /f
```

## Uninstall (Windows)

1. Right-click the tray icon, open **Autostart**, and select **Off**.
2. Select **Exit**.
3. Delete the folder `C:\Program Files\polishkeys`.
4. Optional: remove the settings:
   ```powershell
   reg delete "HKCU\Software\polishkeys" /f
   ```

## Known Limits

- `Right-Alt` + the nine letters always give Polish letters. In layouts that use `AltGr` (for example German), these nine `AltGr` combos stop working while polishkeys runs.
- Without autostart, polishkeys has no administrator rights and does not work in elevated windows.
- Apps that read raw keyboard input (some games, remote desktop clients) can ignore the typed letters.

## Linux Setup (XKB)

On Linux, the keyboard layout itself can produce the Polish characters. The compositor maps `Right-Alt` + letter to the diacritic. No background process runs.

This setup adds the characters to the `us` layout only. Other layouts (for example `ru`) stay unchanged. It was tested on KDE Plasma 6 with Wayland.

Side effect: `Right-Alt` becomes `AltGr` (third-level shift) in all layouts. It no longer acts as a regular `Alt` key.

### Install

1. Create the symbols file `~/.config/xkb/symbols/polishkeys`:
   ```
   // Polish diacritics on Right-Alt (level 3) for the US layout.
   // Enabled by the "polishkeys:us" option from ~/.config/xkb/rules/evdev.

   default partial alphanumeric_keys
   xkb_symbols "us" {
       include "level3(ralt_switch)"

       key <AC01> { [ a, A, aogonek,   Aogonek   ] };
       key <AB03> { [ c, C, cacute,    Cacute    ] };
       key <AD03> { [ e, E, eogonek,   Eogonek   ] };
       key <AC09> { [ l, L, lstroke,   Lstroke   ] };
       key <AB06> { [ n, N, nacute,    Nacute    ] };
       key <AD09> { [ o, O, oacute,    Oacute    ] };
       key <AC02> { [ s, S, sacute,    Sacute    ] };
       key <AB02> { [ x, X, zacute,    Zacute    ] };
       key <AB01> { [ z, Z, zabovedot, Zabovedot ] };
   };
   ```

2. Create the rules file `~/.config/xkb/rules/evdev`. It keeps the system rules and adds the `polishkeys:us` option:
   ```
   ! include %S/evdev

   ! option = symbols
     polishkeys:us = +polishkeys(us)
   ```

3. Check that the keymap compiles. Replace `us,ru` with your layout list. `us` must be first:
   ```bash
   xkbcli compile-keymap --rules evdev --layout us,ru --options polishkeys:us | grep -A3 'key <AC01>'
   ```
   The output must show `aogonek` and `Aogonek` in `symbols[1]`.

4. Back up the KDE keyboard configuration:
   ```bash
   cp ~/.config/kxkbrc ~/.config/kxkbrc.bak-polishkeys
   ```

5. Enable the option in KDE:
   ```bash
   kwriteconfig6 --file kxkbrc --group Layout --key Options polishkeys:us
   kwriteconfig6 --file kxkbrc --group Layout --key ResetOldOptions true
   ```

6. Log out and log in again.

7. Switch to the `us` layout and press `Right-Alt` + `A`. The result must be `ą`.

The KDE keyboard settings page does not show the `polishkeys:us` option. If you click "Apply" on that page, KDE can remove the option. Then repeat step 5.

### Trigger Key (Linux)

Some applications open their menu when you press `Alt`. In that case, use `Right-Shift` as the trigger, alone or together with `Right-Alt`:

1. In `~/.config/xkb/symbols/polishkeys`, find this line:
   ```
   include "level3(ralt_switch)"
   ```
   Add this line after it to use both keys. Replace it with this line to use only `Right-Shift`:
   ```
   key <RTSH> { [ ISO_Level3_Shift ], type[group1]="ONE_LEVEL" };
   ```

2. Check that the keymap compiles. Replace `us,ru` with your layout list:
   ```bash
   xkbcli compile-keymap --rules evdev --layout us,ru --options polishkeys:us | grep -A3 'key <RTSH>'
   ```
   The output must show `ISO_Level3_Shift`.

3. Log out and log in again.

4. Switch to the `us` layout and press `Right-Shift` + `A`. The result must be `ą`.

With `Right-Shift` as the trigger, hold `Left-Shift` for uppercase (for example `Left-Shift` + `Right-Shift` + `A` gives `Ą`).

Some keyboards do not register `Left-Shift` + `Right-Shift` + a letter (key ghosting). With both keys as triggers, use `Shift` + `Right-Alt` + the letter. Otherwise, turn on `Caps Lock`.

Side effect: `Right-Shift` no longer acts as a regular `Shift` key in all layouts. If you removed the `include` line, `Right-Alt` becomes a regular `Alt` key again.

To use only `Right-Alt` again, remove the `key <RTSH>` line, keep the `include` line, and repeat steps 3 and 4.

### Uninstall

1. Restore the KDE keyboard configuration:
   ```bash
   mv ~/.config/kxkbrc.bak-polishkeys ~/.config/kxkbrc
   ```
   If there is no backup, remove only the option:
   ```bash
   kwriteconfig6 --file kxkbrc --group Layout --key Options --delete
   ```

2. Remove the XKB files:
   ```bash
   rm ~/.config/xkb/symbols/polishkeys ~/.config/xkb/rules/evdev
   ```

3. Log out and log in again.

## Build

Requires the [Rust toolchain](https://rustup.rs/) (stable).

```powershell
cargo build --release
```

The binary is `target\release\polishkeys.exe`.

Cross build from Linux (needs the `mingw-w64-gcc` package):

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

The binary is `target/x86_64-pc-windows-gnu/release/polishkeys.exe`.

Checks, CI, and the release process are in [specs/build-release.md](specs/build-release.md).

## License

[MIT](LICENSE)
