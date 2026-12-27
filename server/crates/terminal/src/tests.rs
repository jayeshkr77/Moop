use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use moop_core::terminal::ShellEnvironment;
use tokio::sync::broadcast::error::TryRecvError;

use super::*;

struct SystemShell;
impl EnvironmentSource for SystemShell {
    fn shell(&self) -> ShellEnvironment {
        ShellEnvironment {
            program: "/system/bin/sh".into(),
            args: vec![],
            variables: vec![("PATH".into(), "/system/bin".into())],
            home: std::env::temp_dir(),
        }
    }
}

fn open(input: &str) -> (ShellTerminals, TerminalId) {
    let terminals = ShellTerminals::new(Arc::new(SystemShell));
    let request = NewTerminal { input: Some(input.into()), ..Default::default() };
    let id = terminals.open(request).unwrap().id;
    (terminals, id)
}

fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(5), "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn replay(terminals: &ShellTerminals, id: TerminalId) -> String {
    terminals.attach(id).map_or(String::new(), |a| String::from_utf8_lossy(&a.replay).into_owned())
}

#[test]
fn output_is_replayed_to_a_browser_that_connects_later() {
    let (terminals, id) = open("echo $((40+2))x\n");
    wait_for("replay", || replay(&terminals, id).contains("42x"));
    assert_eq!(replay(&terminals, id).matches("echo").count(), 1, "the command is shown once");
}

#[test]
fn the_shell_owns_a_real_terminal_and_sees_resizes() {
    let (terminals, id) = open("");
    terminals.resize(id, TerminalSize { cols: 123, rows: 45 });
    terminals.write(id, "stty size; tty\n".into());
    wait_for("size", || replay(&terminals, id).contains("45 123"));
    wait_for("tty", || replay(&terminals, id).contains("/dev/pts/"));
}

#[test]
fn ctrl_c_interrupts_the_running_program() {
    let (terminals, id) = open("sleep 60\n");
    wait_for("start", || replay(&terminals, id).contains("sleep 60"));
    std::thread::sleep(Duration::from_millis(200));
    terminals.write(id, "\x03".into());
    terminals.write(id, "echo $((1+1))back\n".into());
    wait_for("prompt", || replay(&terminals, id).contains("2back"));
}

#[test]
fn exiting_removes_the_session_and_closes_the_stream() {
    let (terminals, id) = open("");
    let mut output = terminals.attach(id).unwrap().output;
    terminals.write(id, "exit\n".into());
    wait_for("removal", || terminals.list().is_empty());
    wait_for("closed stream", || matches!(output.try_recv(), Err(TryRecvError::Closed)));
}

#[test]
fn closing_ends_the_shell() {
    let (terminals, id) = open("");
    wait_for("prompt", || !replay(&terminals, id).is_empty());
    terminals.close(id);
    wait_for("removal", || terminals.list().is_empty());
}

#[test]
fn a_missing_folder_is_reported() {
    let terminals = ShellTerminals::new(Arc::new(SystemShell));
    let request = NewTerminal { folder: Some(PathBuf::from("/nowhere")), ..Default::default() };
    assert!(terminals.open(request).is_err());
    assert!(terminals.list().is_empty());
}
