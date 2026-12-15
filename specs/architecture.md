# Architecture

polishkeys is a Windows tray utility. Right-Alt + letter types a Polish letter in any keyboard layout.

## Modules

| File | Role |
|------|------|
| `src/main.rs` | Single instance, elevated restart, start of `App`, Ctrl+C handler |
| `src/app.rs` | `App`: installs the hook callback and runs the backend |
| `src/config/` | `AppConfig`, `ModifierKey`, the active trigger in an `AtomicU8` |
| `src/keymap/` | `KeyMap` trait and the Polish table |
| `src/errors.rs` | `AppError` and `Result` |
| `src/logging.rs` | `env_logger` setup |
| `src/platform/mod.rs` | `PlatformBackend` trait, `KeyEvent`, `HookAction` |
| `src/platform/windows/hook.rs` | `WH_KEYBOARD_LL` hook |
| `src/platform/windows/injector.rs` | `SendInput` of the Polish letter |
| `src/platform/windows/message_loop.rs` | Main message loop and `run_pumping` |
| `src/platform/windows/tray.rs` | Tray icon and menu |
| `src/platform/windows/autostart.rs` | Autostart prompt and tray actions |
| `src/platform/windows/startup_task.rs` | Task Scheduler task through `schtasks.exe` |
| `src/platform/windows/settings.rs` | Registry helpers |
| `src/platform/windows/mod.rs` | `WindowsBackend`, single-instance mutex, elevation check |

## Threads

1. The main thread owns the hook, the tray window, and the message loop.
2. Windows removes a low-level hook that does not answer in time.
3. Slow work (schtasks, UAC prompt) runs on a worker thread through `run_pumping`.
4. `run_pumping` dispatches messages on the main thread until the worker ends.
5. Only one `run_pumping` job runs at a time. A second call returns `None`.

## Startup Order

1. Load the config. Read the trigger from the registry.
2. Acquire the mutex `Local\polishkeys_single_instance`. Exit if another instance holds it.
3. If not elevated and the autostart task exists: release the mutex, run the task, and exit.
4. Install the hook. Create the tray icon. Show the autostart prompt if needed.
5. Run the message loop until `WM_QUIT`.
6. Remove the hook. If autostart asked for an elevated restart, release the mutex and run the task.

A non-elevated process gets `ERROR_ACCESS_DENIED` for the mutex of an elevated instance. This also counts as "already running".

## Settings

All values are in `HKCU\Software\polishkeys`.

| Value | Type | Meaning |
|-------|------|---------|
| `Trigger` | REG_DWORD | 0 = Right Alt, 1 = Right Shift |
| `AutostartNeverAsk` | REG_DWORD | 1 = do not show the autostart prompt |

The tray menu changes the trigger at runtime through `config::set_active_trigger`. The hook reads it on every key event.

## Logging

- Release builds have no console. Logs are not visible.
- Debug builds keep the console. The level is `Info`.
