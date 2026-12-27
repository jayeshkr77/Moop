use std::{
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

use moop_core::monitor::Core;
use rustix::thread::{CpuSet, sched_getaffinity, sched_setaffinity};

/// Android hides /proc/stat from apps, but not how long each core has been idle.
pub struct Processor {
    cores: Vec<CoreFiles>,
    thermometers: Vec<PathBuf>,
}

struct CoreFiles {
    number: usize,
    clock: PathBuf,
    max_mhz: u32,
    /// Microseconds spent in each kind of sleep.
    idle: Vec<PathBuf>,
    previous: Option<(Instant, u64)>,
}

impl Processor {
    pub fn find(sys: &Path) -> Self {
        let cores = (0..).map_while(|number| {
            let folder = sys.join(format!("devices/system/cpu/cpu{number}"));
            folder.exists().then(|| CoreFiles {
                number,
                clock: folder.join("cpufreq/scaling_cur_freq"),
                max_mhz: number_in(&folder.join("cpufreq/cpuinfo_max_freq")) as u32 / 1000,
                idle: (0..)
                    .map(|state| folder.join(format!("cpuidle/state{state}/time")))
                    .take_while(|file| file.exists())
                    .collect(),
                previous: None,
            })
        });
        let zones = fs::read_dir(sys.join("class/thermal")).into_iter().flatten().flatten();
        let on_cpu = |zone: &PathBuf| {
            fs::read_to_string(zone.join("type"))
                .is_ok_and(|kind| kind.starts_with("cpu") && kind.trim_end().ends_with("-usr"))
        };
        let thermometers = zones.map(|z| z.path()).filter(on_cpu).map(|z| z.join("temp")).collect();
        Self { cores: cores.collect(), thermometers }
    }

    pub fn cores(&mut self) -> Vec<Core> {
        // All clocks first, because measuring the cores gives them some work.
        let clocks: Vec<_> = self.cores.iter().map(|c| number_in(&c.clock) as u32 / 1000).collect();
        let allowed = sched_getaffinity(None);
        let cores =
            self.cores.iter_mut().zip(clocks).map(|(core, mhz)| core.measure(mhz)).collect();
        if let Ok(allowed) = allowed {
            let _ = sched_setaffinity(None, &allowed);
        }
        cores
    }

    /// The hottest part of the processor.
    pub fn celsius(&self) -> Option<f32> {
        self.thermometers.iter().map(|t| number_in(t)).max().map(|m| m as f32 / 1000.0)
    }
}

impl CoreFiles {
    fn measure(&mut self, mhz: u32) -> Core {
        // Sleep is only counted once it ends. Running here for a moment wakes the core, or one
        // that slept throughout would look like one that worked throughout.
        let mut only_this = CpuSet::new();
        only_this.set(self.number);
        let _ = sched_setaffinity(None, &only_this);

        let now = Instant::now();
        let idle = self.idle.iter().map(|file| number_in(file)).sum();
        let usage = self.previous.replace((now, idle)).map_or(0.0, |(then, before)| {
            busy_share(idle.saturating_sub(before), (now - then).as_micros() as u64)
        });
        Core { usage, mhz, max_mhz: self.max_mhz }
    }
}

fn busy_share(idle: u64, elapsed: u64) -> f32 {
    if elapsed == 0 {
        return 0.0;
    }
    (1.0 - idle as f32 / elapsed as f32).clamp(0.0, 1.0)
}

fn number_in(file: &Path) -> u64 {
    fs::read_to_string(file).ok().and_then(|text| text.trim().parse().ok()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_clocks_and_temperature() {
        let sys = tempfile::tempdir().unwrap();
        let write = |path: &str, text: &str| {
            let path = sys.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        write("devices/system/cpu/cpu0/cpufreq/scaling_cur_freq", "1804800\n");
        write("devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq", "2323200\n");
        write("devices/system/cpu/cpu0/cpuidle/state0/time", "5\n");
        write("class/thermal/thermal_zone0/type", "cpu-0-0-usr\n");
        write("class/thermal/thermal_zone0/temp", "45100\n");
        write("class/thermal/thermal_zone1/type", "battery\n");
        write("class/thermal/thermal_zone1/temp", "99000\n");

        let mut processor = Processor::find(sys.path());
        let cores = processor.cores();
        assert_eq!((cores.len(), cores[0].mhz, cores[0].max_mhz), (1, 1804, 2323));
        assert_eq!(processor.celsius(), Some(45.1));
        // No idle time has passed, so it must have been busy.
        std::thread::sleep(std::time::Duration::from_millis(2));
        assert_eq!(processor.cores()[0].usage, 1.0);
    }

    #[test]
    fn share_stays_within_bounds() {
        assert_eq!(busy_share(250, 1000), 0.75);
        assert_eq!(busy_share(1200, 1000), 0.0);
        assert_eq!(busy_share(0, 0), 0.0);
    }
}
