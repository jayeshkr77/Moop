use std::fs;

use moop_core::monitor::Memory;

pub fn read() -> Memory {
    parse(&fs::read_to_string("/proc/meminfo").unwrap_or_default())
}

fn parse(text: &str) -> Memory {
    let find = |name: &str| {
        let line = text.lines().find_map(|line| line.strip_prefix(name)?.strip_prefix(':'));
        let kilobytes: u64 =
            line.and_then(|l| l.trim().trim_end_matches(" kB").parse().ok()).unwrap_or(0);
        kilobytes * 1024
    };
    Memory {
        total: find("MemTotal"),
        available: find("MemAvailable"),
        swap_total: find("SwapTotal"),
        swap_free: find("SwapFree"),
    }
}

#[test]
fn parses_meminfo() {
    let memory = parse("MemTotal:  4 kB\nMemFree: 1 kB\nMemAvailable:   2 kB\nSwapTotal: 8 kB\n");
    let expected = Memory { total: 4096, available: 2048, swap_total: 8192, swap_free: 0 };
    assert_eq!(memory, expected);
}
