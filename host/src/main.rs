use anyhow::Result;
use axum::{
    Router,
    extract::{
        WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::IntoResponse,
    routing::get,
};
use serde::{Deserialize, Serialize};
use tower_http::services::{ServeDir, ServeFile};

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct StlyusDataPoint {
    pointer_type: String,
    normalized_x: f64,
    normalized_y: f64,
    pressure: f64,
    time_stamp: f64,
}

#[tokio::main]
async fn main() {
    let spa_service =
        ServeDir::new("../ui/build").not_found_service(ServeFile::new("../ui/build/index.html"));

    let app = Router::new()
        .route("/api/stylus", get(stylus_ws_upgrader))
        .fallback_service(spa_service);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("Listening on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn stylus_ws_upgrader(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(stylus_ws_handler)
}

async fn stylus_ws_handler(mut socket: WebSocket) {
    println!("Created web socket!");
    while let Some(Ok(msg)) = socket.recv().await {
        if let Err(e) = inner_stylus_ws_handler(msg) {
            eprintln!("Web Socket message errored: {}", e);
        }
    }
    println!("Socket closed!");
}

fn inner_stylus_ws_handler(msg: Message) -> Result<()> {
    println!("Received message!");
    let text = msg.to_text()?;
    let point: StlyusDataPoint = serde_json::from_str(text)?;
    dbg!(point);
    Ok(())
}
