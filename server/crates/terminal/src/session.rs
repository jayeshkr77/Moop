use std::{
    collections::VecDeque,
    fs::File,
    io::{self, Read, Write},
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
    thread,
};

use bytes::Bytes;
use moop_core::terminal::{Attachment, ShellEnvironment, TerminalSize};
use rustix::process::{Pid, Signal, kill_process_group};
use tokio::sync::broadcast;

use crate::{lock, pty};

/// Output kept for browsers that connect later.
const REPLAY_BYTES: usize = 256 * 1024;
/// Chunks a slow browser may fall behind before it has to start over from the replay.
const BACKLOG: usize = 256;

struct Output {
    replay: VecDeque<u8>,
    /// None once the shell has exited, which closes every receiver.
    live: Option<broadcast::Sender<Bytes>>,
}

pub struct Session {
    pub folder: PathBuf,
    master: File,
    input: mpsc::Sender<Bytes>,
    output: Arc<Mutex<Output>>,
    group: Option<Pid>,
}

impl Session {
    pub fn start(
        shell: &ShellEnvironment,
        folder: PathBuf,
        size: TerminalSize,
        first_input: Option<Bytes>,
        on_exit: impl FnOnce() + Send + 'static,
    ) -> io::Result<Self> {
        let (master, mut child) = pty::spawn(shell, &folder, size)?;
        let output = Arc::new(Mutex::new(Output {
            replay: VecDeque::with_capacity(16 * 1024),
            live: Some(broadcast::Sender::new(BACKLOG)),
        }));

        let (input, pending) = mpsc::channel::<Bytes>();
        // Held back until the shell shows its prompt. Sent sooner, it would be shown twice.
        let mut first_input = first_input.map(|text| (input.clone(), text));

        // Terminal reads and writes block, so each session gets a thread for both.
        let (mut reader, shared) = (master.try_clone()?, output.clone());
        let group = Pid::from_raw(child.id() as i32);
        thread::Builder::new().name("terminal-output".into()).spawn(move || {
            let mut buffer = vec![0; 32 * 1024];
            // Reading fails once every program on the terminal has exited.
            while let Ok(count @ 1..) = reader.read(&mut buffer) {
                publish(&shared, &buffer[..count]);
                if let Some((input, text)) = first_input.take() {
                    let _ = input.send(text);
                }
            }
            let _ = child.wait();
            on_exit();
            lock(&shared).live = None;
        })?;

        let mut writer = master.try_clone()?;
        thread::Builder::new().name("terminal-input".into()).spawn(move || {
            while let Ok(bytes) = pending.recv() {
                if writer.write_all(&bytes).is_err() {
                    break;
                }
            }
        })?;
        Ok(Self { folder, master, input, output, group })
    }

    pub fn attach(&self) -> Option<Attachment> {
        // One lock covers both, so no output is lost or repeated in between.
        let output = lock(&self.output);
        let receiver = output.live.as_ref()?.subscribe();
        let (head, tail) = output.replay.as_slices();
        Some(Attachment { replay: Bytes::from([head, tail].concat()), output: receiver })
    }

    pub fn write(&self, input: Bytes) {
        let _ = self.input.send(input);
    }

    pub fn resize(&self, size: TerminalSize) {
        let _ = pty::set_size(&self.master, size);
    }

    /// Tells the shell its terminal is gone, as closing a terminal window does.
    pub fn hang_up(&self) {
        if let Some(group) = self.group {
            let _ = kill_process_group(group, Signal::HUP);
        }
    }
}

fn publish(output: &Mutex<Output>, bytes: &[u8]) {
    let mut output = lock(output);
    output.replay.extend(bytes);
    let excess = output.replay.len().saturating_sub(REPLAY_BYTES);
    output.replay.drain(..excess);
    if let Some(live) = &output.live {
        let _ = live.send(Bytes::copy_from_slice(bytes));
    }
}
