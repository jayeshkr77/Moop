//! Runs Chromium on a private display, which viewers connect to.

use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex, PoisonError},
};

use moop_core::{stream::Connecting, terminal::EnvironmentSource, web::WebBrowser};
use moop_ondemand::OnDemand;
use tokio::net::UnixStream;

const SCRIPT: &str = include_str!("desk.sh");
const WINDOW_RULES: &str = include_str!("openbox.xml");
/// Used until the person changes them.
const PREFERENCES: &str = include_str!("preferences.json");

pub struct Chromium {
    desk: OnDemand,
    sound: PathBuf,
    scale: Arc<Mutex<f32>>,
}

impl Chromium {
    /// `folder` must be private to this app: whoever can use its sockets controls the browser.
    pub fn new(environment: Arc<dyn EnvironmentSource>, program: PathBuf, folder: PathBuf) -> Self {
        let sound = folder.join("sound.sock");
        let scale = Arc::new(Mutex::new(1.0));
        let wanted = scale.clone();
        let desk = OnDemand::new("Chromium", folder.join("screen.sock"), move || {
            let scale = *wanted.lock().unwrap_or_else(PoisonError::into_inner);
            command(&*environment, &program, &folder, scale)
        });
        Self { desk, sound, scale }
    }
}

impl WebBrowser for Chromium {
    fn screen(&self, scale: f32) -> Connecting<'_> {
        *self.scale.lock().unwrap_or_else(PoisonError::into_inner) = scale;
        Box::pin(self.desk.connect())
    }

    fn sound(&self) -> Connecting<'_> {
        Box::pin(async { Ok(Box::new(UnixStream::connect(&self.sound).await?) as Box<_>) })
    }

    fn is_open(&self) -> bool {
        // The script removes it first when Chromium closes.
        self.desk.socket().exists()
    }
}

fn command(
    environment: &dyn EnvironmentSource,
    program: &Path,
    folder: &Path,
    scale: f32,
) -> io::Result<Command> {
    if !program.exists() {
        return Err(io::Error::other("Chromium isn't installed yet."));
    }
    let shell = environment.shell();
    fs::create_dir_all(folder)?;
    fs::write(folder.join("openbox.xml"), WINDOW_RULES)?;
    let profile = shell.home.join(".config/chromium/Default");
    if !profile.exists() {
        fs::create_dir_all(&profile)?;
        fs::write(profile.join("Preferences"), PREFERENCES)?;
    }
    let mut command = Command::new(shell.program);
    command
        .args(["-c", SCRIPT])
        .env_clear()
        .envs(shell.variables)
        .env("FOLDER", folder)
        .env("SCALE", scale.clamp(1.0, 3.0).to_string())
        .current_dir(shell.home);
    Ok(command)
}
