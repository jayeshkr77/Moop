//! Runs code-server, VS Code's web version.

use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

use moop_core::{editor::Editor, stream::Connecting, terminal::EnvironmentSource};
use moop_ondemand::OnDemand;

/// Used until the person changes them. VS Code follows Moop's light or dark mode.
const SETTINGS: &str = r#"{
  "window.autoDetectColorScheme": true,
  "workbench.secondarySideBar.defaultVisibility": "hidden",
  "workbench.startupEditor": "none"
}
"#;

pub struct CodeServer(OnDemand);

impl CodeServer {
    pub fn new(environment: Arc<dyn EnvironmentSource>, program: PathBuf, socket: PathBuf) -> Self {
        let listen_on = socket.clone();
        Self(OnDemand::new("VS Code", socket, move || command(&*environment, &program, &listen_on)))
    }
}

impl Editor for CodeServer {
    fn connect(&self) -> Connecting<'_> {
        Box::pin(self.0.connect())
    }
}

fn command(
    environment: &dyn EnvironmentSource,
    program: &Path,
    socket: &Path,
) -> io::Result<Command> {
    if !program.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "VS Code isn't installed yet"));
    }
    let shell = environment.shell();
    write_settings(&shell.home)?;
    let mut command = Command::new(program);
    command
        .arg("--socket")
        .arg(socket)
        .args(["--auth", "none", "--disable-telemetry", "--disable-update-check"])
        .env_clear()
        .envs(shell.variables)
        // The package has an unfilled placeholder where its default for this should be.
        .env("XDG_CONFIG_HOME", shell.home.join(".config"))
        .current_dir(shell.home);
    Ok(command)
}

fn write_settings(home: &Path) -> io::Result<()> {
    let folder = home.join(".local/share/code-server/User");
    let file = folder.join("settings.json");
    if file.exists() {
        return Ok(());
    }
    fs::create_dir_all(folder)?;
    fs::write(file, SETTINGS)
}
