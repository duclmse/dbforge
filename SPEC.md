# DBForge — Implementation Specification

> **Stack:** Rust · Tauri 2 · Leptos 0.7 (CSR/WASM) · sqlx 0.8 · Trunk

---

## 1. Project overview

DBForge is a desktop database management app similar to TablePlus, targeting
MySQL/MariaDB, PostgreSQL, and SQLite.

| Layer         | Technology             | Purpose                                 |
| ------------- | ---------------------- | --------------------------------------- |
| Desktop shell | Tauri 2                | Window management, OS integration, IPC  |
| Frontend UI   | Leptos 0.7 (CSR)       | Reactive component UI compiled to WASM  |
| Backend logic | Rust (Tokio async)     | DB drivers, query execution, schema DDL |
| Persistence   | tauri-plugin-store     | Saved connections stored as JSON        |
| Styling       | Plain CSS (dark theme) | CSS variables, no framework             |

---

## 2. Directory map

```
dbforge/
├── Cargo.toml                    # workspace root
├── Trunk.toml                    # Trunk build config
├── index.html                    # Trunk entry point
│
├── src/                          # Leptos frontend (compiled → WASM)
│   ├── main.rs                   # mount Leptos app, setup router
│   ├── store/mod.rs              # global reactive signals (context)
│   ├── pages/
│   │   ├── connections_page.rs   # route "/" – connection manager
│   │   └── main_workspace_page.rs# route "/workspace/:id"
│   ├── components/
│   │   ├── connection/           # connection form sub-components
│   │   ├── table_browser/        # DataGrid, FilterBar, PaginationBar
│   │   ├── query_editor/         # SqlEditor, ResultsPanel, Toolbar
│   │   ├── schema_editor/        # ColumnList, AddColumnForm, IndexPanel
│   │   └── shared/               # ObjectTree, Modal, Spinner, ErrorBanner
│   └── styles/main.css           # full dark-theme design system
│
└── src-tauri/
    ├── Cargo.toml                # backend dependencies
    ├── build.rs
    ├── tauri.conf.json
    └── src/
        ├── main.rs               # thin entry point
        ├── lib.rs                # Tauri builder, registers all commands
        ├── models/mod.rs         # ALL shared types (Serialize+Deserialize)
        ├── db/
        │   ├── mod.rs            # DbConnection trait
        │   ├── registry.rs       # PoolRegistry (UUID → Arc<dyn DbConnection>)
        │   ├── mysql.rs          # MySqlConnection implements DbConnection
        │   ├── postgres.rs       # PgConnection implements DbConnection
        │   ├── sqlite.rs         # SqliteConnection implements DbConnection
        │   └── query_builder.rs  # safe parameterised SELECT builder
        └── commands/
            ├── mod.rs
            ├── connections.rs    # list/save/delete/test/connect/disconnect
            ├── table_browser.rs  # list_databases/list_tables/fetch_rows/get_row_count
            ├── query_editor.rs   # execute_query/explain_query
            └── schema_editor.rs  # get_table_schema/add_column/modify_column/drop_column/…
```

---

## 3. IPC contract (Tauri commands)

All commands follow the pattern:

- **Input:** named Rust structs marked `#[derive(Serialize, Deserialize)]`,
  camelCase in JSON
- **Output:** `Result<T, String>` — Tauri maps to `{ data: T }` or
  `{ error: string }`
- **Frontend invocation:** `invoke("command_name", { arg: value })`

### 3.1 Connection management

| Command             | Args                       | Returns                                   |
| ------------------- | -------------------------- | ----------------------------------------- |
| `list_connections`  | —                          | `Vec<ConnectionConfig>`                   |
| `save_connection`   | `config: ConnectionConfig` | `ConnectionConfig` (with generated id)    |
| `delete_connection` | `id: Uuid`                 | `()`                                      |
| `test_connection`   | `config: ConnectionConfig` | `String` ("Connection successful in Nms") |
| `connect`           | `id: Uuid`                 | `()` (opens pool)                         |
| `disconnect`        | `id: Uuid`                 | `()` (closes pool)                        |

### 3.2 Table browser

| Command          | Args                            | Returns          |
| ---------------- | ------------------------------- | ---------------- |
| `list_databases` | `connectionId: Uuid`            | `Vec<String>`    |
| `list_tables`    | `connectionId, database`        | `Vec<TableInfo>` |
| `fetch_rows`     | `FetchRowsRequest`              | `RowsResult`     |
| `get_row_count`  | `connectionId, database, table` | `u64`            |

### 3.3 Query editor

| Command         | Args           | Returns                   |
| --------------- | -------------- | ------------------------- |
| `execute_query` | `QueryRequest` | `QueryResult`             |
| `explain_query` | `QueryRequest` | `String` (EXPLAIN output) |

### 3.4 Schema editor

| Command            | Args                                          | Returns       |
| ------------------ | --------------------------------------------- | ------------- |
| `get_table_schema` | `connectionId, database, table`               | `TableSchema` |
| `add_column`       | `AddColumnRequest`                            | `()`          |
| `modify_column`    | `ModifyColumnRequest`                         | `()`          |
| `drop_column`      | `DropColumnRequest`                           | `()`          |
| `create_table`     | `connectionId, database, schema: TableSchema` | `()`          |
| `drop_table`       | `connectionId, database, table`               | `()`          |
| `rename_table`     | `connectionId, database, oldName, newName`    | `()`          |

---

## 4. Implementation priorities (suggested order)

### Phase 1 – Plumbing (no UI needed yet)

