use async_graphql::{Context, InputObject, Object, Result, SimpleObject};
use sqlx::PgPool;
use std::collections::HashMap;

use crate::models::album::AlbumDetails;
use crate::models::user::UserGraphQL;
use crate::utils::query_builder::{build_where_clause, build_having_clause};

mod user_schema;
pub use user_schema::{UserQuery, UserMutation};

#[derive(async_graphql::Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum FilterOperator {
    Eq,
    Ne,
    Gt,
    Gte,
    Lt,
    Lte,
    Contains,
    NotContains,
    StartsWith,
    EndsWith,
}

#[derive(InputObject)]
pub struct PaginationInput {
    pub page: Option<i32>,
    pub page_size: Option<i32>,
}

#[derive(InputObject)]
pub struct SortInput {
    pub id: Vec<String>,
    pub desc: Option<bool>,
}

#[derive(InputObject)]
pub struct FilterInput {
    pub id: Vec<String>,
    pub value: String,
    pub operator: Option<FilterOperator>,
}

#[derive(SimpleObject)]
pub struct UserData {
    pub rows: Vec<UserGraphQL>, // Use UserGraphQL here
    pub row_count: i64,
}

#[derive(SimpleObject)]
pub struct AlbumData {
    pub rows: Vec<AlbumDetails>,
    pub row_count: i64,
}

pub struct Query;

#[Object]
impl Query {
    async fn albums_details(&self, ctx: &Context<'_>) -> Result<Vec<AlbumDetails>> {
        let pool = ctx.data::<PgPool>()?;
        let albums = sqlx::query_as::<_, AlbumDetails>(
            r#"
            SELECT
                "al"."AlbumId" as album_id,
                "al"."Title" AS album_title,
                "ar"."Name" AS artist_name,
                COUNT("t"."TrackId") AS track_count,
                STRING_AGG(DISTINCT "g"."Name", ', ') AS genres,
                MIN("t"."UnitPrice")::FLOAT8 AS min_price,
                MAX("t"."UnitPrice")::FLOAT8 AS max_price,
                AVG("t"."UnitPrice")::FLOAT8 AS avg_price
            FROM
                "Album" "al"
            JOIN
                "Artist" "ar" ON "al"."ArtistId" = "ar"."ArtistId"
            LEFT JOIN
                "Track" "t" ON "al"."AlbumId" = "t"."AlbumId"
            LEFT JOIN
                "Genre" "g" ON "t"."GenreId" = "g"."GenreId"
            GROUP BY
                "al"."AlbumId", "al"."Title", "ar"."Name"
            ORDER BY
                "al"."Title" ASC
            "#
        )
        .fetch_all(pool)
        .await?;
        Ok(albums)
    }

    async fn users_fluent_table(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        sort: Option<Vec<SortInput>>,
        filter: Option<Vec<FilterInput>>,
    ) -> Result<UserData> {
        let pool = ctx.data::<PgPool>()?;
        let user_claims = ctx.data::<crate::auth::Claims>();

        // Authorization check: Ensure a valid token is present
        if user_claims.is_err() {
            return Err(async_graphql::Error::new("Unauthorized: Authentication required."));
        }

        let page = pagination.as_ref().and_then(|p| p.page).unwrap_or(1);
        let page_size = pagination.as_ref().and_then(|p| p.page_size).unwrap_or(10);
        let offset = (page - 1) * page_size;

        let mut query_builder = sqlx::QueryBuilder::new("SELECT id, username, email, role, created_at, updated_at FROM users"); // Removed password_hash
        let mut count_query_builder = sqlx::QueryBuilder::new("SELECT COUNT(*) FROM users");

        let user_field_to_column_map: HashMap<String, String> = [
            ("id".to_string(), "id".to_string()),
            ("username".to_string(), "username".to_string()),
            ("email".to_string(), "email".to_string()),
            ("role".to_string(), "role".to_string()),
        ].iter().cloned().collect();

        let (where_clause, bindings) = build_where_clause(filter, &user_field_to_column_map);

        if !where_clause.is_empty() {
            query_builder.push(" ");
            query_builder.push(&where_clause);
            count_query_builder.push(" ");
            count_query_builder.push(&where_clause);
        }

        if let Some(sorts) = sort {
            query_builder.push(" ORDER BY ");
            let order_clauses: Vec<String> = sorts.into_iter().flat_map(|s| {
                let direction = if s.desc.unwrap_or(false) { "DESC" } else { "ASC" };
                s.id.into_iter().map(move |id_field| {
                    format!("{} {}", id_field, direction)
                })
            }).collect();
            query_builder.push(order_clauses.join(", "));
        }

        query_builder.push(format!(" LIMIT {} OFFSET {}", page_size, offset));

        let mut query = query_builder.build_query_as::<UserGraphQL>();
        for binding in &bindings {
            query = query.bind(binding.clone());
        }

        let users: Vec<UserGraphQL> = query
            .fetch_all(pool)
            .await?;

        let mut count_query = count_query_builder.build_query_scalar();
        for binding in bindings {
            count_query = count_query.bind(binding.clone());
        }

        let total_count: i64 = count_query
            .fetch_one(pool)
            .await?;

        Ok(UserData {
            rows: users,
            row_count: total_count,
        })
    }

