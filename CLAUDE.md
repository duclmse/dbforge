# CLAUDE.md — DBForge Project Guide

This file is the authoritative reference for AI-assisted development on DBForge.
Read it fully before writing any code. When in doubt, re-read the relevant
section.

---

## 1. Project identity

DBForge is a **desktop database management GUI** (think TablePlus/DBeaver) built
with:

| Layer           | Tech                     | Version |
| --------------- | ------------------------ | ------- |
| Desktop shell   | Tauri                    | 2.x     |
| Frontend UI     | Leptos (CSR/WASM)        | 0.7     |
| Frontend router | leptos_router            | 0.7     |
| Build tool      | Trunk                    | latest  |
| DB drivers      | sqlx                     | 0.8     |
| Async runtime   | Tokio                    | 1.x     |
| Persistence     | tauri-plugin-store       | 2.x     |
| Styling         | Plain CSS (no framework) | —       |

**Target databases:** MySQL/MariaDB, PostgreSQL, SQLite.

The app has **two layers that never share code**:

- `src/` — Leptos frontend, compiles to WASM via Trunk, runs in the WebView
- `src-tauri/src/` — Rust backend, runs natively, exposes Tauri IPC commands

---

## 2. Non-negotiable rules

These rules must **never** be violated. If a task seems to require violating
one, stop and ask.

### 2.1 No SQL injection — ever

- **Table browser:** always use `db/query_builder.rs`. Never build a SELECT
  string by string-concatenating user input.
- **Schema DDL:** always quote identifiers. MySQL: `` `identifier` ``,
  PostgreSQL: `"identifier"`. Use `escape_identifier()` from `query_builder.rs`.
- **Query editor:** the user deliberately writes raw SQL — that is the one
  intentional exception. Do not sanitise it. Do add a "read-only mode" toggle
  (future).
- **Bind parameters:** use `sqlx` `?` placeholders (MySQL) or `$1` placeholders
  (PostgreSQL) for all user-supplied _values_. Never `.to_string()` a value into
  a query.

### 2.2 IPC types live only in `models/mod.rs`

Every type that crosses the Tauri IPC boundary must be defined in
`src-tauri/src/models/mod.rs`. No exceptions. Types must derive `Serialize`,
`Deserialize`, `Debug`, and `Clone`. All fields use
`#[serde(rename_all = "camelCase")]` at the struct level.

### 2.3 Leptos signals, not direct mutation

All UI state changes must go through Leptos reactive signals (`RwSignal`,
`ReadSignal`, `WriteSignal`). Never mutate a `Vec` or `HashMap` stored in a
`use_state` outside of a signal setter. Never call `.set()` inside a `view!`
macro body — only in event handlers or async closures.

### 2.4 `async_trait` required for `DbConnection`

The `DbConnection` trait uses `#[async_trait::async_trait]`. Every
`impl DbConnection for X` must also be annotated with `#[async_trait]`. Missing
this causes a cryptic compile error.

### 2.5 One pool per connection UUID

`PoolRegistry` in `db/registry.rs` is the single owner of all live sqlx pools.
Never create a pool inside a command handler directly. Always call
`state.pool_registry.connect(&config).await` then
`state.pool_registry.get(id).await` to retrieve it.

### 2.6 CSS variables only — no hardcoded colours

All colours, spacings, and font references in CSS must use the CSS custom
properties defined at the top of `src/styles/main.css`. Example: use
`var(--accent)`, never `#89b4fa`.

---

## 3. Architecture overview

