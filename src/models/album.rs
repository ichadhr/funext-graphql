use serde::{Serialize, Deserialize};
use sqlx::FromRow;
use async_graphql::{Object};

#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct AlbumDetails {
    pub album_id: i32,
    pub album_title: String,
    pub artist_name: String,
    pub track_count: i64,
    pub genres: Option<String>,
    pub min_price: f64,
    pub max_price: f64,
    pub avg_price: f64,
}

#[Object]
impl AlbumDetails {
    async fn album_id(&self) -> i32 {
        self.album_id
    }

    async fn album_title(&self) -> &String {
        &self.album_title
    }

    async fn artist_name(&self) -> &String {
        &self.artist_name
    }

    async fn track_count(&self) -> i64 {
        self.track_count
    }

    async fn genres(&self) -> &Option<String> {
        &self.genres
    }

    async fn min_price(&self) -> f64 {
        self.min_price
    }

    async fn max_price(&self) -> f64 {
        self.max_price
    }

    async fn avg_price(&self) -> f64 {
        self.avg_price
    }
}