use std::{
    fs::File,
    io,
    os::{fd::OwnedFd, unix::process::CommandExt},
    path::Path,
    process::{Child, Command, Stdio},
};

use moop_core::terminal::{ShellEnvironment, TerminalSize};
use rustix::{
    fs::{Mode, OFlags},
    process::{ioctl_tiocsctty, setsid},
    pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt},
    termios::{Winsize, tcsetwinsize},
};

/// Starts a shell on a new pseudo-terminal and returns our end of it.
pub fn spawn(
    shell: &ShellEnvironment,
    folder: &Path,
    size: TerminalSize,
) -> io::Result<(File, Child)> {
    let master = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC)?;
    grantpt(&master)?;
    unlockpt(&master)?;
    let flags = OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC;
    let slave: OwnedFd = rustix::fs::open(ptsname(&master, Vec::new())?, flags, Mode::empty())?;
    set_size(&master, size)?;

    let mut command = Command::new(&shell.program);
    command
        .args(&shell.args)
        .env_clear()
        .envs(shell.variables.iter().map(|(k, v)| (k, v)))
        .env("TERM", "xterm-256color")
        .env("COLORTERM", "truecolor")
        .env("PWD", folder)
        .current_dir(folder)
        .stdin(Stdio::from(slave.try_clone()?))
        .stdout(Stdio::from(slave.try_clone()?))
        .stderr(Stdio::from(slave));
    // SAFETY: runs between fork and exec, and only makes direct system calls.
    unsafe {
        command.pre_exec(|| {
            setsid()?;
            ioctl_tiocsctty(rustix::stdio::stdin())?;
            Ok(())
        });
    }
    let child = command.spawn()?;
    Ok((File::from(master), child))
}

pub fn set_size(master: impl std::os::fd::AsFd, size: TerminalSize) -> io::Result<()> {
    let size =
        Winsize { ws_col: size.cols.max(2), ws_row: size.rows.max(1), ws_xpixel: 0, ws_ypixel: 0 };
    Ok(tcsetwinsize(master, size)?)
}