```
┌─────────────────────────────────────────────────────────┐
│  Leptos frontend  (src/)                                │
│                                                         │
│  pages/connections_page.rs ──► route "/"                │
│  pages/main_workspace_page.rs ► route "/workspace/:id"  │
│                                                         │
│  components/                                            │
│    connection/      ← connection list + form            │
│    table_browser/   ← DataGrid, FilterBar, Pagination   │
│    query_editor/    ← SqlEditor, ResultsPanel, Toolbar  │
│    schema_editor/   ← ColumnList, AddColumnForm, Index  │
│    shared/          ← ObjectTree, Modal, Spinner, Error │
│                                                         │
│  store/mod.rs       ← global reactive context signals  │
└──────────────────┬──────────────────────────────────────┘
                   │  window.__TAURI__.core.invoke()
                   │  (Tauri IPC bridge)
┌──────────────────▼──────────────────────────────────────┐
│  Tauri backend  (src-tauri/src/)                        │
│                                                         │
│  lib.rs           ← registers ALL commands              │
│  models/mod.rs    ← ALL shared types                    │
│                                                         │
│  commands/                                              │
│    connections.rs  ← list/save/delete/test/connect      │
│    table_browser.rs← list_databases/tables/fetch_rows   │
│    query_editor.rs ← execute_query/explain_query        │
│    schema_editor.rs← get_schema/add/modify/drop cols    │
│                                                         │
│  db/                                                    │
│    mod.rs          ← DbConnection trait (14 methods)    │
│    registry.rs     ← PoolRegistry (UUID → Arc<dyn DB>)  │
│    mysql.rs        ← MySqlConnection impl               │
│    postgres.rs     ← PgConnection impl                  │
│    sqlite.rs       ← SqliteConnection impl              │
│    query_builder.rs← safe SELECT builder (implemented)  │
└─────────────────────────────────────────────────────────┘
```

---

## 4. IPC contract — the complete command list

All commands return `Result<T, String>`. On the frontend, errors arrive as a
rejected promise.

### Connection management (`commands/connections.rs`)

```
list_connections()                        → Vec<ConnectionConfig>
save_connection(config)                   → ConnectionConfig
delete_connection(id: Uuid)               → ()
test_connection(config)                   → String   // "OK in 42ms" or error
connect(id: Uuid)                         → ()       // opens pool in registry
disconnect(id: Uuid)                      → ()       // drops pool from registry
```

### Table browser (`commands/table_browser.rs`)

```
list_databases(connectionId)              → Vec<String>
list_tables(connectionId, database)       → Vec<TableInfo>
fetch_rows(FetchRowsRequest)              → RowsResult
get_row_count(connectionId, database, table) → u64
```

### Query editor (`commands/query_editor.rs`)

```
execute_query(QueryRequest)               → QueryResult
explain_query(QueryRequest)               → String
```

### Schema editor (`commands/schema_editor.rs`)

```
get_table_schema(connectionId, database, table) → TableSchema
add_column(AddColumnRequest)              → ()
modify_column(ModifyColumnRequest)        → ()
drop_column(DropColumnRequest)            → ()
create_table(connectionId, database, schema) → ()
drop_table(connectionId, database, table) → ()
rename_table(connectionId, database, oldName, newName) → ()
```

---

## 5. Key data types (defined in `models/mod.rs`)

When implementing commands or frontend code, always reference these — do not
redefine them.

```rust
ConnectionConfig { id, label, driver, host, port, username, password,
                   database?, use_tls, ca_cert_path?, timeout_secs }

DbDriver :: MySQL | PostgreSQL | SQLite

TableInfo { name, table_type, row_count?, size_bytes?, comment? }

FetchRowsRequest { connection_id, database, table, page, page_size,
                   sort_by?, filter? }
  SortSpec  { column, ascending }
  FilterSpec { column, operator, value }
  FilterOperator :: Equals | NotEquals | Contains | StartsWith | EndsWith
                  | GreaterThan | LessThan | IsNull | IsNotNull

RowsResult { columns: Vec<ColumnMeta>, rows: Vec<Vec<Value>>,
             total_rows, page, page_size }

ColumnMeta { name, data_type, is_nullable, is_primary_key, is_unique,
             is_auto_increment, default_value?, comment?, max_length? }

TableSchema { database, table, columns: Vec<ColumnMeta>,
              indexes: Vec<IndexMeta>, foreign_keys: Vec<ForeignKeyMeta> }

QueryRequest  { connection_id, database, sql }
QueryResult   { columns?, rows?, rows_affected?, execution_time_ms, query_plan? }

AddColumnRequest    { connection_id, database, table, column: ColumnMeta, after_column? }
ModifyColumnRequest { connection_id, database, table, old_column_name, new_column }
DropColumnRequest   { connection_id, database, table, column_name }
```

