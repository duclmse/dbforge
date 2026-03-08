// src-tauri/src/commands/table_browser.rs

use tauri::State;
use uuid::Uuid;

use crate::models::{TableInfo, RowsResult, FetchRowsRequest};
use crate::AppState;

#[tauri::command]
pub async fn list_databases(
    connection_id: Uuid,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    let conn = state.pool_registry.get(connection_id).await.map_err(|e| e.to_string())?;
    conn.list_databases().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_tables(
    connection_id: Uuid,
    database: String,
    state: State<'_, AppState>,
) -> Result<Vec<TableInfo>, String> {
    let conn = state.pool_registry.get(connection_id).await.map_err(|e| e.to_string())?;
    conn.list_tables(&database).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn fetch_rows(
    req: FetchRowsRequest,
    state: State<'_, AppState>,
) -> Result<RowsResult, String> {
    let conn = state.pool_registry.get(req.connection_id).await.map_err(|e| e.to_string())?;
    conn.fetch_rows(&req).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_row_count(
    connection_id: Uuid,
    database: String,
    table: String,
    state: State<'_, AppState>,
) -> Result<u64, String> {
    let conn = state.pool_registry.get(connection_id).await.map_err(|e| e.to_string())?;
    conn.get_row_count(&database, &table).await.map_err(|e| e.to_string())
}
