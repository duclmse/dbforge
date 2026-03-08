// src-tauri/src/db/mod.rs
pub mod registry;
pub mod mysql;
pub mod postgres;
pub mod sqlite;
pub mod query_builder;

use anyhow::Result;
use crate::models::*;

/// A uniform interface over all supported database drivers.
/// Each driver module returns a type that implements this trait.
#[async_trait::async_trait]
pub trait DbConnection: Send + Sync {
    async fn list_databases(&self) -> Result<Vec<String>>;
    async fn list_tables(&self, database: &str) -> Result<Vec<TableInfo>>;
    async fn fetch_rows(&self, req: &FetchRowsRequest) -> Result<RowsResult>;
    async fn get_row_count(&self, database: &str, table: &str) -> Result<u64>;
    async fn execute_query(&self, req: &QueryRequest) -> Result<QueryResult>;
    async fn explain_query(&self, req: &QueryRequest) -> Result<String>;
    async fn get_table_schema(&self, database: &str, table: &str) -> Result<TableSchema>;
    async fn add_column(&self, req: &AddColumnRequest) -> Result<()>;
    async fn modify_column(&self, req: &ModifyColumnRequest) -> Result<()>;
    async fn drop_column(&self, req: &DropColumnRequest) -> Result<()>;
    async fn create_table(&self, database: &str, schema: &TableSchema) -> Result<()>;
    async fn drop_table(&self, database: &str, table: &str) -> Result<()>;
    async fn rename_table(&self, database: &str, old_name: &str, new_name: &str) -> Result<()>;
    async fn ping(&self) -> Result<()>;
}
