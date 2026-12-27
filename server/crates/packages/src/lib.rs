//! Developer tools: Termux packages, relocated to run inside this app.

mod bootstrap;
mod download;
mod installer;
mod relocate;

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
    thread,
};

use moop_core::{
    setup::{Part, Setup, SetupStatus},
    terminal::{EnvironmentSource, ShellEnvironment},
};
use tokio::sync::watch;

/// Shell start-up files, written next to the tools.
const SHELL_FILES: [(&str, &str); 3] = [
    ("common.sh", include_str!("shell/common.sh")),
    ("mkshrc", include_str!("shell/mkshrc")),
    ("bashrc", include_str!("shell/bashrc")),
];

/// The tools under `<files>/usr`, and the home folder beside them.
pub struct Toolchain {
    layout: Layout,
    bootstrap: PathBuf,
    tools: Arc<watch::Sender<SetupStatus>>,
    browser: Arc<watch::Sender<SetupStatus>>,
    /// Packages can only be installed by one thing at a time.
    turn: Arc<Mutex<()>>,
}

#[derive(Clone)]
pub(crate) struct Layout {
    prefix: PathBuf,
    home: PathBuf,
    shell: PathBuf,
    /// For programs that run before the tools bring their own.
    temporary: PathBuf,
    files: PathBuf,
}

impl Toolchain {
    /// `files` must be the app's `/data/data/<id>/files`, the location packages are patched for.
    pub fn new(files: &Path, bootstrap: PathBuf) -> std::io::Result<Self> {
        let layout = Layout {
            prefix: files.join("usr"),
            home: files.join("home"),
            shell: files.join("shell"),
            temporary: files.join("tmp"),
            files: files.to_owned(),
        };
        for folder in [&layout.home, &layout.shell, &layout.temporary] {
            fs::create_dir_all(folder)?;
        }
        for (name, text) in SHELL_FILES {
            fs::write(layout.shell.join(name), text)?;
        }
        installer::update_repacker(&layout.prefix)?;
        let status = |part| {
            let ready = layout.marker(part).exists();
            let status = if ready { SetupStatus::Ready } else { SetupStatus::Missing };
            Arc::new(watch::Sender::new(status))
        };
        let (tools, browser) = (status(Part::Tools), status(Part::Browser));
        Ok(Self { layout, bootstrap, tools, browser, turn: Arc::default() })
    }

    fn sender(&self, part: Part) -> &Arc<watch::Sender<SetupStatus>> {
        match part {
            Part::Tools => &self.tools,
            Part::Browser => &self.browser,
        }
    }

    /// VS Code's server. It exists once setup has finished.
    pub fn code_server(&self) -> PathBuf {
        self.layout.prefix.join("bin/code-server")
    }

    pub fn chromium(&self) -> PathBuf {
        self.layout.prefix.join("bin/chromium-browser")
    }

    pub fn home(&self) -> &Path {
        &self.layout.home
    }
}

impl Setup for Toolchain {
    fn status(&self, part: Part) -> watch::Receiver<SetupStatus> {
        self.sender(part).subscribe()
    }

    fn start(&self, part: Part) {
        let started = self.sender(part).send_if_modified(|status| {
            let idle = matches!(status, SetupStatus::Missing | SetupStatus::Failed { .. });
            if idle {
                *status =
                    SetupStatus::Running { step: "Waiting to start".into(), detail: String::new() };
            }
            idle
        });
        if !started {
            return;
        }
        let (layout, bootstrap) = (self.layout.clone(), self.bootstrap.clone());
        let (status, turn) = (self.sender(part).clone(), self.turn.clone());
        thread::spawn(move || {
            let _turn = turn.lock().unwrap_or_else(PoisonError::into_inner);
            let report = |step: &str, detail: &str| {
                let (step, detail) = (step.to_owned(), detail.to_owned());
                status.send_replace(SetupStatus::Running { step, detail });
            };
            let outcome = match installer::run(part, &layout, &bootstrap, &report) {
                Ok(()) => SetupStatus::Ready,
                Err(e) => SetupStatus::Failed { message: e.to_string() },
            };
            status.send_replace(outcome);
        });
    }
}

impl EnvironmentSource for Toolchain {
    fn shell(&self) -> ShellEnvironment {
        self.layout.shell()
    }
}

impl Layout {
    /// Written last, so an interrupted setup is never mistaken for a finished one.
    fn marker(&self, part: Part) -> PathBuf {
        self.files.join(match part {
            Part::Tools => "tools-ready",
            Part::Browser => "browser-ready",
        })
    }

    fn shell(&self) -> ShellEnvironment {
        let bash = self.prefix.join("bin/bash");
        let installed = bash.exists();
        let text = |path: &Path| path.to_string_lossy().into_owned();
        let bin = text(&self.prefix.join("bin"));
        let mut variables = vec![
            ("HOME".into(), text(&self.home)),
            ("LANG".into(), "en_US.UTF-8".into()),
            ("MOOP_SHELL".into(), text(&self.shell)),
            ("ANDROID_ROOT".into(), "/system".into()),
            ("ANDROID_DATA".into(), "/data".into()),
        ];
        if installed {
            variables.extend([
                ("PREFIX".into(), text(&self.prefix)),
                ("TMPDIR".into(), text(&self.prefix.join("tmp"))),
                ("PATH".into(), format!("{bin}:/system/bin")),
                ("SHELL".into(), text(&bash)),
            ]);
        } else {
            variables.extend([
                ("TMPDIR".into(), text(&self.temporary)),
                ("PATH".into(), "/system/bin".into()),
                ("SHELL".into(), "/system/bin/sh".into()),
                // Read by Android's shell when it starts.
                ("ENV".into(), text(&self.shell.join("mkshrc"))),
            ]);
        }
        // Certificates and time zone data live where the system says they do.
        for name in
            ["ANDROID_ART_ROOT", "ANDROID_I18N_ROOT", "ANDROID_TZDATA_ROOT", "BOOTCLASSPATH"]
        {
            if let Ok(value) = std::env::var(name) {
                variables.push((name.into(), value));
            }
        }
        ShellEnvironment {
            program: if installed { bash } else { "/system/bin/sh".into() },
            args: if installed {
                vec!["--rcfile".into(), text(&self.shell.join("bashrc"))]
            } else {
                vec![]
            },
            variables,
            home: self.home.clone(),
        }
    }
}
