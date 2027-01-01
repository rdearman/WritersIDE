//! Bounded execution for non-interactive external tools.
//!
//! Interactive plugin terminal handoffs intentionally use their specialised
//! lifecycle in `story-plugin-host`; this runner is for captured, finite tasks.

use std::{
    io::{Read, Write},
    process::{Child, Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};
use thiserror::Error;

#[derive(Clone, Copy, Debug)]
pub struct ProcessLimits {
    pub timeout: Duration,
    pub stdout_bytes: usize,
    pub stderr_bytes: usize,
}

#[derive(Debug, Error)]
pub enum ProcessError {
    #[error("could not start external process: {0}")]
    Launch(#[from] std::io::Error),
    #[error("external process exceeded its {0:?} timeout and was terminated")]
    Timeout(Duration),
    #[error("external process {stream} exceeded the {limit}-byte output limit")]
    OutputLimit { stream: &'static str, limit: usize },
    #[error("external process I/O worker failed: {0}")]
    Worker(String),
}

/// Runs a configured command with bounded runtime and captured output.
///
/// When `stdin` is provided it is written concurrently with output draining,
/// so a child which does not read input cannot block timeout enforcement.
pub fn run_bounded(
    command: &mut Command,
    stdin: Option<&[u8]>,
    limits: ProcessLimits,
) -> Result<Output, ProcessError> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn()?;
    thread::scope(|scope| {
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| ProcessError::Worker("stdout pipe was unavailable".into()))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| ProcessError::Worker("stderr pipe was unavailable".into()))?;
        let stdout_reader = scope.spawn(move || read_capped(stdout, limits.stdout_bytes));
        let stderr_reader = scope.spawn(move || read_capped(stderr, limits.stderr_bytes));
        let input_writer = stdin.map(|bytes| {
            let mut input = child.stdin.take();
            scope.spawn(move || match input.as_mut() {
                Some(input) => input.write_all(bytes),
                None => Err(std::io::Error::other("stdin pipe was unavailable")),
            })
        });

        let deadline = Instant::now() + limits.timeout;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
                Ok(None) => {
                    terminate_child(&mut child);
                    let _ = child.wait();
                    join_writer(input_writer);
                    let _ = stdout_reader.join();
                    let _ = stderr_reader.join();
                    return Err(ProcessError::Timeout(limits.timeout));
                }
                Err(error) => {
                    terminate_child(&mut child);
                    let _ = child.wait();
                    join_writer(input_writer);
                    let _ = stdout_reader.join();
                    let _ = stderr_reader.join();
                    return Err(ProcessError::Worker(format!("wait for child: {error}")));
                }
            }
        };

        // A helper may leave descendants holding a captured pipe open after
        // the direct child exits. They share the isolated process group on Unix.
        terminate_process_group(child.id());
        if let Some(writer) = input_writer {
            match writer.join() {
                Ok(Ok(())) => {}
                Ok(Err(_error)) if !status.success() => {}
                Ok(Err(error)) => {
                    let _ = stdout_reader.join();
                    let _ = stderr_reader.join();
                    return Err(ProcessError::Worker(format!("write child stdin: {error}")));
                }
                Err(_) => {
                    let _ = stdout_reader.join();
                    let _ = stderr_reader.join();
                    return Err(ProcessError::Worker("stdin writer panicked".into()));
                }
            }
        }
        let (stdout, stdout_exceeded) = stdout_reader
            .join()
            .map_err(|_| ProcessError::Worker("stdout reader panicked".into()))?
            .map_err(|error| ProcessError::Worker(format!("read child stdout: {error}")))?;
        let (stderr, stderr_exceeded) = stderr_reader
            .join()
            .map_err(|_| ProcessError::Worker("stderr reader panicked".into()))?
            .map_err(|error| ProcessError::Worker(format!("read child stderr: {error}")))?;
        if stdout_exceeded {
            return Err(ProcessError::OutputLimit {
                stream: "stdout",
                limit: limits.stdout_bytes,
            });
        }
        if stderr_exceeded {
            return Err(ProcessError::OutputLimit {
                stream: "stderr",
                limit: limits.stderr_bytes,
            });
        }
        Ok(Output {
            status,
            stdout,
            stderr,
        })
    })
}

