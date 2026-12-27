use axum::{http::StatusCode, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicUsize, Ordering};
use tower_http::cors::CorsLayer;

/// The real prices are here, in the same order as in the app.
const PRICES: [u32; 6] = [1500, 3500, 1000, 2500, 9000, 1200];
const DELIVERY: u32 = 2000;

static LAST: AtomicUsize = AtomicUsize::new(0);

#[derive(Deserialize)]
struct Line {
    product: usize,
    quantity: u32,
}

#[derive(Serialize)]
struct Order {
    number: usize,
    items: u32,
    total: u32,
}

async fn order(Json(cart): Json<Vec<Line>>) -> Result<Json<Order>, StatusCode> {
    let mut items = 0;
    let mut total = DELIVERY;
    for line in &cart {
        let price = PRICES.get(line.product).ok_or(StatusCode::BAD_REQUEST)?;
        if !(1..=99).contains(&line.quantity) || cart.len() > PRICES.len() {
            return Err(StatusCode::BAD_REQUEST);
        }
        items += line.quantity;
        total += price * line.quantity;
    }
    if items == 0 {
        return Err(StatusCode::BAD_REQUEST);
    }
    let number = LAST.fetch_add(1, Ordering::Relaxed) + 1;
    println!("Order no. {number}: {items} items, {total} FC");
    Ok(Json(Order { number, items, total }))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/orders", post(order)).layer(CorsLayer::permissive());
    let door = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("The shop is open: http://localhost:3000");
    axum::serve(door, app).await.unwrap();
}
