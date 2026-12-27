//! Runs a program that listens on a private socket, only while someone uses it.

use std::{
    fs, io,
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    pin::Pin,
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context, Poll},
    time::Duration,
};

use moop_core::stream::Stream;
use rustix::process::{
    Pid, Signal, WaitOptions, kill_process_group, set_parent_process_death_signal, waitpid,
};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::UnixStream,
    sync::Mutex,
    time::sleep,
};

const START_TIME: Duration = Duration::from_secs(40);
const CHECK: Duration = Duration::from_secs(60);
/// Minutes without any connection before it is stopped to free memory.
const IDLE_CHECKS: u32 = 15;

type Prepare = Box<dyn Fn() -> io::Result<Command> + Send + Sync>;

pub struct OnDemand {
    name: &'static str,
    /// Only this app can reach it, so the program needs no password of its own.
    socket: PathBuf,
    prepare: Prepare,
    child: Arc<Mutex<Option<Child>>>,
    connections: Arc<AtomicUsize>,
}

impl OnDemand {
    /// `prepare` returns the command that makes the program listen on `socket`.
    pub fn new(
        name: &'static str,
        socket: PathBuf,
        prepare: impl Fn() -> io::Result<Command> + Send + Sync + 'static,
    ) -> Self {
        // A socket left by an earlier run has nobody behind it.
        let _ = fs::remove_file(&socket);
        let prepare = Box::new(prepare);
        Self { name, socket, prepare, child: Arc::default(), connections: Arc::default() }
    }

    pub fn socket(&self) -> &Path {
        &self.socket
    }

    /// Connects to the program, starting it first if needed.
    pub async fn connect(&self) -> io::Result<Box<dyn Stream>> {
        let stream = self.open().await?;
        self.connections.fetch_add(1, Ordering::Relaxed);
        Ok(Box::new(Counted { stream, connections: self.connections.clone() }))
    }

    async fn open(&self) -> io::Result<UnixStream> {
        if let Ok(stream) = UnixStream::connect(&self.socket).await {
            return Ok(stream);
        }
        // Held while starting, so requests that arrive together start it only once.
        let mut child = self.child.lock().await;
        if let Ok(stream) = UnixStream::connect(&self.socket).await {
            return Ok(stream);
        }
        if let Some(mut old) = child.take() {
            stop(&mut old);
        }
        let _ = fs::remove_file(&self.socket);
        let started = child.insert(start((self.prepare)()?)?);
        let deadline = tokio::time::Instant::now() + START_TIME;
        loop {
            sleep(Duration::from_millis(100)).await;
            if let Ok(stream) = UnixStream::connect(&self.socket).await {
                self.stop_when_idle();
                return Ok(stream);
            }
            if let Some(status) = started.try_wait()? {
                *child = None;
                return Err(io::Error::other(format!("{} stopped: {status}", self.name)));
            }
            if tokio::time::Instant::now() > deadline {
                stop(started);
                *child = None;
                return Err(io::Error::other(format!("{} took too long to start", self.name)));
            }
        }
    }

    fn stop_when_idle(&self) {
        let (child, connections) = (self.child.clone(), self.connections.clone());
        tokio::spawn(async move {
            let mut idle = 0;
            while idle < IDLE_CHECKS {
                sleep(CHECK).await;
                idle = if connections.load(Ordering::Relaxed) == 0 { idle + 1 } else { 0 };
            }
            if let Some(mut child) = child.lock().await.take() {
                stop(&mut child);
            }
        });
    }
}

fn start(mut command: Command) -> io::Result<Child> {
    command.process_group(0).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    // SAFETY: runs between fork and exec, and only makes a direct system call.
    unsafe {
        command.pre_exec(|| Ok(set_parent_process_death_signal(Some(Signal::TERM))?));
    }
    command.spawn()
}

/// Asks the program and everything in its process group to finish.
fn stop(child: &mut Child) {
    let Some(pid) = Pid::from_raw(child.id() as i32) else { return };
    let _ = kill_process_group(pid, Signal::TERM);
    // Collected later in the background, so that it doesn't stay behind as a zombie.
    std::thread::spawn(move || waitpid(Some(pid), WaitOptions::empty()));
}

/// A connection that is counted for as long as it is open.
struct Counted {
    stream: UnixStream,
    connections: Arc<AtomicUsize>,
}

impl Drop for Counted {
    fn drop(&mut self) {
        self.connections.fetch_sub(1, Ordering::Relaxed);
    }
}

impl AsyncRead for Counted {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_read(context, buffer)
    }
}

impl AsyncWrite for Counted {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.stream).poll_write(context, bytes)
    }

    fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(context)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(context)
    }
}
