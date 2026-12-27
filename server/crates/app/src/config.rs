use std::path::PathBuf;

#[derive(Debug)]
pub struct Config {
    /// Private server state: certificates and approved browsers.
    pub data_dir: PathBuf,
    /// Where the home folder and developer tools live.
    pub files_dir: PathBuf,
    /// The packed base system for the developer tools.
    pub bootstrap: PathBuf,
    /// Files that may be deleted at any time.
    pub cache_dir: PathBuf,
    pub device_name: String,
    pub https_port: u16,
    pub http_port: u16,
}

impl Config {
    /// Parses `--data DIR --files DIR --cache DIR --bootstrap ZIP [--name NAME]
    /// [--https-port N] [--http-port N]`.
    pub fn from_args(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let (mut data_dir, mut files_dir, mut cache_dir, mut bootstrap) = (None, None, None, None);
        let mut device_name = "Phone".to_owned();
        let (mut https_port, mut http_port) = (8443, 8080);
        while let Some(flag) = args.next() {
            let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
            let port = |v: &str| v.parse().map_err(|_| format!("{flag}: not a port: {v}"));
            match flag.as_str() {
                "--data" => data_dir = Some(PathBuf::from(value)),
                "--files" => files_dir = Some(PathBuf::from(value)),
                "--cache" => cache_dir = Some(PathBuf::from(value)),
                "--bootstrap" => bootstrap = Some(PathBuf::from(value)),
                "--name" => device_name = value,
                "--https-port" => https_port = port(&value)?,
                "--http-port" => http_port = port(&value)?,
                _ => return Err(format!("unknown option {flag}")),
            }
        }
        Ok(Self {
            data_dir: data_dir.ok_or("--data is required")?,
            files_dir: files_dir.ok_or("--files is required")?,
            cache_dir: cache_dir.ok_or("--cache is required")?,
            bootstrap: bootstrap.ok_or("--bootstrap is required")?,
            device_name,
            https_port,
            http_port,
        })
    }
}
