// src/components/schema_editor/add_column_form.rs
//
// Slide-in panel for adding a new column to the current table.
//
// Fields:
//   Name*         [text input]
//   Type*         [searchable dropdown – see types in mod.rs comment]
//   Length/Precision [number input, shown only for VARCHAR/DECIMAL/etc.]
//   Nullable      [checkbox, default true]
//   Default value [text input, optional]
//   Auto increment[checkbox, only for integer types]
//   Primary key   [checkbox]
//   Unique        [checkbox]
//   Comment       [textarea, optional]
//   After column  [dropdown of existing columns, optional]
//
// Validation rules:
//   - Name must be non-empty and not conflict with existing columns
//   - Length required for VARCHAR
//   - Auto increment only on integer types
//   - Primary key + auto increment cannot be combined with nullable
//
// On submit: invoke("add_column", AddColumnRequest)

use leptos::*;
use leptos::prelude::*;

#[component]
pub fn AddColumnForm(on_close: Callback<()>) -> impl IntoView {
    view! {
        <div class="add-column-form">
            // TODO: implement form fields and validation
        </div>
    }
}
