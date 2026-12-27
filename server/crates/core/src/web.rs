use crate::stream::Connecting;

/// The web browser that runs on the phone, with a display and sound of its own.
pub trait WebBrowser: Send + Sync {
    /// Connects to its display, which speaks the RFB (VNC) protocol, starting it first if needed.
    /// `scale` is how many pixels make up one unit of length. It only counts when starting.
    fn screen(&self, scale: f32) -> Connecting<'_>;
    /// Connects to its sound: 48 kHz stereo, as 16-bit little-endian samples.
    fn sound(&self) -> Connecting<'_>;
    fn is_open(&self) -> bool;
}