---

## 6. Global frontend state (Leptos context)

These signals are provided at the App root (call `provide_app_store()`) and
consumed anywhere with `use_context::<T>().unwrap()`:

```rust
ActiveConnection(RwSignal<Option<Uuid>>)    // which connection is open
ActiveDatabase(RwSignal<Option<String>>)    // selected database name
ActiveTable(RwSignal<Option<String>>)       // selected table name
ActiveWorkspaceView(RwSignal<WorkspaceView>) // TableBrowser | QueryEditor | SchemaEditor
```

**Rule:** when a user clicks a table in `ObjectTree`, set _both_
`ActiveDatabase` and `ActiveTable`. When they switch connections via the
sidebar, reset `ActiveDatabase` and `ActiveTable` to `None`.

---

## 7. How to call Tauri commands from Leptos

Add these dependencies to the frontend (not yet in Cargo.toml — add when
needed):

```toml
wasm-bindgen = "0.2"
wasm-bindgen-futures = "0.4"
serde-wasm-bindgen = "0.6"
console_error_panic_hook = "0.1"
```

Standard invocation pattern:

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke)]
    async fn tauri_invoke(cmd: &str, args: JsValue) -> JsValue;
}

// Use inside create_resource or spawn_local:
let connections = create_resource(|| (), |_| async move {
    let args = serde_wasm_bindgen::to_value(&serde_json::json!({})).unwrap();
    let val = tauri_invoke("list_connections", args).await;
    serde_wasm_bindgen::from_value::<Vec<ConnectionConfig>>(val)
        .expect("list_connections deserialization failed")
});
```

**Error handling pattern:**

```rust
// Commands return Result<T, String>. Tauri wraps errors in { "error": "..." }
// Use this helper to unwrap both outcomes:
async fn invoke_result<T: DeserializeOwned>(cmd: &str, args: JsValue) -> Result<T, String> {
    let val = tauri_invoke(cmd, args).await;
    // Try success first
    if let Ok(data) = serde_wasm_bindgen::from_value::<T>(val.clone()) {
        return Ok(data);
    }
    // Try error envelope
    #[derive(Deserialize)] struct ErrEnvelope { error: String }
    if let Ok(e) = serde_wasm_bindgen::from_value::<ErrEnvelope>(val) {
        return Err(e.error);
    }
    Err("Unknown IPC error".to_string())
}
```

---

## 8. Backend implementation patterns

### Adding a new Tauri command (checklist)

1. Define any new input/output types in `models/mod.rs`
2. Implement the method on the relevant driver (`db/mysql.rs` etc.) behind
   `DbConnection` trait
3. Write the thin command function in `commands/<feature>.rs` — it must only:
   get the pool from registry, call the trait method, map the error
4. Register the command in `lib.rs` inside `tauri::generate_handler![...]`
5. Test with `cargo build` before running the app

### sqlx dynamic row extraction (required pattern for `fetch_rows`)

Column names are only known at runtime, so `query_as!` macro cannot be used:

```rust
use sqlx::{Column, Row, TypeInfo};

let rows = sqlx::query(&sql)
    .fetch_all(&self.pool)
    .await?;

