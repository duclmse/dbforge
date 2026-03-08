// src/components/shared/object_tree.rs
//
// Left sidebar showing the object hierarchy for an active connection:
//   ▼ employees (database)
//     ├─ 📄 dept_emp
//     ├─ 📄 dept_manager
//     ├─ 📄 employees        ← currently selected
//     ├─ 📄 salaries
//     └─ 👁 v_current_dept  (view)
//   ▶ performance_schema
//
// Behaviour:
//   - Databases are loaded via invoke("list_databases") once on mount.
//   - Clicking a database chevron → invoke("list_tables") lazily.
//   - Clicking a table name → sets ActiveDatabase + ActiveTable context signals.
//   - Right-click table → context menu: [Browse] [Query] [Schema] [Copy name]
//   - Search box at top filters table names across all expanded databases.
//
// Props: none – reads/writes context signals directly.

use leptos::*;
use leptos::prelude::*;

#[component]
pub fn ObjectTree() -> impl IntoView {
    view! {
        <aside class="object-tree">
            <input class="tree-search" type="search" placeholder="Search tables…" />
            // TODO: database list with lazy-loaded tables
        </aside>
    }
}
