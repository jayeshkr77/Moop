use std::io;

use serde::{Deserialize, Serialize};
use tokio::sync::watch;

/// How the phone is doing at one moment. Sizes are in bytes.
#[derive(Clone, Debug, Serialize)]
pub struct Snapshot {
    pub cores: Vec<Core>,
    pub cpu_celsius: Option<f32>,
    pub memory: Memory,
    pub storage: Storage,
    /// Only Moop's own. Android hides other apps' processes.
    pub processes: Vec<Process>,
    pub device: Option<DeviceStatus>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Core {
    /// Share of time spent working since the previous snapshot, from 0 to 1.
    pub usage: f32,
    pub mhz: u32,
    pub max_mhz: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Memory {
    pub total: u64,
    pub available: u64,
    pub swap_total: u64,
    pub swap_free: u64,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Storage {
    pub total: u64,
    pub free: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Process {
    pub pid: i32,
    pub name: String,
    pub command: String,
    /// 1 is one core fully used.
    pub cpu: f32,
    pub memory: u64,
    /// Whether ending it is offered. Moop's own parts can't end themselves.
    pub can_end: bool,
}

/// What only Android can tell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeviceStatus {
    pub model: String,
    pub android: String,
    pub chip: String,
    pub uptime_seconds: u64,
    pub battery: Battery,
    /// Totals since the phone started.
    pub received: u64,
    pub sent: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Battery {
    pub percent: u8,
    pub charging: bool,
    /// Such as "Full" or "Discharging".
    pub status: String,
    /// What it is plugged into, if anything.
    pub source: Option<String>,
    pub health: String,
    pub technology: String,
    pub celsius: f32,
    pub volts: f32,
    /// Flowing in or out, whichever `charging` says.
    pub milliamps: u32,
    pub charge_mah: Option<u32>,
    pub design_mah: Option<u32>,
    pub minutes_to_full: Option<u32>,
}

pub trait Monitor: Send + Sync {
    /// The latest word from Android. It arrives more often while someone is watching.
    fn device(&self) -> watch::Receiver<Option<DeviceStatus>>;
    /// Watching lasts until the sampler is dropped.
    fn watch(&self) -> Box<dyn Sampler>;
    fn end_process(&self, pid: i32) -> io::Result<()>;
}

pub trait Sampler: Send {
    /// Reads files, so call it where blocking is fine.
    fn sample(&mut self) -> Snapshot;
}
