use std::{
    fs::{self, OpenOptions, Permissions},
    io::{self, BufRead, BufReader, Write},
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Command, Stdio},
    thread,
    time::Duration,
};

use moop_core::setup::Part;

use crate::{Layout, bootstrap, download};

const REPACKER: &str = "bin/moop-dpkg";
const REPACK_SCRIPT: &str = include_str!("moop-dpkg.sh");
/// The community repository, which has VS Code, is sometimes unreadable for a few minutes
/// while it is being updated.
const UPDATE_ATTEMPTS: u32 = 10;
const UPDATE_PAUSE: Duration = Duration::from_secs(45);

type Report<'a> = &'a dyn Fn(&str, &str);

/// Safe to repeat: apt skips whatever is already installed.
pub fn run(part: Part, layout: &Layout, archive: &Path, report: Report) -> io::Result<()> {
    if !layout.prefix.join(REPACKER).exists() {
        report("Unpacking the base system", "");
        bootstrap::unpack(archive, &layout.prefix)?;
        configure(&layout.prefix)?;
    }
    let apt = Apt { layout, report };
    apt.update("Checking for packages")?;
    match part {
        Part::Tools => {
            let python = ["python", "python-pip", "python-ensurepip-wheels", "git", "tur-repo"];
            apt.install("Installing Python and Git", &python)?;
            apt.update("Checking for VS Code")?;
            apt.install("Installing VS Code", &["code-server"])?;
            fs::create_dir_all(layout.home.join("projects"))?;
        }
        Part::Browser => {
            apt.install("Preparing", &["x11-repo"])?;
            apt.update("Checking for Chromium")?;
            // A display to draw on, something to place its windows, and sound.
            let desk = ["tigervnc", "openbox", "pulseaudio"];
            apt.install("Installing Chromium", &[&desk[..], &["chromium"]].concat())?;
        }
    }
    // The downloads take up almost half as much as what was installed from them.
    apt.run("Finishing", &["clean"])?;
    fs::write(layout.marker(part), "")
}

/// Makes apt install every package through our repacking step.
fn configure(prefix: &Path) -> io::Result<()> {
    let options = prefix.join("etc/apt/apt.conf.d");
    fs::create_dir_all(&options)?;
    let script = prefix.join(REPACKER);
    fs::write(options.join("99moop"), format!("Dir::Bin::dpkg \"{}\";\n", script.display()))?;
    write_repacker(prefix)
}

/// Replaces the repacking step left by an earlier version of Moop.
pub fn update_repacker(prefix: &Path) -> io::Result<()> {
    if prefix.join(REPACKER).exists() { write_repacker(prefix) } else { Ok(()) }
}

fn write_repacker(prefix: &Path) -> io::Result<()> {
    let script = prefix.join(REPACKER);
    fs::write(&script, REPACK_SCRIPT)?;
    fs::set_permissions(&script, Permissions::from_mode(0o700))
}

struct Apt<'a> {
    layout: &'a Layout,
    report: Report<'a>,
}

impl Apt<'_> {
    fn update(&self, step: &str) -> io::Result<()> {
        // Without this setting apt reports success even when a list could not be fetched.
        let arguments = ["update", "-o", "APT::Update::Error-Mode=any"];
        for attempt in 1.. {
            match self.run(step, &arguments) {
                Ok(()) => return Ok(()),
                Err(e) if attempt == UPDATE_ATTEMPTS => return Err(e),
                Err(_) => {
                    (self.report)(step, "The package server isn't ready. Trying again shortly.");
                    thread::sleep(UPDATE_PAUSE);
                }
            }
        }
        unreachable!("the loop returns on its last attempt")
    }

    fn install(&self, step: &str, packages: &[&str]) -> io::Result<()> {
        let mut arguments = vec!["install", "-y", "--no-install-recommends"];
        arguments.extend(["-o", "Dpkg::Options::=--force-confnew"]);
        arguments.extend(packages);
        self.download(step, &arguments)?;
        self.run(step, &arguments)
    }

    /// Fetches what `arguments` would install. Whatever is missing afterwards, apt fetches.
    fn download(&self, step: &str, arguments: &[&str]) -> io::Result<()> {
        let read = |program: &str, arguments: &[&str]| -> io::Result<String> {
            let output = self.command(program).args(arguments).output()?;
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        };
        let list = read("apt-get", &[arguments, &["--print-uris", "-qq"]].concat())?;
        let folder = read("apt-config", &["shell", "FOLDER", "Dir::Cache::Archives/d"])?;
        // FOLDER='/data/.../archives/'
        let Some(folder) = folder.split('\'').nth(1) else { return Ok(()) };
        let megabytes = |bytes: u64| bytes.div_ceil(1_000_000);
        download::fetch(
            &self.layout.prefix.join("bin/curl"),
            &self.layout.shell().variables,
            Path::new(folder),
            &download::parse(&list),
            &|done, total| {
                let detail = format!("Downloaded {} of {} MB", megabytes(done), megabytes(total));
                (self.report)(step, &detail);
            },
        )
    }

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(self.layout.prefix.join("bin").join(program));
        command
            .env_clear()
            .envs(self.layout.shell().variables)
            .env("DEBIAN_FRONTEND", "noninteractive")
            .current_dir(&self.layout.home)
            .stdin(Stdio::null());
        command
    }

    fn run(&self, step: &str, arguments: &[&str]) -> io::Result<()> {
        (self.report)(step, "");
        let log_path = self.layout.home.join(".moop-setup.log");
        let mut log = OpenOptions::new().create(true).append(true).open(log_path)?;
        let mut child = self
            .command("apt-get")
            .args(arguments)
            .stdout(Stdio::piped())
            .stderr(log.try_clone()?)
            .spawn()?;
        let output = child.stdout.take().expect("stdout is piped");
        for line in BufReader::new(output).split(b'\n') {
            let line = String::from_utf8_lossy(&line?).trim().to_owned();
            writeln!(log, "{line}")?;
            if let Some(detail) = describe(&line) {
                (self.report)(step, &detail);
            }
        }
        if child.wait()?.success() {
            return Ok(());
        }
        Err(io::Error::other(format!(
            "{step} failed. Check the internet connection and free space, then try again. \
             Details are in .moop-setup.log in Home."
        )))
    }
}

/// Turns apt's output into something worth showing.
fn describe(line: &str) -> Option<String> {
    let word = |n: usize| line.split_whitespace().nth(n);
    if line.starts_with("Get:") {
        // Get:3 https://host stable/main aarch64 python aarch64 3.14 [4901 kB]
        return word(4).filter(|_| word(6).is_some()).map(|name| format!("Downloading {name}"));
    }
    match word(0)? {
        "Unpacking" => Some(format!("Unpacking {}", word(1)?)),
        "Setting" => Some(format!("Setting up {}", word(2)?)),
        "Need" => Some(line.to_owned()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::describe;

    #[test]
    fn summarises_apt_output() {
        let get = "Get:6 https://x stable/main aarch64 python aarch64 3.14.11 [4901 kB]";
        assert_eq!(describe(get).unwrap(), "Downloading python");
        assert_eq!(describe("Setting up git (2.98.0) ...").unwrap(), "Setting up git");
        assert_eq!(describe("Get:1 https://x stable InRelease [14 kB]"), None);
        assert_eq!(describe(""), None);
    }
}
