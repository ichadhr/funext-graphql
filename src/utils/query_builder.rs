// src/utils/query_builder.rs
use std::collections::HashMap;
use crate::schema::{FilterInput, FilterOperator};

pub fn build_where_clause(
    filters: Option<Vec<FilterInput>>,
    field_to_column_map: &HashMap<String, String>,
) -> (String, Vec<String>) {
    let mut where_clauses = Vec::new();
    let mut bindings = Vec::new();

    if let Some(filters) = filters {
        for filter in filters {
            let mut or_sub_clauses = Vec::new();
            for id_field in filter.id {
                if let Some(column_name) = field_to_column_map.get(&id_field) {
                    let operator = filter.operator.unwrap_or(FilterOperator::Contains); // Default to Contains
                    let param_index = bindings.len() + 1;
                    match operator {
                        FilterOperator::Eq => {
                            or_sub_clauses.push(format!("{} = ${}", column_name, param_index));
                            bindings.push(filter.value.clone());
                        }
                        FilterOperator::Ne => {
                            or_sub_clauses.push(format!("{} != ${}", column_name, param_index));
                            bindings.push(filter.value.clone());
                        }
                        FilterOperator::Gt => {
                            or_sub_clauses.push(format!("{} > ${}", column_name, param_index));
                            bindings.push(filter.value.clone());
                        }
                        FilterOperator::Gte => {
                            or_sub_clauses.push(format!("{} >= ${}", column_name, param_index));
                            bindings.push(filter.value.clone());
                        }
                        FilterOperator::Lt => {
                            or_sub_clauses.push(format!("{} < ${}", column_name, param_index));
                            bindings.push(filter.value.clone());
                        }
                        FilterOperator::Lte => {
                            or_sub_clauses.push(format!("{} <= ${}", column_name, param_index));
                            bindings.push(filter.value.clone());
                        }
                        FilterOperator::Contains => {
                            or_sub_clauses.push(format!("CAST({} AS TEXT) ILIKE ${}", column_name, param_index));
                            bindings.push(format!("%{}%", filter.value.clone()));
                        }
                        FilterOperator::NotContains => {
                            or_sub_clauses.push(format!("CAST({} AS TEXT) NOT ILIKE ${}", column_name, param_index));
                            bindings.push(format!("%{}%", filter.value.clone()));
                        }
                        FilterOperator::StartsWith => {
                            or_sub_clauses.push(format!("CAST({} AS TEXT) ILIKE ${}", column_name, param_index));
                            bindings.push(format!("{}%", filter.value.clone()));
                        }
                        FilterOperator::EndsWith => {
                            or_sub_clauses.push(format!("CAST({} AS TEXT) ILIKE ${}", column_name, param_index));
                            bindings.push(format!("%{}", filter.value.clone()));
                        }
                    }
                }
            }
            if !or_sub_clauses.is_empty() {
                where_clauses.push(format!("({})", or_sub_clauses.join(" OR ")));
            }
        }
    }

    if where_clauses.is_empty() {
        ("".to_string(), Vec::new())
    } else {
        (format!("WHERE {}", where_clauses.join(" AND ")), bindings)
    }
}
pub fn build_having_clause(
    filters: Option<Vec<FilterInput>>,
    field_to_column_map: &HashMap<String, String>,
    start_index: usize, // New parameter to handle parameter indexing
) -> (String, Vec<String>) {
    let mut having_clauses = Vec::new();
    let mut bindings = Vec::new();

    if let Some(filters) = filters {
        for filter in filters {
            let mut or_sub_clauses = Vec::new();
            for id_field in filter.id {
                if let Some(column_name) = field_to_column_map.get(&id_field) {
                    let operator = filter.operator.unwrap_or(FilterOperator::Contains); // Default to Contains
                    let param_index = start_index + bindings.len();
                    match operator {
                        FilterOperator::Eq => {
                            or_sub_clauses.push(format!("{} = ${}", column_name, param_index));
                            bindings.push(filter.value.clone());
                        }
                        FilterOperator::Ne => {
                            or_sub_clauses.push(format!("{} != ${}", column_name, param_index));
                            bindings.push(filter.value.clone());
                        }
                        FilterOperator::Gt => {
                            or_sub_clauses.push(format!("{} > ${}", column_name, param_index));
                            bindings.push(filter.value.clone());
                        }
                        FilterOperator::Gte => {
                            or_sub_clauses.push(format!("{} >= ${}", column_name, param_index));
                            bindings.push(filter.value.clone());
                        }
                        FilterOperator::Lt => {
                            or_sub_clauses.push(format!("{} < ${}", column_name, param_index));
                            bindings.push(filter.value.clone());
                        }
                        FilterOperator::Lte => {
                            or_sub_clauses.push(format!("{} <= ${}", column_name, param_index));
                            bindings.push(filter.value.clone());
                        }
                        FilterOperator::Contains => {
                            or_sub_clauses.push(format!("CAST({} AS TEXT) ILIKE ${}", column_name, param_index));
                            bindings.push(format!("%{}%", filter.value.clone()));
                        }
                        FilterOperator::NotContains => {
                            or_sub_clauses.push(format!("CAST({} AS TEXT) NOT ILIKE ${}", column_name, param_index));
                            bindings.push(format!("%{}%", filter.value.clone()));
                        }
                        FilterOperator::StartsWith => {
                            or_sub_clauses.push(format!("CAST({} AS TEXT) ILIKE ${}", column_name, param_index));
                            bindings.push(format!("{}%", filter.value.clone()));
                        }
                        FilterOperator::EndsWith => {
                            or_sub_clauses.push(format!("CAST({} AS TEXT) ILIKE ${}", column_name, param_index));
                            bindings.push(format!("%{}", filter.value.clone()));
                        }
                    }
                }
            }
            if !or_sub_clauses.is_empty() {
                having_clauses.push(format!("({})", or_sub_clauses.join(" OR ")));
            }
        }
    }

    if having_clauses.is_empty() {
        ("".to_string(), Vec::new())
    } else {
        (format!("HAVING {}", having_clauses.join(" AND ")), bindings)
    }
}