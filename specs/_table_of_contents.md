# Spec Table of Contents

> Index of polishkeys specifications. Read only the file(s) whose **Concerns**
> match your task. Do not guess from filenames or read all of them.

## How to use this index

- `file`: path relative to `specs/`.
- `purpose`: one-line summary of the spec.
- `concerns`: keyword tags. Match them against your task.
- `depends_on`: other specs you may need for full context.

---

## Specs

### [architecture.md](architecture.md)
- **purpose**: Modules, threads, startup order, and settings.
- **concerns**: architecture, modules, threads, PlatformBackend, App, config,
  message loop, run_pumping, single instance, mutex, registry settings
- **depends_on**: none

### [hook-and-injection.md](hook-and-injection.md)
- **purpose**: The keyboard hook, the key map, and how a Polish letter is typed.
- **concerns**: WH_KEYBOARD_LL, trigger, Right Alt, Right Shift, uppercase,
  key map, virtual key, keyboard layout, SendInput, KEYEVENTF_UNICODE,
  modifiers, AltGr, stuck Ctrl, injected events
- **depends_on**: architecture.md

### [tray-and-autostart.md](tray-and-autostart.md)
- **purpose**: Tray icon and menu, autostart prompt, Task Scheduler task, elevation.
- **concerns**: tray, menu, TaskbarCreated, Trigger menu, Autostart menu, Exit,
  TaskDialog, never ask, schtasks, Task Scheduler, UAC, elevation, Run key
- **depends_on**: architecture.md, build-release.md

### [linux-xkb.md](linux-xkb.md)
- **purpose**: The Linux setup through a user XKB option, without a binary.
- **concerns**: Linux, XKB, Wayland, KDE, kxkbrc, symbols, rules, evdev,
  level3, ISO_Level3_Shift, Right Shift
- **depends_on**: none

### [build-release.md](build-release.md)
- **purpose**: Build on Windows and Linux, resources, checks, CI, audits, releases.
- **concerns**: build, cross build, mingw, winres, icon, manifest,
  version resource, clippy, rustfmt, tests, pre-commit, CI, GitHub Actions, release, tag,
  cargo-deny, deny.toml, advisories, licenses, Dependabot, CodeQL, code scanning,
  secret scanning, SonarQube Cloud, Sonar, git-cliff, cliff.toml, release notes
- **depends_on**: none

---

## Common task to spec quick map

| If your task is about | Read |
|------------------------|------|
| Understanding the whole design | architecture.md |
| Which keys give which letters, typing bugs | hook-and-injection.md |
| Tray menu, start with Windows, admin rights | tray-and-autostart.md |
| Linux support | linux-xkb.md |
| Compiling, checks, releasing | build-release.md |
