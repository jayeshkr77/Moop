use std::{collections::HashMap, fs, path::Path, time::Instant};

use moop_core::monitor::Process;
use rustix::process::Pid;

use crate::is_moop;

/// Android's kernel counts processor time in hundredths of a second.
const TICKS_PER_SECOND: f32 = 100.0;

/// Remembers processor time, because usage is what changed since last time.
#[derive(Default)]
pub struct Processes {
    previous: HashMap<i32, u64>,
    at: Option<Instant>,
}

impl Processes {
    pub fn list(&mut self) -> Vec<Process> {
        let now = Instant::now();
        let elapsed = self.at.replace(now).map(|then| (now - then).as_secs_f32());
        let page = rustix::param::page_size() as u64;
        let mut ticks_now = HashMap::new();
        let mut list = Vec::new();
        for entry in fs::read_dir("/proc").into_iter().flatten().flatten() {
            let Some(pid) = entry.file_name().to_str().and_then(|n| n.parse::<i32>().ok()) else {
                continue;
            };
            let Some((ticks, pages, command)) = read(&entry.path()) else { continue };
            ticks_now.insert(pid, ticks);
            let used = self.previous.get(&pid).map_or(0, |before| ticks.saturating_sub(*before));
            let cpu =
                elapsed.filter(|e| *e > 0.0).map_or(0.0, |e| used as f32 / TICKS_PER_SECOND / e);
            list.push(Process {
                pid,
                name: name(&command),
                cpu,
                memory: pages * page,
                can_end: Pid::from_raw(pid).is_some_and(|p| !is_moop(p)),
                command,
            });
        }
        self.previous = ticks_now;
        list
    }
}

/// Processor time, resident pages and command line, or None if it's gone or not ours to see.
fn read(folder: &Path) -> Option<(u64, u64, String)> {
    let stat = fs::read_to_string(folder.join("stat")).ok()?;
    let statm = fs::read_to_string(folder.join("statm")).ok()?;
    let command = fs::read(folder.join("cmdline")).ok()?;
    let command = String::from_utf8_lossy(&command).replace('\0', " ").trim().to_owned();
    let pages = statm.split(' ').nth(1)?.parse().ok()?;
    (!command.is_empty()).then_some((ticks(&stat)?, pages, command))
}

/// Time spent in the program and in the kernel for it.
fn ticks(stat: &str) -> Option<u64> {
    // The second field is a name in brackets that may itself contain spaces and brackets.
    let mut fields = stat.rsplit_once(')')?.1.split_whitespace().skip(11);
    let (user, kernel): (u64, u64) = (fields.next()?.parse().ok()?, fields.next()?.parse().ok()?);
    Some(user + kernel)
}

fn name(command: &str) -> String {
    let program = |word: &str| word.rsplit('/').next().unwrap_or(word).to_owned();
    let mut words = command.split(' ');
    let first = program(words.next().unwrap_or_default());
    match first.as_str() {
        "moop.phone" => "Moop app".into(),
        "libmoop.so" => "Moop server".into(),
        "node" if command.contains("code-server") => "VS Code server".into(),
        // The script says more than the name of the interpreter.
        "node" | "python" | "python3" | "java" => match words.find(|w| !w.starts_with('-')) {
            Some(script) => format!("{first} {}", program(script)),
            None => first,
        },
        _ => first,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_time_past_odd_names() {
        let stat = "12 (a) b) S 1 12 12 0 -1 4194304 1 2 3 4 70 30 0 0 20 0 1 0 5 6 7";
        assert_eq!(ticks(stat), Some(100));
        assert_eq!(ticks("nonsense"), None);
    }

    #[test]
    fn names_are_readable() {
        assert_eq!(name("/x/bin/python -u /home/app/main.py --port 1"), "python main.py");
        assert_eq!(name("/x/lib/node /x/lib/code-server/out/node/entry"), "VS Code server");
        assert_eq!(name("bash --rcfile x"), "bash");
    }
}
