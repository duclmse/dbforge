// src/main.rs – Leptos CSR entry point compiled to WASM by Trunk.

mod components;
mod pages;
mod store;
mod tauri_client;

use leptos::*;
use leptos_router::{components::{Route, Router, Routes}};
use leptos_router::path;

use pages::{ConnectionsPage, MainWorkspacePage};
use store::provide_app_store;

fn main() {
    // Panic messages appear in the browser console during development
    console_error_panic_hook::set_once();

    leptos::mount::mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    provide_app_store();

    view! {
        <Router>
            <Routes fallback=|| "Not found.">
                // Landing page: pick / create a connection
                <Route path=path!("/") view=ConnectionsPage />
                // Main workspace: sidebar + content panel
                <Route path=path!("/workspace/:connection_id") view=MainWorkspacePage />
            </Routes>
        </Router>
    }
}
