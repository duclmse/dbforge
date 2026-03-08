// src/components/query_editor/mod.rs
//
// ── Feature overview ─────────────────────────────────────────────────────────
//
//  Full-featured SQL editor panel with results display.
//
//  Sub-components:
//    <SqlEditor />     – code editor (integrate CodeMirror 6 via JS interop or
//                        use the `leptos-codemirror` crate when available)
//    <ResultsPanel />  – tabbed: Results | Messages | Query Plan
//    <ToolBar />       – Run (Ctrl+Enter), Explain, Format SQL, Clear buttons
//
//  State:
//    sql:           RwSignal<String>         – editor content
//    result:        RwSignal<Option<QueryResult>>
//    is_running:    RwSignal<bool>           – shows spinner in toolbar
//    active_tab:    RwSignal<ResultTab>      – Results / Messages / QueryPlan
//    query_history: RwSignal<Vec<String>>    – last 50 queries (session only)
//
//  Keyboard shortcuts:
//    Ctrl+Enter  → execute current query (or selection)
//    Ctrl+Shift+F → format SQL (call a Rust SQL formatter or JS lib)
//    Ctrl+↑/↓    → navigate query history
//
//  Multiple result tabs:
//    Each "Run" appends a new result tab so users can compare results.
//    Max 10 result tabs; oldest is closed when limit is reached.
//
//  Error handling:
//    DB errors show as a red banner with the full error message + line/col
//    hint if the driver provides it (MySQL error 1064 etc.).

use leptos::*;
use leptos::prelude::*;

mod sql_editor;
mod results_panel;
mod toolbar;

pub use sql_editor::SqlEditor;
pub use results_panel::ResultsPanel;
pub use toolbar::QueryToolbar;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResultTab {
    Results,
    Messages,
    QueryPlan,
}

#[component]
pub fn QueryEditor() -> impl IntoView {
    let sql = RwSignal::new(String::new());
    let is_running = RwSignal::new(false);

    view! {
        <div class="query-editor">
            // TODO: <QueryToolbar sql=sql is_running=is_running />
            // TODO: <SqlEditor value=sql />
            // TODO: <ResultsPanel />
            <p>"Query editor – implement me!"</p>
        </div>
    }
}
