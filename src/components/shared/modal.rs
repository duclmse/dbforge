// src/components/shared/modal.rs
use leptos::*;
use leptos::prelude::*;

/// Generic modal dialog wrapper.
/// Usage: <Modal title="Drop column?" on_confirm=... on_cancel=...>
///          <p>"This will permanently delete column `email`."</p>
///        </Modal>
#[component]
pub fn Modal(
    title: &'static str,
    children: Children,
    on_confirm: Callback<()>,
    on_cancel: Callback<()>,
    confirm_label: Option<&'static str>,
    danger: Option<bool>,
) -> impl IntoView {
    let confirm_label = confirm_label.unwrap_or("Confirm");
    let danger = danger.unwrap_or(false);
    view! {
        <div class="modal-backdrop">
            <div class="modal">
                <h2 class="modal-title">{title}</h2>
                <div class="modal-body">{children()}</div>
                <div class="modal-footer">
                    <button class="btn-secondary" on:click=move |_| on_cancel.run(())>
                        "Cancel"
                    </button>
                    <button
                        class=if danger { "btn-danger" } else { "btn-primary" }
                        on:click=move |_| on_confirm.run(())
                    >
                        {confirm_label}
                    </button>
                </div>
            </div>
        </div>
    }
}
