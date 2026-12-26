use crate::{engine::Stop, say};
use std::{
    env,
    io::Read,
    os::windows::{io::AsRawHandle, process::CommandExt},
    process::{Child, Command, Stdio},
    sync::mpsc::channel,
    thread,
    time::Duration,
};
use windows::{
    Win32::{
        Foundation::HANDLE,
        System::JobObjects::{AssignProcessToJobObject, CreateJobObjectW, TerminateJobObject},
    },
    core::Owned,
};

const NO_WINDOW: u32 = 0x0800_0000;
const PAUSE: Duration = Duration::from_millis(50);
const REASON_WAIT: Duration = Duration::from_millis(500);
const REASON_LENGTH: usize = 300;

/// Runs the line as it would run in the Command Prompt, without a window, and waits for it to end.
pub fn run(line: &str, stop: &Stop) -> Result<(), String> {
    let failed = |reason: String| say!("Perintah gagal: {}", "The command failed: {}", reason);
    let mut command = Command::new("cmd.exe");
    command.raw_arg(format!("/D /S /C \"{line}\"")).creation_flags(NO_WINDOW);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    if let Some(home) = env::home_dir() {
        command.current_dir(home);
    }
    let mut child = command.spawn().map_err(|error| failed(error.to_string()))?;
    // Everything the command starts joins its job, so that all of it can be stopped at once.
    let job = join_job(&child).map_err(|error| {
        let _ = child.kill();
        failed(error.message())
    })?;

    // Read beside the wait, as a full pipe would hold the command up. A program it leaves open keeps the pipe open too.
    let (send, reason) = channel();
    if let Some(mut errors) = child.stderr.take() {
        thread::spawn(move || {
            let mut text = Vec::new();
            let _ = errors.read_to_end(&mut text);
            let _ = send.send(String::from_utf8_lossy(&text).trim().to_string());
        });
    }
    let status = loop {
        match child.try_wait().map_err(|error| failed(error.to_string()))? {
            Some(status) => break status,
            None if stop.wait(PAUSE) => {
                return unsafe { TerminateJobObject(*job, 1) }.map_err(|error| failed(error.message()));
            }
            None => {}
        }
    };
    if status.success() {
        return Ok(());
    }
    let reason: String = reason.recv_timeout(REASON_WAIT).unwrap_or_default().chars().take(REASON_LENGTH).collect();
    Err(failed(format!("{} {reason}", status.code().unwrap_or(-1)).trim().to_string()))
}

fn join_job(child: &Child) -> windows::core::Result<Owned<HANDLE>> {
    unsafe {
        let job = Owned::new(CreateJobObjectW(None, None)?);
        AssignProcessToJobObject(*job, HANDLE(child.as_raw_handle()))?;
        Ok(job)
    }
}

#[cfg(test)]
mod tests;
