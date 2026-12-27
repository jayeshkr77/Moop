use crate::stream::Connecting;

/// VS Code's own web server.
pub trait Editor: Send + Sync {
    /// Opens an HTTP connection to it, starting it first if needed.
    fn connect(&self) -> Connecting<'_>;
}
