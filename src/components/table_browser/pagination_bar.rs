// src/components/table_browser/pagination_bar.rs
//
// ── Props ────────────────────────────────────────────────────────────────────
//   page:      ReadSignal<u64>         – current page (1-indexed)
//   page_size: RwSignal<u64>           – rows per page
//   total:     ReadSignal<u64>         – total row count for the current table
//   on_change: Callback<u64>           – new page number
//
// ── UI ───────────────────────────────────────────────────────────────────────
//  [◀◀] [◀] Page [3] of 27  [▶] [▶▶]   Rows per page: [100 ▾]
//  Showing rows 201–300 of 27,002

use leptos::*;
use leptos::prelude::*;

#[component]
pub fn PaginationBar(
    #[prop(into)] page: RwSignal<u64>,
    #[prop(into)] page_size: RwSignal<u64>,
    #[prop(into)] total: ReadSignal<u64>,
    #[prop(into, optional)] on_page_change: Option<Callback<u64>>,
    #[prop(into, optional)] on_page_size_change: Option<Callback<u64>>,
) -> impl IntoView {
    let max_page = move || {
        let total_rows = total.get();
        let page_sz = page_size.get();
        if page_sz == 0 {
            1
        } else {
            (total_rows + page_sz - 1) / page_sz
        }
    };

    let row_start = move || {
        let p = page.get();
        let ps = page_size.get();
        if p <= 1 { 1 } else { (p - 1) * ps + 1 }
    };

    let row_end = move || {
        let p = page.get();
        let ps = page_size.get();
        (p * ps).min(total.get())
    };

    let on_first = move |_| {
        page.set(1);
        if let Some(callback) = on_page_change {
            callback.run(1);
        }
    };

    let on_prev = move |_| {
        let new_page = (page.get() - 1).max(1);
        page.set(new_page);
        if let Some(callback) = on_page_change {
            callback.run(new_page);
        }
    };

    let on_next = move |_| {
        let new_page = (page.get() + 1).min(max_page());
        page.set(new_page);
        if let Some(callback) = on_page_change {
            callback.run(new_page);
        }
    };

    let on_last = move |_| {
        let max = max_page();
        page.set(max);
        if let Some(callback) = on_page_change {
            callback.run(max);
        }
    };

    let on_page_size_select = move |e| {
        if let Ok(size) = event_target_value(&e).parse::<u64>() {
            page_size.set(size);
            page.set(1); // Reset to first page when changing page size
            if let Some(callback) = on_page_size_change {
                callback.run(size);
            }
            if let Some(callback) = on_page_change {
                callback.run(1);
            }
        }
    };

    view! {
        <div class="pagination-bar">
            <div class="pagination-bar__left">
                <button
                    class="pagination-bar__button"
                    on:click=on_first
                    disabled=move || page.get() <= 1
                    title="First page"
                >
                    "⟨⟨"
                </button>
                <button
                    class="pagination-bar__button"
                    on:click=on_prev
                    disabled=move || page.get() <= 1
                    title="Previous page"
                >
                    "⟨"
                </button>

                <div class="pagination-bar__info">
                    <span>
                        "Page "
                        <strong>{move || page.get()}</strong>
                        " of "
                        <strong>{move || max_page()}</strong>
                    </span>
                </div>

                <button
                    class="pagination-bar__button"
                    on:click=on_next
                    disabled=move || page.get() >= max_page()
                    title="Next page"
                >
                    "⟩"
                </button>
                <button
                    class="pagination-bar__button"
                    on:click=on_last
                    disabled=move || page.get() >= max_page()
                    title="Last page"
                >
                    "⟩⟩"
                </button>
            </div>

            <div class="pagination-bar__right">
                <label class="pagination-bar__label">
                    "Rows per page:"
                </label>
                <select
                    class="pagination-bar__select"
                    on:change=on_page_size_select
                    prop:value=move || page_size.get().to_string()
                >
                    <option value="50">50</option>
                    <option value="100">100</option>
                    <option value="500">500</option>
                </select>

                <span class="pagination-bar__summary">
                    {move || {
                        format!(
                            "Showing {} – {} of {}",
                            row_start(),
                            row_end(),
                            total.get()
                        )
                    }}
                </span>
            </div>
        </div>
    }
}

