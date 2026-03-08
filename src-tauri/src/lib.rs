// src-tauri/src/lib.rs
//
// Tauri application entry point.
// All heavy logic lives in sub-modules; this file wires everything together.

mod commands;
mod db;
mod models;

use tauri::Manager;
use tracing_subscriber::{fmt, EnvFilter};

/// Shared application state injected into every Tauri command handler.
pub struct AppState {
    /// Pool registry – keyed by connection UUID.
    pub pool_registry: db::registry::PoolRegistry,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialise structured logging (RUST_LOG controls verbosity).
    fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    tauri::Builder::default()
        // ── Plugins ──────────────────────────────────────────────────────────
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        // ── State ────────────────────────────────────────────────────────────
        .manage(AppState {
            pool_registry: db::registry::PoolRegistry::new(),
        })
        // ── Commands ─────────────────────────────────────────────────────────
        .invoke_handler(tauri::generate_handler![
            // Connection management
            commands::connections::list_connections,
            commands::connections::save_connection,
            commands::connections::delete_connection,
            commands::connections::test_connection,
            commands::connections::connect,
            commands::connections::disconnect,

            // Table browser
            commands::table_browser::list_databases,
            commands::table_browser::list_tables,
            commands::table_browser::fetch_rows,
            commands::table_browser::get_row_count,

            // SQL query editor
            commands::query_editor::execute_query,
            commands::query_editor::explain_query,

            // Schema editor
            commands::schema_editor::get_table_schema,
            commands::schema_editor::add_column,
            commands::schema_editor::modify_column,
            commands::schema_editor::drop_column,
            commands::schema_editor::create_table,
            commands::schema_editor::drop_table,
            commands::schema_editor::rename_table,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
