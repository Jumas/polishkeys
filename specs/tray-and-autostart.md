# Tray and Autostart

## Tray Icon

`src/platform/windows/tray.rs` adds the icon to the notification area. The tooltip is `polishkeys vX.Y.Z`.

- The tray window is a hidden top-level window. A message-only window cannot take the foreground, so the menu would not close on an outside click.
- At logon the taskbar may not exist yet. If the icon cannot be added, a 2 s timer retries.
- After an Explorer restart, the `TaskbarCreated` message adds the icon again.
- An elevated process allows `TaskbarCreated` with `ChangeWindowMessageFilterEx`. Without it, UIPI drops the message.

## Tray Menu

Right-click opens the menu:

1. `polishkeys vX.Y.Z` (disabled, shows the version).
2. **Trigger** > Right Alt / Right Shift. The check mark shows the active trigger. A change takes effect at once and is saved in the registry.
3. **Autostart** > On / Off. The check mark shows whether the task exists. Both items are disabled while an earlier change still runs.
4. **Exit**: posts `WM_QUIT`.

A choice in the Autostart menu also sets `AutostartNeverAsk = 1`.

## Why a Task, Not the Run Key

Without elevation, the hook does not see input to elevated windows (UIPI). The Run key cannot start a program elevated. A Task Scheduler task with highest privileges can, without a UAC prompt at logon.

## Autostart Prompt

On launch, `autostart::maybe_prompt` shows a TaskDialog when the task does not exist and `AutostartNeverAsk` is not 1.

| Button | Result |
|--------|--------|
| Yes | Create the task (UAC prompt). If the process is not elevated, restart elevated through the task. |
| No | Nothing. Ask again on the next launch. |
| No, and don't ask again | Set `AutostartNeverAsk = 1`. |
| Esc or X | Same as "don't ask again". |

Earlier builds used the Run key. If `HKCU\...\Run\polishkeys` exists, the prompt removes it and asks again.

## Task

`src/platform/windows/startup_task.rs` calls `schtasks.exe`.

- Name: `polishkeys`.
- Trigger: logon of the current user.
- Run level: highest privileges.
- Command: the full path of the current exe.
- The exe must be in a folder that only administrators can change, for example `C:\Program Files\polishkeys`. The README tells users this. In a user folder, any program could replace the exe and run with the task's rights.
- No time limit (`PT0S`). The default 72-hour limit would stop the app.
- Priority 4 (normal). The default 7 can delay the keyboard hook.
- The task also starts and keeps running on battery power.
- `is_registered` is true only if the task starts this exact exe.
- Create and delete run through `ShellExecuteExW` with the `runas` verb. The user sees a UAC prompt unless the process is already elevated.
- The task XML is written as UTF-16 with a BOM to the temp folder and deleted after use.

## Elevated Restart

1. A non-elevated polishkeys starts and finds the task.
2. It releases the mutex and runs `schtasks /Run /TN polishkeys`.
3. The task starts the exe elevated, without a UAC prompt. The first process exits.

The same steps run right after the user creates the task from a non-elevated process.

The task does not appear in Task Manager > Startup apps. That list shows only Run keys, Startup folders, and packaged apps.