1. **`db/mysql.rs`** — implement `connect()` + `ping()` + `list_databases()` +
   `list_tables()`
2. **`commands/connections.rs`** — wire up tauri-plugin-store for persist/load
3. **`commands/connections.rs`** — `test_connection` end-to-end

### Phase 2 – Connection page UI

4. **`pages/connections_page.rs`** — layout, saved list, connection form
5. **`components/connection/`** — ConnectionList, ConnectionForm,
   TestResultBanner
6. Navigate to `/workspace/:id` on connect

### Phase 3 – Table browser

7. **`db/mysql.rs`** — `fetch_rows()` using `query_builder::build_select_mysql`
8. **`components/shared/object_tree.rs`** — database/table tree with lazy
   loading
9. **`components/table_browser/data_grid.rs`** — virtualised grid rendering
10. **`components/table_browser/filter_bar.rs`** + **`pagination_bar.rs`**

### Phase 4 – Query editor

11. **`db/mysql.rs`** — `execute_query()` (detect SELECT vs DML, measure time)
12. **`components/query_editor/sql_editor.rs`** — CodeMirror 6 integration
13. **`components/query_editor/results_panel.rs`** — Results + Messages tabs

### Phase 5 – Schema editor

14. **`db/mysql.rs`** — `get_table_schema()` from `information_schema`
15. **`db/mysql.rs`** — `add_column()`, `modify_column()`, `drop_column()`
16. **`components/schema_editor/`** — ColumnList, AddColumnForm, IndexPanel

### Phase 6 – PostgreSQL & SQLite drivers

17. Mirror the MySQL implementations for the other two drivers

---

## 5. Key implementation notes

### Frontend → Backend IPC (Leptos)

```rust
// Pattern for calling a Tauri command from Leptos:
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;
}

// In a component:
let result = create_resource(move || (), |_| async move {
    let args = serde_wasm_bindgen::to_value(&ListConnectionsArgs {}).unwrap();
    let result = invoke("list_connections", args).await;
    serde_wasm_bindgen::from_value::<Vec<ConnectionConfig>>(result).unwrap()
});
```

### Tauri-plugin-store usage (backend)

```rust
// In a command handler, inject the store:
#[tauri::command]
async fn save_connection(
    config: ConnectionConfig,
    app: tauri::AppHandle,
) -> Result<ConnectionConfig, String> {
    let store = app.state::<tauri_plugin_store::StoreCollection<tauri::Wry>>();
    // use store.get("connections") / store.insert("connections", json!(list))
}
```

### sqlx dynamic queries (fetch_rows)

Since column names are only known at runtime, use `sqlx::query()` (not
`query_as!`) and iterate over `Row` using `row.columns()` to extract values as
`serde_json::Value`.

```rust
use sqlx::Row;
let rows = sqlx::query(&sql).fetch_all(&self.pool).await?;
let result_rows: Vec<Vec<Value>> = rows.iter().map(|row| {
    row.columns().iter().enumerate().map(|(i, col)| {
        // Use try_get::<Option<String>, _>(i) with fallback for unknown types
        row.try_get::<Option<String>, _>(i)
            .map(|v| v.map(Value::String).unwrap_or(Value::Null))
            .unwrap_or(Value::Null)
    }).collect()
}).collect();
```

### Virtual scrolling (DataGrid)

For tables with 100k+ rows, only render visible rows + ~20 overscan:

- Track `scroll_top: f64` signal on the container div
- Compute `first_visible = (scroll_top / row_height).floor() as usize`
- Render rows
  `[first_visible - overscan .. first_visible + visible_count + overscan]`
- Use a spacer div above/below the rendered rows to maintain scroll height

### SQL injection prevention

- Never interpolate user input directly into SQL strings
- Use `query_builder.rs` for the table browser (parameterised queries)
- The query editor executes raw SQL intentionally – warn users with a read-only
  mode toggle
- Identifier quoting: backticks for MySQL, double-quotes for PostgreSQL

---

## 6. Connection config storage

tauri-plugin-store writes to `~/.config/dbforge/dbforge_store.json` (Linux/Mac)
or `%APPDATA%\dbforge\dbforge_store.json` (Windows).

Schema:

```json
{
  "connections": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "label": "Production MySQL",
      "driver": "mysql",
      "host": "db.example.com",
      "port": 3306,
      "username": "admin",
      "password": "...",
      "database": "employees",
      "useTls": true,
      "caCertPath": null,
      "timeoutSecs": 30
    }
  ]
}
```

**Security note:** Passwords are stored in plaintext for now. Future: migrate to
`tauri-plugin-stronghold` (OS keychain integration).

---

## 7. Development setup

```bash
# Prerequisites
cargo install tauri-cli trunk
rustup target add wasm32-unknown-unknown

# Install JS dependencies (for CodeMirror later)
npm install

# Run in dev mode (hot reload)
cargo tauri dev

# Build release
cargo tauri build
```

---

## 8. Recommended crates to add later

| Crate                      | Purpose                                               |
| -------------------------- | ----------------------------------------------------- |
| `sqlformat`                | Format SQL in the query editor toolbar                |
| `tauri-plugin-stronghold`  | OS keychain for password storage                      |
| `async-trait`              | Required for `DbConnection` trait (add to Cargo.toml) |
| `wasm-bindgen`             | JS interop for CodeMirror 6                           |
| `serde-wasm-bindgen`       | Leptos ↔ Tauri IPC serialisation                      |
| `console_error_panic_hook` | Rust panics appear in browser devtools                |
