// src/components/table_browser/mod.rs
//
// ── Feature overview ─────────────────────────────────────────────────────────
//
//  TableBrowser is the primary data inspection panel.
//
//  Sub-components:
//    <DataGrid />         – virtualised grid of rows (key perf concern for 300k rows)
//    <ColumnHeader />     – click to sort, drag to resize
//    <FilterBar />        – quick filter per column with operator dropdown
//    <PaginationBar />    – page selector + rows-per-page control
//    <CellRenderer />     – renders cell values (NULL tag, truncated BLOBs, etc.)
//
//  Data flow:
//    1. Reads ActiveConnection, ActiveDatabase, ActiveTable from context.
//    2. Derives a FetchRowsRequest from those + local sort/filter/page signals.
//    3. Calls invoke("fetch_rows", req) → RowsResult.
//    4. DataGrid renders columns + rows from RowsResult.
//
//  Sort state:    RwSignal<Option<SortSpec>>
//  Filter state:  RwSignal<Option<FilterSpec>>
//  Page state:    RwSignal<u64>  (1-indexed)
//  Page size:     RwSignal<u64>  (default 100, options: 50 / 100 / 500)
//
//  Performance notes:
//    - Use leptos-use::use_virtual_list or a custom windowed renderer for the
//      grid rows so the DOM never holds more than ~50 rows at once.
//    - Column widths stored in a HashMap<String, f64> signal for drag-resize.
//    - Debounce the filter input with a 300ms delay before re-fetching.

use leptos::*;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

mod data_grid;
mod filter_bar;
mod pagination_bar;

pub use data_grid::{DataGrid, CellRenderer, ColumnMeta as DGColumnMeta, SortSpec as DGSortSpec};
pub use filter_bar::{FilterBar, FilterSpec, FilterOperator, ColumnMeta as FBColumnMeta};
pub use pagination_bar::PaginationBar;

use crate::store::*;
use crate::tauri_client;

// Re-export these for convenience, but define them here for consistency
pub type SortSpec = data_grid::SortSpec;

// Tauri models for IPC
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchRowsRequest {
    pub connection_id: Uuid,
    pub database: String,
    pub table: String,
    pub page: u64,
    pub page_size: u64,
    pub sort_by: Option<SortSpec>,
    pub filter: Option<FilterSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RowsResult {
    pub columns: Vec<data_grid::ColumnMeta>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub total_rows: u64,
    pub page: u64,
    pub page_size: u64,
}

#[component]
pub fn TableBrowser() -> impl IntoView {
    // Get global context signals
    let active_connection = use_context::<ActiveConnection>()
        .expect("ActiveConnection must be provided")
        .0;
    let active_database = use_context::<ActiveDatabase>()
        .expect("ActiveDatabase must be provided")
        .0;
    let active_table = use_context::<ActiveTable>()
        .expect("ActiveTable must be provided")
        .0;

    // Local state for table browser
    let sort = RwSignal::<Option<SortSpec>>::new(None);
    let filter = RwSignal::<Option<FilterSpec>>::new(None);
    let page = RwSignal::<u64>::new(1u64);
    let page_size = RwSignal::<u64>::new(100u64);

    // Fetch data when connection/database/table or pagination settings change
    let rows_result = create_resource(
        move || {
            (
                active_connection.get(),
                active_database.get(),
                active_table.get(),
                page.get(),
                page_size.get(),
                sort.get(),
                filter.get(),
            )
        },
        move |(conn_id, db, table, p, ps, s, f)| async move {
            match (conn_id, db.clone(), table.clone()) {
                (Some(connection_id), Some(database), Some(table)) => {
                    let request = FetchRowsRequest {
                        connection_id,
                        database,
                        table,
                        page: p,
                        page_size: ps,
                        sort_by: s,
                        filter: f,
                    };

                    match tauri_client::invoke_result::<RowsResult>("fetch_rows", &request).await {
                        Ok(result) => Ok(result),
                        Err(e) => {
                            logging::warn!("Failed to fetch rows: {}", e);
                            Err(e)
                        }
                    }
                }
                _ => {
                    // No connection/database/table selected
                    Err("No table selected".to_string())
                }
            }
        },
    );

    // Helper to get columns for FilterBar
    let filter_columns = move || {
        rows_result
            .get()
            .and_then(|r| r.ok())
            .map(|r| {
                r.columns
                    .into_iter()
                    .map(|col| filter_bar::ColumnMeta {
                        name: col.name,
                        data_type: col.data_type,
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };

    let on_sort_change = move |new_sort: SortSpec| {
        sort.set(Some(new_sort));
        page.set(1); // Reset to first page on sort change
    };

    let on_filter_change = move |new_filter: Option<FilterSpec>| {
        filter.set(new_filter);
        page.set(1); // Reset to first page on filter change
    };

    let on_page_change = move |new_page: u64| {
        page.set(new_page);
    };

    let on_page_size_change = move |new_size: u64| {
        page_size.set(new_size);
        page.set(1); // Reset to first page on page size change
    };

    view! {
        <div class="table-browser">
            {move || {
                match rows_result.get() {
                    Some(Ok(result)) => {
                        view! {
                            <div class="table-browser__content">
                                <FilterBar
                                    columns=filter_columns()
                                    on_change=Callback::new(on_filter_change)
                                />

                                <DataGrid
                                    columns=result.columns.clone()
                                    rows=result.rows.clone()
                                    sort
                                    on_sort=Callback::new(on_sort_change)
                                />

                                <PaginationBar
                                    page
                                    page_size
                                    total=RwSignal::new(result.total_rows)
                                    on_page_change=Callback::new(on_page_change)
                                    on_page_size_change=Callback::new(on_page_size_change)
                                />
                            </div>
                        }
                        .into_any()
                    }
                    Some(Err(e)) => {
                        view! {
                            <div class="table-browser__error">
                                <p>"Error loading table: "</p>
                                <code>{e}</code>
                            </div>
                        }
                        .into_any()
                    }
                    None => {
                        view! {
                            <div class="table-browser__loading">
                                <p>"Loading table data..."</p>
                            </div>
                        }
                        .into_any()
                    }
                }
            }}
        </div>
    }
}

/// Helper module for logging (compatibility)
mod logging {
    pub fn warn(msg: &str) {
        web_sys::console::warn_1(&wasm_bindgen::JsValue::from_str(msg));
    }
}

