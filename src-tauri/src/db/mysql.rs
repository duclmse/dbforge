// src-tauri/src/db/mysql.rs
//
// MySQL / MariaDB driver backed by sqlx::MySqlPool.
//
// ── Implementation checklist ────────────────────────────────────────────────
// [ ] connect()          – build connection string, create MySqlPool
// [ ] list_databases()   – SHOW DATABASES
// [ ] list_tables()      – SELECT from information_schema.TABLES
// [ ] fetch_rows()       – paginated SELECT with optional ORDER BY / WHERE
// [ ] get_row_count()    – SELECT COUNT(*) FROM `db`.`table`
// [ ] execute_query()    – arbitrary SQL, detect DML vs SELECT
// [ ] explain_query()    – EXPLAIN <sql>
// [ ] get_table_schema() – information_schema.COLUMNS + STATISTICS + KEY_COLUMN_USAGE
// [ ] add_column()       – ALTER TABLE … ADD COLUMN
// [ ] modify_column()    – ALTER TABLE … MODIFY COLUMN
// [ ] drop_column()      – ALTER TABLE … DROP COLUMN
// [ ] create_table()     – CREATE TABLE … (build DDL from TableSchema)
// [ ] drop_table()       – DROP TABLE `db`.`table`
// [ ] rename_table()     – RENAME TABLE `old` TO `new`
// [ ] ping()             – SELECT 1

use anyhow::Result;
use async_trait::async_trait;
use sqlx::mysql::{MySqlPool, MySqlPoolOptions};

use crate::db::DbConnection;
use crate::models::*;

pub struct MySqlConnection {
    pool: MySqlPool,
}

impl MySqlConnection {
    pub async fn connect(config: &ConnectionConfig) -> Result<Self> {
        // TODO: Build DSN from config fields, respect use_tls and ca_cert_path
        // Format: mysql://user:pass@host:port/database?ssl-mode=REQUIRED
        let dsn = build_dsn(config);
        let pool = MySqlPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(std::time::Duration::from_secs(config.timeout_secs))
            .connect(&dsn)
            .await?;
        Ok(Self { pool })
    }
}

fn build_dsn(config: &ConnectionConfig) -> String {
    // TODO: URL-encode username/password, handle optional database
    let db = config.database.as_deref().unwrap_or("");
    let tls = if config.use_tls { "?ssl-mode=REQUIRED" } else { "" };
    format!(
        "mysql://{}:{}@{}:{}/{}{}",
        config.username, config.password, config.host, config.port, db, tls
    )
}

#[async_trait]
impl DbConnection for MySqlConnection {
    async fn ping(&self) -> Result<()> {
        sqlx::query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }

    async fn list_databases(&self) -> Result<Vec<String>> {
        // TODO: SHOW DATABASES, filter system databases (information_schema, mysql, …)
        todo!("list_databases")
    }

    async fn list_tables(&self, database: &str) -> Result<Vec<TableInfo>> {
        // TODO: SELECT TABLE_NAME, TABLE_TYPE, TABLE_ROWS, DATA_LENGTH, TABLE_COMMENT
        //       FROM information_schema.TABLES WHERE TABLE_SCHEMA = ?
        todo!("list_tables")
    }

    async fn fetch_rows(&self, req: &FetchRowsRequest) -> Result<RowsResult> {
        // TODO: Use query_builder::build_select to produce safe parameterised SQL
        todo!("fetch_rows")
    }

    async fn get_row_count(&self, database: &str, table: &str) -> Result<u64> {
        // TODO: SELECT COUNT(*) FROM `database`.`table`
        todo!("get_row_count")
    }

    async fn execute_query(&self, req: &QueryRequest) -> Result<QueryResult> {
        // TODO: Run req.sql; detect SELECT vs DML by inspecting first token
        todo!("execute_query")
    }

    async fn explain_query(&self, req: &QueryRequest) -> Result<String> {
        // TODO: EXPLAIN FORMAT=TREE <sql>
        todo!("explain_query")
    }

    async fn get_table_schema(&self, database: &str, table: &str) -> Result<TableSchema> {
        // TODO: JOIN information_schema.COLUMNS, STATISTICS, KEY_COLUMN_USAGE
        todo!("get_table_schema")
    }

    async fn add_column(&self, req: &AddColumnRequest) -> Result<()> {
        // TODO: ALTER TABLE `db`.`table` ADD COLUMN <ddl> [AFTER `col`]
        todo!("add_column")
    }

    async fn modify_column(&self, req: &ModifyColumnRequest) -> Result<()> {
        // TODO: ALTER TABLE `db`.`table` CHANGE COLUMN `old` <new_ddl>
        todo!("modify_column")
    }

    async fn drop_column(&self, req: &DropColumnRequest) -> Result<()> {
        // TODO: ALTER TABLE `db`.`table` DROP COLUMN `col`
        todo!("drop_column")
    }

    async fn create_table(&self, database: &str, schema: &TableSchema) -> Result<()> {
        // TODO: Build CREATE TABLE DDL from TableSchema columns + indexes
        todo!("create_table")
    }

    async fn drop_table(&self, database: &str, table: &str) -> Result<()> {
        // TODO: DROP TABLE `database`.`table`
        todo!("drop_table")
    }

    async fn rename_table(&self, database: &str, old_name: &str, new_name: &str) -> Result<()> {
        // TODO: RENAME TABLE `database`.`old_name` TO `database`.`new_name`
        todo!("rename_table")
    }
}
