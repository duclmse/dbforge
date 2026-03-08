// src/components/schema_editor/column_list.rs
//
// Renders a table of columns with inline edit capability.
//
// Each row shows:
//   [drag handle] | Name | Type | Nullable | Default | PK | UQ | AI | Comment | [Edit] [Drop]
//
// Clicking [Edit] opens an inline form row (or a slide-over panel)
// pre-populated with the column's current values.
// Submitting the edit calls invoke("modify_column").
//
// [Drop] shows a confirmation modal before calling invoke("drop_column").

use leptos::*;
use leptos::prelude::*;

#[component]
pub fn ColumnList() -> impl IntoView {
    view! {
        <div class="column-list">
            // TODO: implement column rows
        </div>
    }
}
