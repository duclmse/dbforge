// src-tauri/src/commands/query_editor.rs

use tauri::State;
use crate::models::{QueryRequest, QueryResult};
use crate::AppState;

#[tauri::command]
pub async fn execute_query(
    req: QueryRequest,
    state: State<'_, AppState>,
) -> Result<QueryResult, String> {
    let conn = state.pool_registry.get(req.connection_id).await.map_err(|e| e.to_string())?;
    conn.execute_query(&req).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn explain_query(
    req: QueryRequest,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let conn = state.pool_registry.get(req.connection_id).await.map_err(|e| e.to_string())?;
    conn.explain_query(&req).await.map_err(|e| e.to_string())
}
