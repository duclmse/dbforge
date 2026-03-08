// src-tauri/src/db/query_builder.rs
//
// Builds parameterised SQL strings for the table browser.
// Never interpolates raw user strings to prevent SQL injection.

use crate::models::{FetchRowsRequest, FilterOperator};

pub struct SelectQuery {
    pub sql: String,
    /// Bind parameters in the order they appear as `?` placeholders.
    pub params: Vec<String>,
}

/// Build a paginated SELECT for MySQL dialect (backtick quoting).
/// For PostgreSQL use build_select_pg() which uses $1, $2 placeholders.
pub fn build_select_mysql(req: &FetchRowsRequest) -> SelectQuery {
    let mut params: Vec<String> = Vec::new();
    let mut sql = format!(
        "SELECT * FROM `{}`.`{}`",
        escape_identifier(&req.database),
        escape_identifier(&req.table)
    );

    // ── WHERE ─────────────────────────────────────────────────────────────
    if let Some(filter) = &req.filter {
        let col = format!("`{}`", escape_identifier(&filter.column));
        let clause = match filter.operator {
            FilterOperator::Equals       => { params.push(filter.value.clone()); format!("{col} = ?") }
            FilterOperator::NotEquals    => { params.push(filter.value.clone()); format!("{col} != ?") }
            FilterOperator::Contains     => { params.push(format!("%{}%", filter.value)); format!("{col} LIKE ?") }
            FilterOperator::StartsWith   => { params.push(format!("{}%", filter.value)); format!("{col} LIKE ?") }
            FilterOperator::EndsWith     => { params.push(format!("%{}", filter.value)); format!("{col} LIKE ?") }
            FilterOperator::GreaterThan  => { params.push(filter.value.clone()); format!("{col} > ?") }
            FilterOperator::LessThan     => { params.push(filter.value.clone()); format!("{col} < ?") }
            FilterOperator::IsNull       => format!("{col} IS NULL"),
            FilterOperator::IsNotNull    => format!("{col} IS NOT NULL"),
        };
        sql.push_str(&format!(" WHERE {clause}"));
    }

    // ── ORDER BY ──────────────────────────────────────────────────────────
    if let Some(sort) = &req.sort_by {
        let dir = if sort.ascending { "ASC" } else { "DESC" };
        sql.push_str(&format!(
            " ORDER BY `{}` {dir}",
            escape_identifier(&sort.column)
        ));
    }

    // ── LIMIT / OFFSET ────────────────────────────────────────────────────
    let offset = req.page.saturating_sub(1) * req.page_size;
    sql.push_str(&format!(" LIMIT {} OFFSET {}", req.page_size, offset));

    SelectQuery { sql, params }
}

/// Strip characters that could break backtick-quoted identifiers.
/// Identifiers are already wrapped in backticks so this just prevents
/// a malicious column name from including a backtick itself.
fn escape_identifier(s: &str) -> String {
    s.replace('`', "")
}
