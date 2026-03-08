// src/components/table_browser/filter_bar.rs
//
// Renders a row of quick-filter controls above the data grid.
//
// ── Props ────────────────────────────────────────────────────────────────────
//   columns:    Vec<ColumnMeta>   – column choices for the column picker
//   on_change:  Callback<Option<FilterSpec>>
//
// ── UI ───────────────────────────────────────────────────────────────────────
//  [Column ▾] [Operator ▾] [Value___________] [Apply] [Clear]
//
// Operators shown depend on the column's data_type:
//   text types   → Equals, NotEquals, Contains, StartsWith, EndsWith, IsNull, IsNotNull
//   numeric/date → Equals, NotEquals, GreaterThan, LessThan, IsNull, IsNotNull

use leptos::*;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FilterOperator {
    Equals,
    NotEquals,
    Contains,
    StartsWith,
    EndsWith,
    GreaterThan,
    LessThan,
    IsNull,
    IsNotNull,
}

impl FilterOperator {
    pub fn display_name(&self) -> &'static str {
        match self {
            FilterOperator::Equals => "= (Equals)",
            FilterOperator::NotEquals => "≠ (Not equals)",
            FilterOperator::Contains => "Contains",
            FilterOperator::StartsWith => "Starts with",
            FilterOperator::EndsWith => "Ends with",
            FilterOperator::GreaterThan => "> (Greater than)",
            FilterOperator::LessThan => "< (Less than)",
            FilterOperator::IsNull => "IS NULL",
            FilterOperator::IsNotNull => "IS NOT NULL",
        }
    }

    pub fn needs_value(&self) -> bool {
        !matches!(self, FilterOperator::IsNull | FilterOperator::IsNotNull)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterSpec {
    pub column: String,
    pub operator: FilterOperator,
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct ColumnMeta {
    pub name: String,
    pub data_type: String,
}

fn is_text_type(data_type: &str) -> bool {
    let lower = data_type.to_lowercase();
    lower.contains("char")
        || lower.contains("text")
        || lower.contains("string")
        || lower.contains("varchar")
}

fn get_operators_for_column(data_type: &str) -> Vec<FilterOperator> {
    if is_text_type(data_type) {
        vec![
            FilterOperator::Equals,
            FilterOperator::NotEquals,
            FilterOperator::Contains,
            FilterOperator::StartsWith,
            FilterOperator::EndsWith,
            FilterOperator::IsNull,
            FilterOperator::IsNotNull,
        ]
    } else {
        vec![
            FilterOperator::Equals,
            FilterOperator::NotEquals,
            FilterOperator::GreaterThan,
            FilterOperator::LessThan,
            FilterOperator::IsNull,
            FilterOperator::IsNotNull,
        ]
    }
}

#[component]
pub fn FilterBar(
    #[prop(into)] columns: Vec<ColumnMeta>,
    #[prop(into, optional)] on_change: Option<Callback<Option<FilterSpec>>>,
) -> impl IntoView {
    let selected_column = create_rw_signal(columns.first().map(|c| c.name.clone()).unwrap_or_default());
    let selected_operator = create_rw_signal(FilterOperator::Equals);
    let filter_value = create_rw_signal(String::new());

    let available_operators = move || {
        let col_name = selected_column.get();
        columns
            .iter()
            .find(|c| c.name == col_name)
            .map(|c| get_operators_for_column(&c.data_type))
            .unwrap_or_default()
    };

    let on_apply = move |_| {
        if selected_operator.get().needs_value() && filter_value.get().is_empty() {
            return; // Don't apply filter if value is required but empty
        }

        let filter = FilterSpec {
            column: selected_column.get(),
            operator: selected_operator.get(),
            value: filter_value.get(),
        };

        if let Some(callback) = on_change {
            callback.run(Some(filter));
        }
    };

    let on_clear = move |_| {
        selected_column.set(columns.first().map(|c| c.name.clone()).unwrap_or_default());
        selected_operator.set(FilterOperator::Equals);
        filter_value.set(String::new());

        if let Some(callback) = on_change {
            callback.run(None);
        }
    };

    view! {
        <div class="filter-bar">
            <div class="filter-bar__group">
                <label class="filter-bar__label">Column:</label>
                <select
                    class="filter-bar__select"
                    on:change=move |e| {
                        let new_col = event_target_value(&e);
                        selected_column.set(new_col);
                        // Reset operator to first available for this column
                        if let Some(ops) = available_operators().first() {
                            selected_operator.set(ops.clone());
                        }
                    }
                    prop:value=move || selected_column.get()
                >
                    {columns
                        .iter()
                        .map(|col| {
                            let name = col.name.clone();
                            view! {
                                <option value=col.name.clone()>
                                    {name.clone()}
                                </option>
                            }
                        })
                        .collect::<Vec<_>>()}
                </select>
            </div>

            <div class="filter-bar__group">
                <label class="filter-bar__label">Operator:</label>
                <select
                    class="filter-bar__select"
                    on:change=move |e| {
                        let op_str = event_target_value(&e);
                        let op = match op_str.as_str() {
                            "equals" => FilterOperator::Equals,
                            "not_equals" => FilterOperator::NotEquals,
                            "contains" => FilterOperator::Contains,
                            "starts_with" => FilterOperator::StartsWith,
                            "ends_with" => FilterOperator::EndsWith,
                            "greater_than" => FilterOperator::GreaterThan,
                            "less_than" => FilterOperator::LessThan,
                            "is_null" => FilterOperator::IsNull,
                            "is_not_null" => FilterOperator::IsNotNull,
                            _ => FilterOperator::Equals,
                        };
                        selected_operator.set(op);
                    }
                    prop:value=move || {
                        format!("{:?}", selected_operator.get()).to_lowercase()
                    }
                >
                    {move || {
                        available_operators()
                            .iter()
                            .map(|op| {
                                let op_debug = format!("{:?}", op).to_lowercase();
                                view! {
                                    <option value=op_debug>
                                        {op.display_name()}
                                    </option>
                                }
                            })
                            .collect::<Vec<_>>()
                    }}
                </select>
            </div>

            {move || {
                if selected_operator.get().needs_value() {
                    view! {
                        <div class="filter-bar__group">
                            <label class="filter-bar__label">Value:</label>
                            <input
                                class="filter-bar__input"
                                type="text"
                                placeholder="Enter filter value"
                                on:input=move |e| {
                                    filter_value.set(event_target_value(&e));
                                }
                                prop:value=move || filter_value.get()
                            />
                        </div>
                    }
                    .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}

            <div class="filter-bar__buttons">
                <button class="filter-bar__button filter-bar__button--apply" on:click=on_apply>
                    "Apply"
                </button>
                <button class="filter-bar__button filter-bar__button--clear" on:click=on_clear>
                    "Clear"
                </button>
            </div>
        </div>
    }
}

