// src-tauri/src/commands/connections.rs
//
// Tauri IPC commands for managing saved connections.
// Persistence is handled by tauri-plugin-store (writes to dbforge_store.json).
//
// ── Store schema ─────────────────────────────────────────────────────────────
// {
//   "connections": [ ConnectionConfig, … ]
// }
// ─────────────────────────────────────────────────────────────────────────────

use tauri::State;
use uuid::Uuid;

use crate::models::ConnectionConfig;
use crate::AppState;

const STORE_KEY: &str = "connections";

/// Return all saved connections (passwords included – app is local-only for now).
#[tauri::command]
pub async fn list_connections(
    // TODO: inject tauri_plugin_store::Store and deserialise STORE_KEY
) -> Result<Vec<ConnectionConfig>, String> {
    // TODO: store.get(STORE_KEY) → Vec<ConnectionConfig>
    todo!("list_connections")
}

/// Upsert a connection (insert if new UUID, replace if existing).
#[tauri::command]
pub async fn save_connection(
    config: ConnectionConfig,
    // TODO: inject Store
) -> Result<ConnectionConfig, String> {
    // TODO: load list, upsert by id, persist
    todo!("save_connection")
}

/// Remove a saved connection and disconnect its pool if active.
#[tauri::command]
pub async fn delete_connection(
    id: Uuid,
    state: State<'_, AppState>,
    // TODO: inject Store
) -> Result<(), String> {
    // TODO: remove from store, call state.pool_registry.disconnect(id)
    todo!("delete_connection")
}

/// Open a temporary connection and ping the server – does NOT persist.
#[tauri::command]
pub async fn test_connection(
    config: ConnectionConfig,
    state: State<'_, AppState>,
) -> Result<String, String> {
    // TODO: state.pool_registry.connect(&config).await
    //       then .get(config.id).ping().await
    //       then .disconnect(config.id).await
    //       return "Connection successful" or propagate error message
    todo!("test_connection")
}

/// Open a persistent pool for an existing saved connection.
#[tauri::command]
pub async fn connect(
    id: Uuid,
    state: State<'_, AppState>,
    // TODO: inject Store to load ConnectionConfig by id
) -> Result<(), String> {
    // TODO: load config from store, state.pool_registry.connect(&config).await
    todo!("connect")
}

/// Close the pool for an active connection.
#[tauri::command]
pub async fn disconnect(
    id: Uuid,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .pool_registry
        .disconnect(id)
        .await
        .map_err(|e| e.to_string())
}