let result: Vec<Vec<serde_json::Value>> = rows.iter().map(|row| {
    (0..row.columns().len()).map(|i| {
        let col = row.columns()[i];
        let type_name = col.type_info().name();
        match type_name {
            "BIGINT" | "INT" | "SMALLINT" | "TINYINT" =>
                row.try_get::<i64, _>(i).map(Value::from).unwrap_or(Value::Null),
            "FLOAT" | "DOUBLE" | "DECIMAL" =>
                row.try_get::<f64, _>(i).map(Value::from).unwrap_or(Value::Null),
            "BOOLEAN" | "TINYINT(1)" =>
                row.try_get::<bool, _>(i).map(Value::from).unwrap_or(Value::Null),
            _ =>
                row.try_get::<Option<String>, _>(i)
                   .map(|v| v.map(Value::String).unwrap_or(Value::Null))
                   .unwrap_or(Value::Null),
        }
    }).collect()
}).collect();
```

### DSN construction per driver

```
MySQL:      mysql://user:pass@host:port/database[?ssl-mode=REQUIRED]
PostgreSQL: postgres://user:pass@host:port/database
SQLite:     sqlite:///absolute/path/to/file.db   (host field holds the path)
```

URL-encode the password with `urlencoding::encode(&config.password)`.

### `tauri-plugin-store` usage in command handlers

```rust
use tauri_plugin_store::StoreExt;

#[tauri::command]
async fn save_connection(
    config: ConnectionConfig,
    app: tauri::AppHandle,
) -> Result<ConnectionConfig, String> {
    let store = app.store("dbforge_store.json").map_err(|e| e.to_string())?;
    let mut list: Vec<ConnectionConfig> = store
        .get("connections")
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    // upsert by id
    if let Some(pos) = list.iter().position(|c| c.id == config.id) {
        list[pos] = config.clone();
    } else {
        list.push(config.clone());
    }
    store.set("connections", serde_json::to_value(&list).unwrap());
    store.save().map_err(|e| e.to_string())?;
    Ok(config)
}
```

---

## 9. MySQL driver implementation guide (`db/mysql.rs`)

This is the primary driver to implement first. Follow this exact approach for
each method:

### `list_databases()`

```sql
SHOW DATABASES
```

Filter out system databases: `information_schema`, `performance_schema`,
`mysql`, `sys`.

### `list_tables(database)`

```sql
SELECT TABLE_NAME, TABLE_TYPE, TABLE_ROWS, DATA_LENGTH, TABLE_COMMENT
FROM information_schema.TABLES
WHERE TABLE_SCHEMA = ?
ORDER BY TABLE_NAME
```

Map `TABLE_TYPE` → `"BASE TABLE"` becomes `TableType::Table`, `"VIEW"` becomes
`TableType::View`.

### `fetch_rows(req)`

1. Call `query_builder::build_select_mysql(req)` to get
   `SelectQuery { sql, params }`
2. Bind params via `.bind()` chain
3. Run `fetch_all`
4. For total count: run `get_row_count` separately (or cache it)
5. Build `RowsResult` using the dynamic row extraction pattern from §8

### `get_row_count(database, table)`

```sql
SELECT COUNT(*) FROM `{database}`.`{table}`
```

Use `escape_identifier()` on both. Never interpolate raw strings.

### `execute_query(req)`

Detect query type by trimming and uppercasing the first word:

- Starts with `SELECT` or `SHOW` or `EXPLAIN` or `DESCRIBE` → fetch rows
- Anything else → execute (DML/DDL), capture `rows_affected` Measure wall-clock
  time with `std::time::Instant`.

### `explain_query(req)`

Prepend `EXPLAIN FORMAT=TREE ` to the SQL (MySQL 8.0.16+). Fall back to plain
`EXPLAIN` if the server version is older.

### `get_table_schema(database, table)`

Three queries in parallel (use `tokio::join!`):

**Columns:**

```sql
SELECT COLUMN_NAME, DATA_TYPE, CHARACTER_MAXIMUM_LENGTH,
       IS_NULLABLE, COLUMN_DEFAULT, COLUMN_KEY, EXTRA, COLUMN_COMMENT