    pub async fn users_query(&self) -> UserQuery {
        UserQuery
    }

    async fn albums_fluent_table(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        sort: Option<Vec<SortInput>>,
        filter: Option<Vec<FilterInput>>,
    ) -> Result<AlbumData> {
        let pool = ctx.data::<PgPool>()?;
        let user_claims = ctx.data::<crate::auth::Claims>();

        // Authorization check: Ensure a valid token is present
        if user_claims.is_err() {
            return Err(async_graphql::Error::new("Unauthorized: Authentication required."));
        }

        let page = pagination.as_ref().and_then(|p| p.page).unwrap_or(1);
        let page_size = pagination.as_ref().and_then(|p| p.page_size).unwrap_or(10);
        let offset = (page - 1) * page_size;

        let mut query_builder = sqlx::QueryBuilder::new(
            r#"
            SELECT
                "al"."AlbumId" as album_id,
                "al"."Title" AS album_title,
                "ar"."Name" AS artist_name,
                COUNT("t"."TrackId") AS track_count,
                STRING_AGG(DISTINCT "g"."Name", ', ') AS genres,
                MIN("t"."UnitPrice")::FLOAT8 AS min_price,
                MAX("t"."UnitPrice")::FLOAT8 AS max_price,
                AVG("t"."UnitPrice")::FLOAT8 AS avg_price
            FROM
                "Album" "al"
            JOIN
                "Artist" "ar" ON "al"."ArtistId" = "ar"."ArtistId"
            LEFT JOIN
                "Track" "t" ON "al"."AlbumId" = "t"."AlbumId"
            LEFT JOIN
                "Genre" "g" ON "t"."GenreId" = "g"."GenreId"
            "#
        );
        let mut count_query_builder = sqlx::QueryBuilder::new(
            r#"
            SELECT COUNT(*) FROM (
                SELECT 1
                FROM
                    "Album" "al"
                JOIN
                    "Artist" "ar" ON "al"."ArtistId" = "ar"."ArtistId"
                LEFT JOIN
                    "Track" "t" ON "al"."AlbumId" = "t"."AlbumId"
                LEFT JOIN
                    "Genre" "g" ON "t"."GenreId" = "g"."GenreId"
            "#
        );

        let album_field_to_column_map: HashMap<String, String> = [
            ("album_id".to_string(), "\"al\".\"AlbumId\"".to_string()),
            ("album_title".to_string(), "\"al\".\"Title\"".to_string()),
            ("artist_name".to_string(), "\"ar\".\"Name\"".to_string()),
            ("track_count".to_string(), "COUNT(\"t\".\"TrackId\")".to_string()),
            ("genres".to_string(), "STRING_AGG(DISTINCT \"g\".\"Name\", ', ')".to_string()),
            ("min_price".to_string(), "MIN(\"t\".\"UnitPrice\")".to_string()),
            ("max_price".to_string(), "MAX(\"t\".\"UnitPrice\")".to_string()),
            ("avg_price".to_string(), "AVG(\"t\".\"UnitPrice\")".to_string()),
        ].iter().cloned().collect();

        let aggregate_fields: std::collections::HashSet<&str> = [
            "track_count", "genres", "min_price", "max_price", "avg_price"
        ].iter().cloned().collect();

        let mut where_filters: Vec<FilterInput> = Vec::new();
        let mut having_filters: Vec<FilterInput> = Vec::new();

        if let Some(filters) = filter {
            for f in filters {
                let mut is_aggregate_filter = false;
                for id_field in &f.id {
                    if aggregate_fields.contains(id_field.as_str()) {
                        is_aggregate_filter = true;
                        break;
                    }
                }
                if is_aggregate_filter {
                    having_filters.push(f);
                } else {
                    where_filters.push(f);
                }
            }
        }

        let (where_clause, mut bindings) = build_where_clause(Some(where_filters), &album_field_to_column_map);

        if !where_clause.is_empty() {
            query_builder.push(" ");
            query_builder.push(&where_clause);
            count_query_builder.push(" ");
            count_query_builder.push(&where_clause);
        }

        query_builder.push(
            r#"
            GROUP BY
                "al"."AlbumId", "al"."Title", "ar"."Name"
            "#
        );
        count_query_builder.push(
            r#"
            GROUP BY
                "al"."AlbumId", "al"."Title", "ar"."Name"
            "#
        );

        let (having_clause, having_bindings) = build_having_clause(Some(having_filters), &album_field_to_column_map, bindings.len() + 1);
        bindings.extend(having_bindings); // Extend the main bindings vector

        if !having_clause.is_empty() {
            query_builder.push(" ");
            query_builder.push(&having_clause);
            count_query_builder.push(" ");
            count_query_builder.push(&having_clause);
        }
        count_query_builder.push(") AS subquery");

        if let Some(sorts) = sort {
            query_builder.push(" ORDER BY ");
            let order_clauses: Vec<String> = sorts.into_iter().flat_map(|s| {
                let direction = if s.desc.unwrap_or(false) { "DESC" } else { "ASC" };
                s.id.into_iter().map(move |id_field| {
                    let column = match id_field.as_str() {
                        "album_id" => "\"al\".\"AlbumId\"",
                        "album_title" => "\"al\".\"Title\"",
                        "artist_name" => "\"ar\".\"Name\"",
                        "track_count" => "COUNT(\"t\".\"TrackId\")",
                        "min_price" => "MIN(\"t\".\"UnitPrice\")",
                        "max_price" => "MAX(\"t\".\"UnitPrice\")",
                        "avg_price" => "AVG(\"t\".\"UnitPrice\")",
                        _ => "\"al\".\"AlbumId\"", // Default sort
                    };
                    format!("{} {}", column, direction)
                })
            }).collect();
            query_builder.push(order_clauses.join(", "));
        } else {
            query_builder.push(" ORDER BY \"al\".\"Title\" ASC"); // Default sort if none provided
        }

        query_builder.push(format!(" LIMIT {} OFFSET {}", page_size, offset));

        let mut query = query_builder.build_query_as::<AlbumDetails>();
        for binding in &bindings {
            query = query.bind(binding.clone());
        }

        let albums: Vec<AlbumDetails> = query
            .fetch_all(pool)
            .await?;

        let mut count_query = count_query_builder.build_query_scalar();
        for binding in bindings {
            count_query = count_query.bind(binding.clone());
        }

        let total_count: i64 = count_query
            .fetch_one(pool)
            .await?;

        Ok(AlbumData {
            rows: albums,
            row_count: total_count,
        })
    }
}

pub struct Mutation;

#[Object]
impl Mutation {
    pub async fn users_mutation(&self) -> UserMutation {
        UserMutation
    }
}