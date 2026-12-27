use axum::{Json, extract::State};
use serde_json::{Value, json};

use crate::Services;

pub async fn show(State(services): State<Services>) -> Json<Value> {
    Json(json!({ "device": *services.device_name, "version": env!("CARGO_PKG_VERSION") }))
}