FROM information_schema.COLUMNS
WHERE TABLE_SCHEMA = ? AND TABLE_NAME = ?
ORDER BY ORDINAL_POSITION
```

**Indexes:**

```sql
SELECT INDEX_NAME, COLUMN_NAME, NON_UNIQUE, SEQ_IN_INDEX
FROM information_schema.STATISTICS
WHERE TABLE_SCHEMA = ? AND TABLE_NAME = ?
ORDER BY INDEX_NAME, SEQ_IN_INDEX
```

**Foreign keys:**

```sql
SELECT k.CONSTRAINT_NAME, k.COLUMN_NAME,
       k.REFERENCED_TABLE_NAME, k.REFERENCED_COLUMN_NAME,
       r.UPDATE_RULE, r.DELETE_RULE
FROM information_schema.KEY_COLUMN_USAGE k
JOIN information_schema.REFERENTIAL_CONSTRAINTS r
  ON k.CONSTRAINT_NAME = r.CONSTRAINT_NAME
WHERE k.TABLE_SCHEMA = ? AND k.TABLE_NAME = ?
  AND k.REFERENCED_TABLE_NAME IS NOT NULL
```

Map `COLUMN_KEY = 'PRI'` → `is_primary_key = true`, `EXTRA = 'auto_increment'` →
`is_auto_increment = true`.

### `add_column(req)`

```sql
ALTER TABLE `{database}`.`{table}`
ADD COLUMN `{name}` {type} [NOT NULL] [DEFAULT {val}] [AUTO_INCREMENT]
[AFTER `{after_column}`]
```

Build the DDL string from `ColumnMeta` using a dedicated
`column_to_ddl(col: &ColumnMeta) -> String` helper function.

### `modify_column(req)`

```sql
ALTER TABLE `{database}`.`{table}`
CHANGE COLUMN `{old_name}` `{new_name}` {type} [NOT NULL] [DEFAULT {val}]
```

### `drop_column(req)`

```sql
ALTER TABLE `{database}`.`{table}` DROP COLUMN `{column_name}`
```

### `create_table(database, schema)`

Build full `CREATE TABLE` DDL from `schema.columns` and `schema.indexes`.
Include `PRIMARY KEY` inline if there's a single PK column, or as a table
constraint for composite PKs.

### `drop_table` / `rename_table`

```sql
DROP TABLE `{database}`.`{table}`
RENAME TABLE `{database}`.`{old}` TO `{database}`.`{new}`
```

---

## 10. Frontend component implementation guide

### ObjectTree (`components/shared/object_tree.rs`)

State:

```rust
let databases: Resource<Vec<String>>        // loaded once on mount
let expanded: RwSignal<HashSet<String>>     // which dbs are open
let tables_cache: RwSignal<HashMap<String, Vec<TableInfo>>>  // per-db lazy load
let search: RwSignal<String>                // filter input
```

Behaviour: clicking a chevron calls `list_tables` and stores result in
`tables_cache`. Clicking a table name sets `ActiveDatabase` and `ActiveTable`
context signals. Filter hides non-matching table names but keeps parent db
headers visible.

### DataGrid (`components/table_browser/data_grid.rs`)

Virtual scroll implementation:

```rust
let container_ref = create_node_ref::<Div>();
let scroll_top: RwSignal<f64> = create_rw_signal(0.0);
let row_height = 28.0_f64; // matches --row-height CSS var
let visible_count = move || (container_height() / row_height).ceil() as usize;
let overscan = 15_usize;
let first_row = move || ((scroll_top.get() / row_height).floor() as usize)
    .saturating_sub(overscan);
let last_row = move || (first_row() + visible_count() + overscan * 2)
    .min(rows.get().len());

