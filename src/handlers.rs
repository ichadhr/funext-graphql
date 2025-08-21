use axum::{
    extract::State,
    response::{IntoResponse},
    middleware::Next,
    http::{Request, StatusCode},
    http::header::HeaderMap,
};
use async_graphql::{EmptySubscription, Schema};
use sqlx::PgPool;
use serde_json;
use http_body_util::BodyExt; // For BodyExt::collect

use crate::auth::decode_token;
use crate::schema;

pub async fn auth_middleware(
    State(_pool): State<PgPool>,
    req: Request<axum::body::Body>,
    next: Next,
) -> Result<axum::response::Response, axum::response::Response> {
    let (parts, body) = req.into_parts();

    let bytes = body.collect().await.map_err(|e| {
        eprintln!("Failed to read request body: {:?}", e);
        (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response()
    })?.to_bytes();

    let mut req = Request::from_parts(parts, axum::body::Body::from(bytes.clone()));

    let is_login_operation = String::from_utf8_lossy(&bytes).contains("login(");

    let token = req
        .headers()
        .get("Authorization")
        .and_then(|header| header.to_str().ok())
        .and_then(|header| header.strip_prefix("Bearer "))
        .map(String::from);

    if token.is_some() {
        if let Some(token) = token {
            match decode_token(&token).await {
                Ok(claims) => {
                    println!("Claims decoded successfully: {:?}", claims);
                    req.extensions_mut().insert(claims);
                }
                Err(e) => {
                    eprintln!("Token decoding failed: {:?}", e);
                    let error_message = format!("Unauthorized: Invalid token");
                    let json_response = axum::response::Json(serde_json::json!({ "error": error_message }));
                    return Err((StatusCode::UNAUTHORIZED, json_response).into_response());
                }
            }
        }
    } else if !is_login_operation {
        println!("No Authorization header found for protected operation.");
        let error_message = format!("Unauthorized: Token required");
        let json_response = axum::response::Json(serde_json::json!({ "error": error_message }));
        return Err((StatusCode::UNAUTHORIZED, json_response).into_response());
    } else {
        println!("No Authorization header found, but it's a login operation.");
    }

    Ok(next.run(req).await)
}

pub async fn graphql_handler(
    State(schema): State<Schema<schema::Query, schema::Mutation, EmptySubscription>>,
    headers: HeaderMap,
    req: async_graphql_axum::GraphQLRequest,
) -> async_graphql_axum::GraphQLResponse {
    let mut req = req.into_inner();
    let token = headers
        .get("Authorization")
        .and_then(|header| header.to_str().ok())
        .and_then(|header| header.strip_prefix("Bearer "))
        .map(String::from);

    if let Some(token) = token {
        match decode_token(&token).await {
            Ok(claims) => {
                req = req.data(claims);
            }
            Err(e) => {
                eprintln!("Token decoding failed in graphql_handler: {:?}", e);
            }
        }
    }

    schema.execute(req).await.into()
}