// src-tauri/src/db/registry.rs
//
// Holds a map of UUID → live connection pool so the same pool is reused
// across multiple Tauri command invocations.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;
use anyhow::{Result, bail};

use crate::db::DbConnection;
use crate::models::{ConnectionConfig, DbDriver};

pub struct PoolRegistry {
    pools: Arc<RwLock<HashMap<Uuid, Arc<dyn DbConnection>>>>,
}

impl PoolRegistry {
    pub fn new() -> Self {
        Self {
            pools: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Open (or reuse) a connection pool for the given config.
    pub async fn connect(&self, config: &ConnectionConfig) -> Result<()> {
        let pool: Arc<dyn DbConnection> = match config.driver {
            DbDriver::MySQL => {
                let conn = crate::db::mysql::MySqlConnection::connect(config).await?;
                Arc::new(conn)
            }
            DbDriver::PostgreSQL => {
                let conn = crate::db::postgres::PgConnection::connect(config).await?;
                Arc::new(conn)
            }
            DbDriver::SQLite => {
                let conn = crate::db::sqlite::SqliteConnection::connect(config).await?;
                Arc::new(conn)
            }
        };

        let mut guard = self.pools.write().await;
        guard.insert(config.id, pool);
        Ok(())
    }

    pub async fn disconnect(&self, id: Uuid) -> Result<()> {
        let mut guard = self.pools.write().await;
        guard.remove(&id);
        Ok(())
    }

    /// Borrow a live pool by connection ID.
    pub async fn get(&self, id: Uuid) -> Result<Arc<dyn DbConnection>> {
        let guard = self.pools.read().await;
        match guard.get(&id) {
            Some(pool) => Ok(Arc::clone(pool)),
            None => bail!("No active connection for id {id}. Call connect() first."),
        }
    }

    pub async fn is_connected(&self, id: Uuid) -> bool {
        let guard = self.pools.read().await;
        guard.contains_key(&id)
    }
}
