// src/components/schema_editor/index_panel.rs
//
// Shows existing indexes (PRIMARY, UNIQUE, regular) and allows adding new ones.
//
// Columns:
//   Index name | Type (PRIMARY/UNIQUE/INDEX) | Columns | [Drop]
//
// [+ Add Index] button → inline form:
//   Name* | Type* | Columns* (multi-select from existing columns)
//
// Drop → confirmation → execute ALTER TABLE DROP INDEX via execute_query

use leptos::*;
use leptos::prelude::*;

#[component]
pub fn IndexPanel() -> impl IntoView {
    view! {
        <div class="index-panel">
            // TODO: implement index list and add form
        </div>
    }
}