// In view!:
// spacer top:  height = first_row * row_height  px
// render rows: rows[first_row..last_row]
// spacer bottom: height = (total - last_row) * row_height  px
```

Column sort: clicking a `<th>` reads the current `SortSpec`. If the column is
already sorted ASC, flip to DESC. If different column, sort ASC. Emit to parent
via `on_sort` callback.

### FilterBar (`components/table_browser/filter_bar.rs`)

Debounce the value input by 300ms using `leptos_use::use_debounce_fn` before
emitting `on_change`. Show/hide the Length/Precision field based on the selected
`FilterOperator` (hide for `IsNull`/`IsNotNull`).

### QueryEditor (`components/query_editor/mod.rs`)

Keyboard shortcut binding (do this in a `window_event_listener` on mount):

- `Ctrl+Enter` → trigger run
- `Ctrl+Shift+F` → trigger format (future)
- `Escape` → close any open panels

Multiple result tabs: keep `Vec<QueryResult>` signal, max length 10, oldest
dropped when full.

### ConnectionForm (`pages/connections_page.rs`)

When the user changes the `DbDriver` dropdown:

1. Auto-set the `port` field to the driver's default port
2. Show/hide the "Database file path" field (only for SQLite)
3. Show/hide the TLS checkbox (not relevant for SQLite)

Test connection feedback: show a spinner while running, then either a green
banner ("Connected in 42ms") or a red `ErrorBanner` with the full error. Use a
10-second timeout.

---

## 11. CSS conventions

All styles go in `src/styles/main.css`. No CSS-in-JS, no Tailwind, no inline
styles except for dynamic values (e.g., virtual scroll spacer heights via
`style:height` attribute).

Class naming: flat BEM-light. E.g., `.table-browser`, `.table-browser__header`,
`.table-browser--loading`.

Available CSS variables (full list in `main.css`):

```css
/* Backgrounds */   --bg-base, --bg-surface, --bg-elevated, --bg-hover
/* Borders */       --border
/* Text */          --text-primary, --text-secondary, --text-muted
/* Accent */        --accent, --accent-hover
/* Status */        --success, --warning, --danger
/* Special */       --null-color, --pk-color
/* Fonts */         --font-ui, --font-mono
/* Sizes */         --sidebar-width, --toolbar-height, --tab-height, --row-height
/* Misc */          --radius, --radius-sm, --shadow
```

---

## 12. Error handling conventions

### Backend

- Use `anyhow::Result` internally throughout the `db/` layer
- Commands convert to `String` at the boundary: `.map_err(|e| e.to_string())`
- Never `.unwrap()` or `.expect()` in production paths — use `?` operator
- Log errors with `tracing::error!("context: {:?}", e)` before returning

### Frontend

- Every `invoke_result` call must be wrapped in an error signal
- Always display errors via `<ErrorBanner>` component, never `console.log` only
- For destructive operations (drop column, drop table), always show a `<Modal>`
  confirmation before calling the command
- Network/timeout errors from sqlx should be surfaced with the raw message —
  they're meaningful to database users

---

## 13. Development workflow

### Dev mode

```bash
# Terminal 1: start Trunk watcher (frontend hot reload)
trunk serve --port 1420

# Terminal 2: start Tauri (backend + WebView)
cargo tauri dev
```

Both must be running. Tauri spawns the WebView pointed at
`http://localhost:1420`.

### Build

```bash
cargo tauri build          # produces installer in src-tauri/target/release/bundle/
```

### Adding a Cargo dependency

- Frontend (WASM) deps go in `src-tauri/Cargo.toml` with a
  `target.'cfg(target_arch = "wasm32")'` section if they are WASM-only
- Backend deps go in `src-tauri/Cargo.toml` unconditionally
- After adding, run `cargo check` before `cargo tauri dev` to catch version
  conflicts early

### Checking for compile errors without launching the app

```bash
# Backend only (fast)
cargo check -p dbforge

# Frontend WASM only
cd src && trunk build 2>&1 | head -50
```

---

## 14. Implementation order (for fresh sessions)

When starting a new coding session, implement in this exact order. Do not skip
phases.

**Phase 1 — Backend plumbing (no UI)**

1. `db/mysql.rs`: `connect()` + `ping()` + `list_databases()` + `list_tables()`
2. `commands/connections.rs`: full `list_connections`, `save_connection`,
   `delete_connection` via tauri-plugin-store
3. `commands/connections.rs`: `test_connection` end-to-end
4. `cargo check` must pass with zero errors before continuing