fn join_writer(writer: Option<thread::ScopedJoinHandle<'_, std::io::Result<()>>>) {
    if let Some(writer) = writer {
        let _ = writer.join();
    }
}

fn read_capped(mut reader: impl Read, limit: usize) -> std::io::Result<(Vec<u8>, bool)> {
    let mut output = Vec::with_capacity(limit.saturating_add(1).min(8192));
    let mut exceeded = false;
    let mut buffer = [0u8; 8192];
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        let remaining = limit.saturating_add(1).saturating_sub(output.len());
        output.extend_from_slice(&buffer[..count.min(remaining)]);
        exceeded |= count > remaining;
    }
    exceeded |= output.len() > limit;
    output.truncate(limit);
    Ok((output, exceeded))
}

fn terminate_child(child: &mut Child) {
    terminate_process_group(child.id());
    let _ = child.kill();
}

fn terminate_process_group(child_id: u32) {
    #[cfg(unix)]
    if let Ok(pid) = i32::try_from(child_id) {
        // SAFETY: the child was placed in a new process group immediately
        // before spawn; this targets only that child and its descendants.
        unsafe { libc::kill(-pid, libc::SIGKILL) };
    }
    #[cfg(not(unix))]
    let _ = child_id;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits(timeout: Duration, stdout_bytes: usize, stderr_bytes: usize) -> ProcessLimits {
        ProcessLimits {
            timeout,
            stdout_bytes,
            stderr_bytes,
        }
    }

    #[cfg(unix)]
    #[test]
    fn bounded_process_runner_times_out_and_cleans_up_the_process_group() {
        let directory = tempfile::tempdir().unwrap();
        let child_pid_path = directory.path().join("descendant.pid");
        let started = Instant::now();
        let mut command = Command::new("sh");
        command.args([
            "-c",
            &format!("sleep 10 & echo $! > '{}'; wait", child_pid_path.display()),
        ]);
        assert!(matches!(
            run_bounded(&mut command, None, limits(Duration::from_millis(120), 1024, 1024)),
            Err(ProcessError::Timeout(duration)) if duration == Duration::from_millis(120)
        ));
        assert!(started.elapsed() < Duration::from_secs(2));
        let child_pid = std::fs::read_to_string(child_pid_path)
            .unwrap()
            .trim()
            .parse::<libc::pid_t>()
            .unwrap();
        let terminated = (0..100).any(|_| {
            #[cfg(target_os = "linux")]
            if let Ok(stat) = std::fs::read_to_string(format!("/proc/{child_pid}/stat")) {
                if stat
                    .rsplit_once(')')
                    .and_then(|(_, state)| state.trim_start().chars().next())
                    == Some('Z')
                {
                    return true;
                }
            }
            // SAFETY: signal zero only checks whether this test-owned child
            // process still exists; it cannot send a signal or affect others.
            let exists = unsafe { libc::kill(child_pid, 0) } == 0;
            if !exists && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH) {
                return true;
            }
            thread::sleep(Duration::from_millis(10));
            false
        });
        assert!(terminated, "timed-out child process survived cleanup");
    }

    #[cfg(unix)]
    #[test]
    fn bounded_process_runner_caps_captured_output() {
        let mut command = Command::new("sh");
        command.args(["-c", "yes wide | head -c 100000"]);
        assert!(matches!(
            run_bounded(&mut command, None, limits(Duration::from_secs(2), 128, 128)),
            Err(ProcessError::OutputLimit {
                stream: "stdout",
                limit: 128
            })
        ));
    }

    #[cfg(unix)]
    #[test]
    fn bounded_runner_does_not_block_timeout_while_writing_child_input() {
        let mut command = Command::new("sh");
        command.args(["-c", "sleep 10"]);
        let input = vec![b'x'; 1024 * 1024];
        let started = Instant::now();
        assert!(matches!(
            run_bounded(
                &mut command,
                Some(&input),
                limits(Duration::from_millis(120), 128, 128)
            ),
            Err(ProcessError::Timeout(_))
        ));
        assert!(started.elapsed() < Duration::from_secs(2));
    }
}
