//! Browser approval: pairing requests, access tokens and their storage.

mod pairing;
mod store;

pub use pairing::Pairing;
pub use store::FileBrowserStore;
