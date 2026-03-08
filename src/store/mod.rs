// src/store/mod.rs
//
// Global reactive state shared across the Leptos component tree via context.
// Provide this at the App root; consume anywhere with use_context::<T>().

use leptos::prelude::*;
use uuid::Uuid;

/// The active connection ID selected in the sidebar.
#[derive(Clone, Copy)]
pub struct ActiveConnection(pub RwSignal<Option<Uuid>>);

/// Currently selected database name within the active connection.
#[derive(Clone, Copy)]
pub struct ActiveDatabase(pub RwSignal<Option<String>>);

/// Currently selected table name within the active database.
#[derive(Clone, Copy)]
pub struct ActiveTable(pub RwSignal<Option<String>>);

/// Which main panel is visible in the workspace.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorkspaceView {
    TableBrowser,
    QueryEditor,
    SchemaEditor,
}

#[derive(Clone, Copy)]
pub struct ActiveWorkspaceView(pub RwSignal<WorkspaceView>);

/// Call this once inside the root <App> component.
pub fn provide_app_store() {
    provide_context(ActiveConnection(RwSignal::new(None)));
    provide_context(ActiveDatabase(RwSignal::new(None)));
    provide_context(ActiveTable(RwSignal::new(None)));
    provide_context(ActiveWorkspaceView(RwSignal::new(WorkspaceView::TableBrowser)));
}
