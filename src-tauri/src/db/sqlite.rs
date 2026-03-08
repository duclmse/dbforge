// src-tauri/src/db/sqlite.rs
//
// SQLite driver backed by sqlx::SqlitePool.
//
// ── Key SQL differences ─────────────────────────────────────────────────────
// - list_databases()   → always returns ["main"] for SQLite
// - list_tables()      → SELECT name FROM sqlite_master WHERE type='table'
// - get_table_schema() → PRAGMA table_info(table_name)
// - add_column()       → ALTER TABLE table ADD COLUMN … (SQLite is limited)
// - modify_column()    → Not natively supported; requires table recreation
// - drop_column()      → Supported only in SQLite ≥ 3.35.0
// - DSN format         → sqlite:///path/to/file.db
// ────────────────────────────────────────────────────────────────────────────

use anyhow::Result;
use async_trait::async_trait;
use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};

use crate::db::DbConnection;
use crate::models::*;

pub struct SqliteConnection {
    pool: SqlitePool,
}

impl SqliteConnection {
    pub async fn connect(config: &ConnectionConfig) -> Result<Self> {
        // For SQLite, host field holds the file path
        let dsn = format!("sqlite://{}", config.host);
        let pool = SqlitePoolOptions::new()
            .max_connections(1) // SQLite is single-writer
            .connect(&dsn)
            .await?;
        Ok(Self { pool })
    }
}

#[async_trait]
impl DbConnection for SqliteConnection {
    async fn ping(&self) -> Result<()> {
        sqlx::query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }

    async fn list_databases(&self) -> Result<Vec<String>> {
        Ok(vec!["main".to_string()])
    }

    async fn list_tables(&self, _database: &str) -> Result<Vec<TableInfo>> { todo!() }
    async fn fetch_rows(&self, _req: &FetchRowsRequest) -> Result<RowsResult> { todo!() }
    async fn get_row_count(&self, _database: &str, _table: &str) -> Result<u64> { todo!() }
    async fn execute_query(&self, _req: &QueryRequest) -> Result<QueryResult> { todo!() }
    async fn explain_query(&self, _req: &QueryRequest) -> Result<String> { todo!() }
    async fn get_table_schema(&self, _database: &str, _table: &str) -> Result<TableSchema> { todo!() }
    async fn add_column(&self, _req: &AddColumnRequest) -> Result<()> { todo!() }
    async fn modify_column(&self, _req: &ModifyColumnRequest) -> Result<()> { todo!() }
    async fn drop_column(&self, _req: &DropColumnRequest) -> Result<()> { todo!() }
    async fn create_table(&self, _database: &str, _schema: &TableSchema) -> Result<()> { todo!() }
    async fn drop_table(&self, _database: &str, _table: &str) -> Result<()> { todo!() }
    async fn rename_table(&self, _database: &str, _old_name: &str, _new_name: &str) -> Result<()> { todo!() }
}
