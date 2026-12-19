use anyhow::Result;
use axum::{
    Router,
    extract::{
        State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::IntoResponse,
    routing::get,
};
use tokio::sync::mpsc;
use tower_http::services::{ServeDir, ServeFile};

mod data;
use data::StylusDataPoint;

use crate::bridge::input::{BridgeMessage, bridge_task};

mod bridge;

async fn inner_main() -> Result<()> {
    let (bridge_tx, bridge_rx) = mpsc::channel::<BridgeMessage>(32);
    let mut bridge_handle =
        tokio::task::spawn_blocking(move || -> Result<()> { bridge_task(bridge_rx) });

    let spa_service =
        ServeDir::new("../ui/build").not_found_service(ServeFile::new("../ui/build/index.html"));

    let app = Router::new()
        .route("/api/stylus", get(stylus_ws_upgrader))
        .fallback_service(spa_service)
        .with_state(bridge_tx.clone());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("Listening on http://localhost:3000");
    let server_handle = axum::serve(listener, app);

    tokio::select! {
        res = &mut bridge_handle => {
            res??;
        }
        res = server_handle => {
            bridge_tx.send(BridgeMessage::Shutdown).await?;
            bridge_handle.abort();
            res?;
        }
    };
    Ok(())
}

#[tokio::main]
async fn main() {
    if let Err(err) = inner_main().await {
        eprintln!("Main exited with an error:\n{}", err)
    }
}

async fn stylus_ws_upgrader(
    ws: WebSocketUpgrade,
    State(bridge_tx): State<mpsc::Sender<BridgeMessage>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| stylus_ws_handler(socket, bridge_tx))
}

async fn stylus_ws_handler(mut socket: WebSocket, bridge_tx: mpsc::Sender<BridgeMessage>) {
    println!("Created web socket!");
    while let Some(Ok(msg)) = socket.recv().await {
        if let Err(e) = inner_stylus_ws_handler(msg, bridge_tx.clone()).await {
            eprintln!("Web Socket message errored: {}", e);
        }
    }
    println!("Socket closed!");
}

async fn inner_stylus_ws_handler(
    msg: Message,
    bridge_tx: mpsc::Sender<BridgeMessage>,
) -> Result<()> {
    let text = msg.to_text()?;
    let point: StylusDataPoint = serde_json::from_str(text)?;
    println!("Received message! time: {}", point.time_stamp);
    bridge_tx.send(BridgeMessage::Data(point)).await?;
    Ok(())
}
