// src/pages/connections_page.rs
//
// Rendered at route "/" – shows saved connections and a form to add new ones.
//
// ── Layout ───────────────────────────────────────────────────────────────────
//
//  ┌──────────────────────────────────────────────────────────────┐
//  │  DBForge                                       [+ New]       │  ← title bar
//  ├──────────────┬───────────────────────────────────────────────┤
//  │ Saved        │  Connection form (right panel)                │
//  │ connections  │                                               │
//  │ list         │  Driver:  [MySQL ▾]                           │
//  │              │  Label:   [________________]                  │
//  │ ● Production │  Host:    [________________]  Port: [3306]    │
//  │ ● Staging    │  User:    [________________]                  │
//  │ ● Local dev  │  Password:[________________]                  │
//  │              │  Database:[________________] (optional)       │
//  │              │  TLS:     [✓]                                 │
//  │              │                                               │
//  │              │  [Test Connection]   [Save]   [Connect →]     │
//  └──────────────┴───────────────────────────────────────────────┘
//
// ── State ────────────────────────────────────────────────────────────────────
//
//   saved_connections: Resource<Vec<ConnectionConfig>>
//     → loaded via invoke("list_connections")
//
//   selected_id: RwSignal<Option<Uuid>>
//     → which connection is highlighted in the left list
//
//   form_state: RwSignal<ConnectionFormState>
//     → mirrors the right-panel form fields
//
//   test_result: RwSignal<Option<Result<String, String>>>
//     → "Connection successful" or error message shown below the form
//
// ── User flows ───────────────────────────────────────────────────────────────
//
//   1. Click "+ New"            → clear form, selected_id = None
//   2. Click a saved connection → populate form with its config
//   3. Edit fields              → form_state updates reactively
//   4. [Test Connection]        → invoke test_connection(form_state)
//   5. [Save]                   → invoke save_connection(form_state)
//                                 → refresh saved_connections resource
//   6. [Connect →]              → invoke connect(id)
//                                 → navigate to /workspace/:id
//   7. Right-click / kebab menu → Delete option → invoke delete_connection(id)
//
// ── Components to build ──────────────────────────────────────────────────────
//   <ConnectionList />       – left sidebar list
//   <ConnectionForm />       – right panel form
//   <TestResultBanner />     – inline success/error feedback

use leptos::prelude::*;

#[component]
pub fn ConnectionsPage() -> impl IntoView {
    view! {
        <div class="connections-page">
            // TODO: implement layout described above
            <h1>"DBForge"</h1>
            <p>"Connection management page – implement me!"</p>
        </div>
    }
}
