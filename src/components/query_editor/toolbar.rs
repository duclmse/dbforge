// src/components/query_editor/toolbar.rs
//
// Button bar above the SQL editor.
//
// Buttons: [▶ Run (Ctrl+Enter)] [⚡ Explain] [✦ Format] [✕ Clear]
//          + [Limit: 1000 ▾] rows selector to guard against runaway SELECTs

use leptos::{prelude::{ClassAttribute, RwSignal}, *};

#[component]
pub fn QueryToolbar(
    sql: RwSignal<String>,
    is_running: RwSignal<bool>,
) -> impl IntoView {
    view! {
        <div class="query-toolbar">
            // TODO: Run button → invoke execute_query
            // TODO: Explain button → invoke explain_query
            // TODO: Format button → call SQL formatter
            // TODO: Clear button → sql.set(String::new())
            // TODO: Limit dropdown
        </div>
    }
}
