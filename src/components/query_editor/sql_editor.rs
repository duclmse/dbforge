// src/components/query_editor/sql_editor.rs
//
// Code editor for SQL input.
//
// ── Integration options (choose one) ────────────────────────────────────────
//
//  Option A – CodeMirror 6 via wasm-bindgen JS interop (recommended):
//    1. Add CodeMirror 6 to package.json (npm install @codemirror/*)
//    2. Write a thin JS wrapper that exposes createEditor(element, initialValue)
//       and getValue() / setValue() functions.
//    3. Use wasm_bindgen + leptos::NodeRef to attach CodeMirror to a <div>.
//    4. On editor change fire on_change callback into Leptos signal.
//
//  Option B – Plain <textarea> (simpler but no syntax highlighting):
//    Use a <textarea> with a monospace font, tab key interception,
//    and line numbers via a background overlay div.
//
// ── Props ────────────────────────────────────────────────────────────────────
//   value:     RwSignal<String>
//   on_change: Callback<String>
//   read_only: bool  (for displaying EXPLAIN output)

use leptos::*;
use leptos::prelude::*;

#[component]
pub fn SqlEditor(value: RwSignal<String>) -> impl IntoView {
    view! {
        <div class="sql-editor">
            // TODO: mount CodeMirror or fallback textarea
            <textarea
                class="sql-textarea"
                on:input=move |ev| value.set(event_target_value(&ev))
                prop:value=move || value.get()
                placeholder="SELECT * FROM employees LIMIT 100;"
            />
        </div>
    }
}
