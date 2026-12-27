//! Reads how busy the phone is from what Android leaves readable to apps.

mod cpu;
mod memory;
mod processes;

use std::{io, path::PathBuf};

use moop_core::monitor::{DeviceStatus, Monitor, Sampler, Snapshot, Storage};
use rustix::process::{Pid, Signal, getpid, getppid, kill_process};
use tokio::sync::watch;

use crate::{cpu::Processor, processes::Processes};

pub struct PhoneMonitor {
    /// Storage is measured where this folder is.
    home: PathBuf,
    device: watch::Receiver<Option<DeviceStatus>>,
    watchers: watch::Sender<usize>,
}

impl PhoneMonitor {
    /// `watchers` tells how many are watching, so Android is only asked while someone looks.
    pub fn new(
        home: PathBuf,
        device: watch::Receiver<Option<DeviceStatus>>,
        watchers: watch::Sender<usize>,
    ) -> Self {
        Self { home, device, watchers }
    }
}

impl Monitor for PhoneMonitor {
    fn device(&self) -> watch::Receiver<Option<DeviceStatus>> {
        self.device.clone()
    }

    fn watch(&self) -> Box<dyn Sampler> {
        self.watchers.send_modify(|count| *count += 1);
        Box::new(PhoneSampler {
            processor: Processor::find("/sys".as_ref()),
            processes: Processes::default(),
            home: self.home.clone(),
            device: self.device.clone(),
            watchers: self.watchers.clone(),
        })
    }

    fn end_process(&self, pid: i32) -> io::Result<()> {
        // 0 and below mean whole groups of processes, and 1 is Android itself.
        if pid <= 1 {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let pid = Pid::from_raw(pid).ok_or(io::ErrorKind::InvalidInput)?;
        if is_moop(pid) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(kill_process(pid, Signal::TERM)?)
    }
}

/// This server, or the Android app that started it.
fn is_moop(pid: Pid) -> bool {
    pid == getpid() || Some(pid) == getppid()
}

struct PhoneSampler {
    processor: Processor,
    processes: Processes,
    home: PathBuf,
    device: watch::Receiver<Option<DeviceStatus>>,
    watchers: watch::Sender<usize>,
}

impl Drop for PhoneSampler {
    fn drop(&mut self) {
        self.watchers.send_modify(|count| *count -= 1);
    }
}

impl Sampler for PhoneSampler {
    fn sample(&mut self) -> Snapshot {
        let storage = rustix::fs::statvfs(&self.home).map_or_else(
            |_| Storage::default(),
            |s| Storage { total: s.f_blocks * s.f_frsize, free: s.f_bavail * s.f_frsize },
        );
        Snapshot {
            cores: self.processor.cores(),
            cpu_celsius: self.processor.celsius(),
            memory: memory::read(),
            storage,
            processes: self.processes.list(),
            device: self.device.borrow().clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_watchers_and_protects_itself() {
        let watchers = watch::Sender::new(0);
        let counted = watchers.subscribe();
        let monitor = PhoneMonitor::new("/".into(), watch::channel(None).1, watchers);
        let mut sampler = monitor.watch();
        assert_eq!(*counted.borrow(), 1);

        let snapshot = sampler.sample();
        assert!(snapshot.memory.total > 0 && snapshot.storage.total > 0);
        let me = getpid().as_raw_nonzero().get();
        assert!(snapshot.processes.iter().any(|p| p.pid == me && !p.can_end));
        assert!(monitor.end_process(me).is_err());
        assert!(monitor.end_process(-1).is_err());

        drop(sampler);
        assert_eq!(*counted.borrow(), 0);
    }
}
