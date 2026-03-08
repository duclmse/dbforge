// src/components/table_browser/data_grid.rs
//
// Virtualised data grid for displaying database rows.
//
// ── Props ────────────────────────────────────────────────────────────────────
//   columns:    Vec<ColumnMeta>          – ordered column descriptors
//   rows:       Vec<Vec<serde_json::Value>> – row data
//   sort:       RwSignal<Option<SortSpec>>  – current sort (highlight header)
//   on_sort:    Callback<SortSpec>          – fired when user clicks a header
//   col_widths: RwSignal<HashMap<String,f64>> – user-resized widths (px)
//
// ── Rendering strategy ───────────────────────────────────────────────────────
//   Use a CSS Grid layout with sticky first column and sticky header row.
//   Only render visible rows + a small overscan buffer (virtual scrolling).
//   Each cell value is passed to <CellRenderer /> which handles NULL, JSON,
//   long strings (truncate + expand on click), binary blobs, etc.
//
// ── Cell editing (future v2) ─────────────────────────────────────────────────
//   Double-click a cell → inline editable input → on blur emit an update event.
//   The parent page calls invoke("execute_query", UPDATE_sql) and refreshes.

use leptos::*;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnMeta {
    pub name: String,
    pub data_type: String,
    pub is_nullable: bool,
    pub is_primary_key: bool,
    pub is_unique: bool,
    pub is_auto_increment: bool,
    pub default_value: Option<String>,
    pub comment: Option<String>,
    pub max_length: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SortSpec {
    pub column: String,
    pub ascending: bool,
}

#[component]
pub fn DataGrid(
    #[prop(into)] columns: Vec<ColumnMeta>,
    #[prop(into)] rows: Vec<Vec<Value>>,
    #[prop(into, optional)] sort: RwSignal<Option<SortSpec>>,
    #[prop(into, optional)] on_sort: Option<Callback<SortSpec>>,
) -> impl IntoView {
    let container_ref = NodeRef::<html::Div>::new();
    let scroll_top = RwSignal::<f64>::new(0.0);
    
    const ROW_HEIGHT: f64 = 28.0;
    const VISIBLE_ROWS: usize = 20;
    const OVERSCAN: usize = 5;

    let first_visible_row = move || {
        let from_scroll = (scroll_top.get() / ROW_HEIGHT).floor() as usize;
        from_scroll.saturating_sub(OVERSCAN)
    };

    let last_visible_row = move || {
        let first = first_visible_row();
        (first + VISIBLE_ROWS + OVERSCAN * 2).min(rows.len())
    };

    let spacer_top_height = move || first_visible_row() as f64 * ROW_HEIGHT;
    let rows_clone = rows.clone();
    let spacer_bottom_height = move || {
        (rows_clone.len() as f64 - last_visible_row() as f64) * ROW_HEIGHT
    };

    // let col_widths = RwSignal::new(HashMap::<String,f64>::new());

    let on_header_click = move |col_name: String| {
        let current_sort = sort.get();
        
        let new_sort = match current_sort {
            Some(s) if s.column == col_name => SortSpec {
                column: col_name,
                ascending: !s.ascending,
            },
            _ => SortSpec {
                column: col_name,
                ascending: true,
            },
        };

        if let Some(callback) = on_sort {
            callback.run(new_sort.clone());
        }
        sort.set(Some(new_sort));
    };

    view! {
        <div
            class="data-grid"
            node_ref=container_ref
            on:scroll=move |e| {
                if let target = event_target::<web_sys::Element>(&e) {
                    scroll_top.set(target.scroll_top() as f64);
                }
            }
        >
            <table class="data-grid__table">
                {/* Header row */}
                <thead class="data-grid__header">
                    <tr>
                        {columns
                            .iter()
                            .enumerate()
                            .map(|(idx, col)| {
                                let col_clone = col.clone();
                                let col_name = col.name.clone();
                                let col_data_type = col.data_type.clone();
                                let col_name_click = col_name.clone();

                                let is_sorted = move || {
                                    sort.get()
                                        .map(|s| s.column == col_name)
                                        .unwrap_or(false)
                                };
                                let is_ascending = move || {
                                    sort.get()
                                        .map(|s| s.ascending)
                                        .unwrap_or(true)
                                };

                                view! {
                                    <th
                                        class=move || {
                                            format!(
                                                "data-grid__header-cell {}",
                                                if is_sorted() {
                                                    if is_ascending() { "sorted-asc" } else { "sorted-desc" }
                                                } else {
                                                    ""
                                                }
                                            )
                                        }
                                        on:click=move |_| on_header_click(col_name.clone())
                                    >
                                        <div class="header-cell-content">
                                            <span class="header-cell-name">{col_name.clone()}</span>
                                            <span class="header-cell-type">{col_data_type.clone()}</span>
                                            {is_sorted()
                                                .then(|| view! {
                                                    <span class="sort-indicator">
                                                        {if is_ascending() { "▲" } else { "▼" }}
                                                    </span>
                                                })
                                                .into_any()}
                                        </div>
                                    </th>
                                }
                            }
                        )
                        .collect::<Vec<_>>()}
                    </tr>
                </thead>

                <tbody class="data-grid__body">
                    {/* Top spacer */}
                    <tr style:height=move || format!("{}px", spacer_top_height())>
                        <td colspan=columns.len().to_string()></td>
                    </tr>

                    {/* Visible rows */}
                    {move || {
                        let first = first_visible_row();
                        let last = last_visible_row();
                        rows[first..last]
                            .iter()
                            .map(|row| {
                                view! {
                                    <tr class="data-grid__row">
                                        {row
                                            .iter()
                                            .enumerate()
                                            .map(|(col_idx, cell_value)| {
                                                view! {
                                                    <td class="data-grid__cell">
                                                        <CellRenderer value=cell_value.clone() />
                                                    </td>
                                                }
                                            })
                                            .collect::<Vec<_>>()}
                                    </tr>
                                }
                            })
                            .collect::<Vec<_>>()
                    }}

                    {/* Bottom spacer */}
                    <tr style:height=move || format!("{}px", spacer_bottom_height())>
                        <td colspan=columns.len().to_string()></td>
                    </tr>
                </tbody>
            </table>
        </div>
    }
}

#[component]
pub fn CellRenderer(value: Value) -> impl IntoView {
    match value {
        Value::Null => {
            view! {
                <span class="cell-null">NULL</span>
            }
            .into_any()
        }
        Value::Bool(b) => {
            view! {
                <span class="cell-bool">{if b { "true" } else { "false" }}</span>
            }
            .into_any()
        }
        Value::Number(n) => {
            view! {
                <span class="cell-number">{n.to_string()}</span>
            }
            .into_any()
        }
        Value::String(s) => {
            let display_text = if s.len() > 200 {
                format!("{}…", &s[..200])
            } else {
                s.clone()
            };

            if s.len() > 200 {
                view! {
                    <span class="cell-string" title=s>
                        {display_text}
                    </span>
                }
                .into_any()
            } else {
                view! {
                    <span class="cell-string">{s}</span>
                }
                .into_any()
            }
        }
        Value::Array(_) | Value::Object(_) => {
            let json_str = serde_json::to_string(&value).unwrap_or_default();
            let json_str_clone = json_str.clone();
            view! {
                <span class="cell-json" title=json_str>
                    {json_str_clone}
                </span>
            }
            .into_any()
        }
    }
}

