// src/components/schema_editor/mod.rs
//
// ── Feature overview ─────────────────────────────────────────────────────────
//
//  Visual schema inspector and editor for the selected table.
//
//  Sub-components:
//    <ColumnList />        – editable list of columns
//    <ColumnRow />         – one row per column with inline editing
//    <AddColumnForm />     – form slide-in panel for adding a new column
//    <IndexPanel />        – shows existing indexes, allows add/drop
//    <ForeignKeyPanel />   – shows FK relationships
//    <DangerZone />        – Drop Table / Rename Table (behind confirmation dialog)
//
//  State:
//    schema:      Resource<TableSchema>  – loaded via get_table_schema
//    edit_mode:   RwSignal<bool>         – locks/unlocks inline editing
//    pending_ops: RwSignal<Vec<SchemaMutation>> – staged DDL changes (future: transactional preview)
//
//  Mutation flow (immediate mode – no staging):
//    User edits a column → form validates → invoke("modify_column")
//                       → refresh schema resource on success
//    User adds column   → AddColumnForm submit → invoke("add_column")
//                       → refresh schema resource
//    User drops column  → confirmation dialog → invoke("drop_column")
//                       → refresh schema resource
//
//  Column data types shown as a searchable dropdown:
//    MySQL:      INT, BIGINT, TINYINT, BOOLEAN, FLOAT, DOUBLE, DECIMAL,
//                VARCHAR(n), TEXT, MEDIUMTEXT, LONGTEXT, DATE, DATETIME,
//                TIMESTAMP, JSON, BLOB, ENUM(...)
//    PostgreSQL: INTEGER, BIGINT, SMALLINT, BOOLEAN, REAL, DOUBLE PRECISION,
//                NUMERIC, VARCHAR(n), TEXT, DATE, TIMESTAMP, JSONB, UUID, BYTEA
//    SQLite:     INTEGER, REAL, TEXT, BLOB, NUMERIC

use leptos::*;
use leptos::prelude::*;

mod column_list;
mod add_column_form;
mod index_panel;

pub use column_list::ColumnList;
pub use add_column_form::AddColumnForm;
pub use index_panel::IndexPanel;

#[component]
pub fn SchemaEditor() -> impl IntoView {
    view! {
        <div class="schema-editor">
            // TODO: load schema via get_table_schema
            // TODO: <ColumnList schema=... />
            // TODO: <IndexPanel indexes=... />
            // TODO: <DangerZone />
            <p>"Schema editor - implement me!"</p>
        </div>
    }
}
