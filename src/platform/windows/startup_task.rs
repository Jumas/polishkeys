//! Autostart through a Task Scheduler task that runs with highest privileges.
//!
//! The Run key cannot elevate. Without elevation the keyboard hook does not
//! see input for elevated windows (UIPI), for example an admin Total Commander.

use super::settings::wide;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, GetExitCodeProcess, INFINITE, WaitForSingleObject,
};
use windows_sys::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

const TASK_NAME: &str = env!("CARGO_PKG_NAME");

/// True only if the task exists and starts this exact executable.
pub fn is_registered() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let output = Command::new("schtasks.exe")
        .args(["/Query", "/TN", TASK_NAME, "/XML"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match output {
        Ok(out) if out.status.success() => {
            let xml = String::from_utf8_lossy(&out.stdout).to_lowercase();
            let expected = format!("<command>{}</command>", xml_escape(&exe)).to_lowercase();
            xml.contains(&expected)
        }
        _ => false,
    }
}

/// Starts the task now. It needs no UAC prompt, so a non-elevated
/// process can use it to restart itself elevated.
pub fn run() -> bool {
    let status = Command::new("schtasks.exe")
        .args(["/Run", "/TN", TASK_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    match status {
        Ok(s) if s.success() => true,
        other => {
            log::warn!("Cannot start the autostart task: {:?}", other);
            false
        }
    }
}

/// Shows a UAC prompt unless the process is already elevated.
/// Returns true if the task was created.
pub fn register() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        log::warn!("Cannot resolve executable path for autostart");
        return false;
    };
    let xml_path = std::env::temp_dir().join("polishkeys_task.xml");
    // schtasks /XML expects UTF-16 with a byte order mark.
    let bytes: Vec<u8> = std::iter::once(0xFEFF)
        .chain(task_xml(&exe).encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect();
    if let Err(e) = std::fs::write(&xml_path, bytes) {
        log::warn!("Cannot write {}: {}", xml_path.display(), e);
        return false;
    }

    let params = format!(
        "/Create /TN \"{}\" /XML \"{}\" /F",
        TASK_NAME,
        xml_path.display()
    );
    let code = run_elevated("schtasks.exe", &params);
    let _ = std::fs::remove_file(&xml_path);

    match code {
        Some(0) => {
            log::info!("Autostart task created for {}", exe.display());
            true
        }
        other => {
            log::warn!("Autostart task was not created (exit code {:?})", other);
            false
        }
    }
}

/// Shows a UAC prompt unless the process is already elevated.
/// Returns true if the task was deleted.
pub fn unregister() -> bool {
    let params = format!("/Delete /TN \"{}\" /F", TASK_NAME);
    match run_elevated("schtasks.exe", &params) {
        Some(0) => {
            log::info!("Autostart task deleted.");
            true
        }
        other => {
            log::warn!("Autostart task was not deleted (exit code {:?})", other);
            false
        }
    }
}

fn run_elevated(file: &str, params: &str) -> Option<u32> {
    let verb = wide("runas");
    let file = wide(file);
    let params = wide(params);
    unsafe {
        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS;
        info.lpVerb = verb.as_ptr();
        info.lpFile = file.as_ptr();
        info.lpParameters = params.as_ptr();
        info.nShow = SW_HIDE;
        // Fails when the user declines the UAC prompt.
        if ShellExecuteExW(&mut info) == 0 || info.hProcess.is_null() {
            return None;
        }
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut code = 0u32;
        let ok = GetExitCodeProcess(info.hProcess, &mut code);
        CloseHandle(info.hProcess);
        (ok != 0).then_some(code)
    }
}

fn current_user() -> String {
    let user = std::env::var("USERNAME").unwrap_or_default();
    match std::env::var("USERDOMAIN") {
        Ok(domain) if !domain.is_empty() => format!("{}\\{}", domain, user),
        _ => user,
    }
}

fn xml_escape(path: &Path) -> String {
    escape(&path.display().to_string())
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn task_xml(exe: &Path) -> String {
    let user = escape(&current_user());
    let dir = exe.parent().map(PathBuf::from).unwrap_or_default();
    // ExecutionTimeLimit PT0S: the default limit (72 hours) would stop the app.
    // Priority 4 is normal; the default 7 can delay the keyboard hook.
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Description>Polish diacritics input (polishkeys)</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
      <UserId>{user}</UserId>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>{user}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>false</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{command}</Command>
      <WorkingDirectory>{dir}</WorkingDirectory>
    </Exec>
  </Actions>
</Task>
"#,
        user = user,
        command = xml_escape(exe),
        dir = xml_escape(&dir),
    )
}
