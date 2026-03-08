// src-tauri/src/commands/schema_editor.rs

use tauri::State;
use uuid::Uuid;

use crate::models::*;
use crate::AppState;

#[tauri::command]
pub async fn get_table_schema(
    connection_id: Uuid,
    database: String,
    table: String,
    state: State<'_, AppState>,
) -> Result<TableSchema, String> {
    let conn = state.pool_registry.get(connection_id).await.map_err(|e| e.to_string())?;
    conn.get_table_schema(&database, &table).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn add_column(
    req: AddColumnRequest,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.pool_registry.get(req.connection_id).await.map_err(|e| e.to_string())?;
    conn.add_column(&req).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn modify_column(
    req: ModifyColumnRequest,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.pool_registry.get(req.connection_id).await.map_err(|e| e.to_string())?;
    conn.modify_column(&req).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn drop_column(
    req: DropColumnRequest,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.pool_registry.get(req.connection_id).await.map_err(|e| e.to_string())?;
    conn.drop_column(&req).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_table(
    connection_id: Uuid,
    database: String,
    schema: TableSchema,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.pool_registry.get(connection_id).await.map_err(|e| e.to_string())?;
    conn.create_table(&database, &schema).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn drop_table(
    connection_id: Uuid,
    database: String,
    table: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.pool_registry.get(connection_id).await.map_err(|e| e.to_string())?;
    conn.drop_table(&database, &table).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn rename_table(
    connection_id: Uuid,
    database: String,
    old_name: String,
    new_name: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.pool_registry.get(connection_id).await.map_err(|e| e.to_string())?;
    conn.rename_table(&database, &old_name, &new_name).await.map_err(|e| e.to_string())
}
