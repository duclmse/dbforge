// src/components/query_editor/results_panel.rs
//
// Tabbed panel beneath the SQL editor.
//
// Tabs: [Results] [Messages] [Query Plan]
//
// Results tab:
//   Shows a DataGrid (reuse table_browser::DataGrid) with the query result.
//   If the query was DML, shows "X rows affected in Nms" instead.
//
// Messages tab:
//   Plain text log of SQL commands run in this session.
//   Format: [HH:MM:SS] OK  SELECT ... (42 rows, 12ms)
//            [HH:MM:SS] ERR UPDATE ... → Error 1064: ...
//
// Query Plan tab:
//   Pre-formatted monospace display of EXPLAIN output.
//   If EXPLAIN FORMAT=TREE is supported, render as collapsible tree nodes.

use leptos::*;
use leptos::prelude::*;
use super::ResultTab;

#[component]
pub fn ResultsPanel(active_tab: RwSignal<ResultTab>) -> impl IntoView {
    view! {
        <div class="results-panel">
            <div class="results-tabs">
                // TODO: tab buttons for Results / Messages / QueryPlan
            </div>
            <div class="results-content">
                // TODO: conditionally render tab content
            </div>
        </div>
    }
}
