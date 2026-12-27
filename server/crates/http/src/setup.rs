use axum::extract::{Path, State};
use moop_core::setup::Part;

use crate::Services;

/// Progress arrives over /api/events.
pub async fn start(State(services): State<Services>, Path(part): Path<Part>) {
    services.setup.start(part);
}
