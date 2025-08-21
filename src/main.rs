use axum::{
    routing::{get, post},
    Router,
    Extension,
    response::{Html},
    middleware,
};
use tower_http::cors::{Any, CorsLayer};
use async_graphql::{EmptySubscription, Schema, http::GraphiQLSource};
use sqlx::postgres::PgPoolOptions;
use dotenv::dotenv;
use std::env;
use tracing_subscriber;

use crate::handlers::{auth_middleware, graphql_handler};

mod auth;
mod models;
mod schema;
mod handlers;
mod utils;

#[tokio::main]
async fn main() {
    dotenv().ok(); // Load .env file
    tracing_subscriber::fmt::init();

    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create Postgres pool");

    let schema = Schema::build(schema::Query, schema::Mutation, EmptySubscription)
        .data(pool.clone())
        .finish();

    // build our application with a single route
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/graphql", post(graphql_handler))
        .route("/graphql", get(Html(GraphiQLSource::build().endpoint("/graphql").finish())))
        .layer(middleware::from_fn_with_state(pool.clone(), auth_middleware))
        .layer(
            CorsLayer::new()
                .allow_origin(["http://localhost:3000".parse().unwrap()])
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(schema) // Add schema as the application state
        .layer(Extension(pool)); // Keep pool as Extension

    // run it with hyper on `localhost:8000`
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000")
        .await
        .unwrap();

    println!("Listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("expect tokio::signal::ctrl_c() error");

    println!("signal received, starting graceful shutdown");
}
