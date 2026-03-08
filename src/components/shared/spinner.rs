// src/components/shared/spinner.rs
use leptos::*;
use leptos::prelude::*;

#[component]
pub fn Spinner() -> impl IntoView {
    view! { <div class="spinner" aria-label="Loading…" /> }
}

// src/components/shared/error_banner.rs  (inline second component)
// Shown when a Tauri command returns Err(String).
