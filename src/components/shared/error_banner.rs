// src/components/shared/error_banner.rs
use leptos::*;
use leptos::prelude::*;

#[component]
pub fn ErrorBanner(message: ReadSignal<Option<String>>) -> impl IntoView {
    view! {
        {move || message.get().map(|msg| view! {
            <div class="error-banner" role="alert">
                <span class="error-icon">"⚠"</span>
                <span class="error-text">{msg}</span>
            </div>
        })}
    }
}