**Phase 2 — Connection page UI** 5. `pages/connections_page.rs`: full layout
with `ConnectionList` + `ConnectionForm` 6. Navigate to `/workspace/:id` on
successful `connect()` 7. Test: can create, save, delete, and connect to a local
MySQL instance

**Phase 3 — Table browser** 8. `db/mysql.rs`: `fetch_rows()` using
`query_builder::build_select_mysql()` 9. `db/mysql.rs`: `get_row_count()` 10.
`components/shared/object_tree.rs`: database tree with lazy table loading 11.
`components/table_browser/data_grid.rs`: virtualised grid 12.
`components/table_browser/filter_bar.rs` + `pagination_bar.rs`

**Phase 4 — Query editor** 13. `db/mysql.rs`: `execute_query()` with SELECT vs
DML detection + timing 14. `db/mysql.rs`: `explain_query()` 15.
`components/query_editor/sql_editor.rs`: textarea (CodeMirror integration
deferred) 16. `components/query_editor/results_panel.rs`: Results + Messages
tabs 17. `components/query_editor/toolbar.rs`: Run + Explain + Clear buttons

**Phase 5 — Schema editor** 18. `db/mysql.rs`: `get_table_schema()` (all three
info_schema queries) 19. `db/mysql.rs`: `add_column()`, `modify_column()`,
`drop_column()` 20. `components/schema_editor/column_list.rs` +
`add_column_form.rs` + `index_panel.rs`

**Phase 6 — PostgreSQL & SQLite** 21. Mirror Phase 1–5 methods for
`db/postgres.rs` and `db/sqlite.rs` 22. Handle SQLite limitations: no
`modify_column` (requires table recreation), limited `drop_column` (SQLite ≥
3.35.0 only)

---

## 15. Known gotchas

| Issue                                        | Solution                                                                                                       |
| -------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| `async_trait` missing on `impl DbConnection` | Always add `#[async_trait]` above every `impl DbConnection for X`                                              |
| Leptos `Scope` parameter removed in 0.7      | Do not pass `cx: Scope` to components — it's implicit in 0.7                                                   |
| `create_rw_signal` vs `use_signal`           | Prefer `create_rw_signal` for signals that outlive a single component                                          |
| sqlx MySQL TINYINT(1) maps to `bool`         | Cast explicitly: `CAST(col AS SIGNED)` in query if you want 0/1 integers                                       |
| Tauri IPC args must be a JS object           | Always wrap args: `invoke("cmd", { argName: value })` not bare values                                          |
| `tauri-plugin-store` `.save()` is async      | Must `await` it — forgetting means changes are lost on app close                                               |
| `todo!()` panics in release builds           | Replace all `todo!()` before shipping; they compile but panic at runtime                                       |
| WASM doesn't support threads                 | Never use `std::thread` in frontend code; use `spawn_local` for async                                          |
| Leptos `view!` requires move closures        | All signals read inside `view!` must be accessed via move closures: `move \|\| signal.get()`                   |
| Trunk & Tauri both run on port 1420          | Trunk binds 1420; Tauri connects to it. Do not change Trunk's port without updating `tauri.conf.json` `devUrl` |

---

## 16. File quick-reference

| Task                      | File(s) to edit                                     |
| ------------------------- | --------------------------------------------------- |
| Add a new IPC type        | `src-tauri/src/models/mod.rs`                       |
| Add a new Tauri command   | `commands/<feature>.rs` + register in `lib.rs`      |
| Add DB functionality      | `db/mysql.rs` (implement on trait)                  |
| Add a new route           | `src/main.rs` (router) + `src/pages/`               |
| Add a new component       | `src/components/<feature>/` + re-export in `mod.rs` |
| Change global state shape | `src/store/mod.rs`                                  |
| Change colours/spacing    | `src/styles/main.css` (CSS vars at top)             |
| Change window size/title  | `src-tauri/tauri.conf.json`                         |
| Add a Rust dependency     | `src-tauri/Cargo.toml`                              |
