// src/pages/main_workspace_page.rs
//
// Rendered at route "/workspace/:connection_id".
// Three-pane layout: left sidebar (object tree) + top tab bar + main content.
//
// ── Layout ───────────────────────────────────────────────────────────────────
//
//  ┌─────────────────────────────────────────────────────────────────────────┐
//  │  [←] Production MySQL  ·  employees  ▾                      [+Query]    │  ← top bar
//  ├───────────────┬─────────────────────────────────────────────────────────┤
//  │ 🔎 Search...  │  [Table Browser]  [Query Editor]  [Schema Editor]      │  ← tabs
//  │               ├─────────────────────────────────────────────────────────┤
//  │ ▼ employees   │                                                         │
//  │   employees   │          <TableBrowser />  or                           │
//  │   dept_emp    │          <QueryEditor />   or                           │
//  │   salaries    │          <SchemaEditor />                               │
//  │   titles      │                                                         │
//  │ ▶ departments │                                                        │
//  │               │                                                         │
//  └───────────────┴─────────────────────────────────────────────────────────┘
//
// ── State ────────────────────────────────────────────────────────────────────
//
//   Reads connection_id from URL params via use_params_map().
//   Provides ActiveConnection, ActiveDatabase, ActiveTable, ActiveWorkspaceView
//   contexts (see store/mod.rs) so child components can subscribe reactively.
//
// ── Components used ──────────────────────────────────────────────────────────
//   <ObjectTree />        – left sidebar: databases → tables hierarchy
//   <WorkspaceTabs />     – tab switcher component
//   <TableBrowser />      – table browser panel
//   <QueryEditor />       – SQL editor panel
//   <SchemaEditor />      – schema editor panel

use leptos::*;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use leptos_router::*;

use crate::store::*;
use crate::components::{
    table_browser::TableBrowser,
    query_editor::QueryEditor,
    schema_editor::SchemaEditor,
    shared::ObjectTree,
};

#[component]
pub fn MainWorkspacePage() -> impl IntoView {
    let params = use_params_map();
    let connection_id = move || params.with(|p| p.get("connection_id").into_iter());

    let active_view = use_context::<ActiveWorkspaceView>()
        .expect("ActiveWorkspaceView must be provided");

    view! {
        <div class="workspace-page">
            // TODO: top bar with back button, connection label, database selector

            <div class="workspace-body">
                // TODO: <ObjectTree /> left sidebar

                <div class="workspace-main">
                    // TODO: <WorkspaceTabs /> switching active_view

                    {move || match active_view.0.get() {
                        WorkspaceView::SchemaEditor => view! { <SchemaEditor /> }.into_any(),
                        WorkspaceView::TableBrowser => view! { <TableBrowser /> }.into_any(),
                        WorkspaceView::QueryEditor  => view! { <QueryEditor /> }.into_any(),
                    }}
                </div>
            </div>
        </div>
    }
}
