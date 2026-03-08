// src-tauri/src/models/mod.rs
//
// All data types that cross the Tauri IPC boundary (frontend ↔ backend).
// Every type must derive Serialize + Deserialize so Tauri can JSON-encode them.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ─── Connection ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionConfig {
    /// Stable identifier – generated on first save, persisted in store.
    pub id: Uuid,
    /// Human-readable label shown in the sidebar (e.g. "Production MySQL").
    pub label: String,
    pub driver: DbDriver,
    pub host: String,
    pub port: u16,
    pub username: String,
    /// Stored as plaintext for now; TODO: use OS keychain via tauri-plugin-stronghold.
    pub password: String,
    pub database: Option<String>,
    /// Whether to use TLS/SSL for the connection.
    pub use_tls: bool,
    /// Optional path to a CA certificate file for TLS verification.
    pub ca_cert_path: Option<String>,
    /// Connection timeout in seconds (default: 30).
    pub timeout_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DbDriver {
    MySQL,
    PostgreSQL,
    SQLite,
}

impl DbDriver {
    pub fn default_port(&self) -> u16 {
        match self {
            DbDriver::MySQL => 3306,
            DbDriver::PostgreSQL => 5432,
            DbDriver::SQLite => 0,
        }
    }
}

// ─── Table Browser ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableInfo {
    pub name: String,
    pub table_type: TableType, // TABLE | VIEW
    pub row_count: Option<u64>,
    pub size_bytes: Option<u64>,
    pub comment: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TableType {
    Table,
    View,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchRowsRequest {
    pub connection_id: Uuid,
    pub database: String,
    pub table: String,
    pub page: u64,
    pub page_size: u64,
    /// Column name → ascending/descending
    pub sort_by: Option<SortSpec>,
    /// WHERE clause fragment (sanitised server-side; never raw SQL from user)
    pub filter: Option<FilterSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SortSpec {
    pub column: String,
    pub ascending: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterSpec {
    pub column: String,
    pub operator: FilterOperator,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterOperator {
    Equals,
    NotEquals,
    Contains,
    StartsWith,
    EndsWith,
    GreaterThan,
    LessThan,
    IsNull,
    IsNotNull,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RowsResult {
    /// Column metadata in display order.
    pub columns: Vec<ColumnMeta>,
    /// Each row is an ordered list of JSON values (aligned with `columns`).
    pub rows: Vec<Vec<serde_json::Value>>,
    pub total_rows: u64,
    pub page: u64,
    pub page_size: u64,
}

// ─── Schema ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnMeta {
    pub name: String,
    pub data_type: String,
    pub is_nullable: bool,
    pub is_primary_key: bool,
    pub is_unique: bool,
    pub is_auto_increment: bool,
    pub default_value: Option<String>,
    pub comment: Option<String>,
    pub max_length: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableSchema {
    pub database: String,
    pub table: String,
    pub columns: Vec<ColumnMeta>,
    pub indexes: Vec<IndexMeta>,
    pub foreign_keys: Vec<ForeignKeyMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexMeta {
    pub name: String,
    pub columns: Vec<String>,
    pub is_unique: bool,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForeignKeyMeta {
    pub name: String,
    pub column: String,
    pub referenced_table: String,
    pub referenced_column: String,
    pub on_delete: String,
    pub on_update: String,
}

// ─── Query Editor ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryRequest {
    pub connection_id: Uuid,
    pub database: String,
    pub sql: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryResult {
    /// Present for SELECT queries.
    pub columns: Option<Vec<ColumnMeta>>,
    pub rows: Option<Vec<Vec<serde_json::Value>>>,
    /// Present for INSERT / UPDATE / DELETE / DDL.
    pub rows_affected: Option<u64>,
    pub execution_time_ms: u64,
    pub query_plan: Option<String>, // EXPLAIN output
}

// ─── Schema editor mutations ─────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddColumnRequest {
    pub connection_id: Uuid,
    pub database: String,
    pub table: String,
    pub column: ColumnMeta,
    /// If Some, add the column AFTER this existing column name.
    pub after_column: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModifyColumnRequest {
    pub connection_id: Uuid,
    pub database: String,
    pub table: String,
    pub old_column_name: String,
    pub new_column: ColumnMeta,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DropColumnRequest {
    pub connection_id: Uuid,
    pub database: String,
    pub table: String,
    pub column_name: String,
}
