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
use axum_embed::ServeEmbed;
use rust_embed::RustEmbed;
use tokio::{signal, sync::mpsc};
use tracing::{debug, error, info};

mod logging;

mod data;
use data::StylusDataPoint;

use crate::{
    bridge::input::{BridgeMessage, bridge_task},
    data::UiMessage,
    logging::init_logging,
};

#[derive(RustEmbed, Clone)]
#[folder = "$CARGO_MANIFEST_DIR/../ui/build/"]
struct Frontend;

mod bridge;

async fn inner_main() -> Result<()> {
    let log_guard = init_logging();

    let (bridge_tx, bridge_rx) = mpsc::channel::<BridgeMessage>(32);
    let mut bridge_handle =
        tokio::task::spawn_blocking(move || -> Result<()> { bridge_task(bridge_rx) });

    let front_end = ServeEmbed::<Frontend>::new();
    let app = Router::new()
        .route("/api/stylus", get(stylus_ws_upgrader))
        .fallback_service(front_end)
        .with_state(bridge_tx.clone());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    info!("Listening on http://0.0.0.0:3000");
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
        _ = signal::ctrl_c() => {
            bridge_tx.send(BridgeMessage::Shutdown).await?;
            bridge_handle.abort();
        }
    };

    drop(log_guard);
    Ok(())
}

#[tokio::main]
async fn main() {
    if let Err(err) = inner_main().await {
        error!("Main exited with an error:\n{}", err)
    }
}

async fn stylus_ws_upgrader(
    ws: WebSocketUpgrade,
    State(bridge_tx): State<mpsc::Sender<BridgeMessage>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| stylus_ws_handler(socket, bridge_tx))
}

async fn stylus_ws_handler(mut socket: WebSocket, bridge_tx: mpsc::Sender<BridgeMessage>) {
    info!("Created web socket!");
    while let Some(Ok(msg)) = socket.recv().await {
        if let Err(e) = inner_stylus_ws_handler(msg, bridge_tx.clone()).await {
            error!("Web Socket message errored: {}", e);
        }
    }
    info!("Socket closed!");
}

async fn inner_stylus_ws_handler(
    msg: Message,
    bridge_tx: mpsc::Sender<BridgeMessage>,
) -> Result<()> {
    let text = msg.to_text()?;
    let parsed_msg: UiMessage = serde_json::from_str(text)?;
    match parsed_msg {
        UiMessage::StylusPoint(point) => {
            point.validate()?;
            debug!("Received stylus data point: {:?}", point);
            bridge_tx.send(BridgeMessage::Data(point)).await?;
        }
        UiMessage::InputArea(area) => {
            debug!("Received area information: {:?}", area);
            bridge_tx.send(BridgeMessage::Area(area)).await?;
        }
        UiMessage::Button(button_event) => {
            debug!("Received button event: {:?}", button_event);
            bridge_tx.send(BridgeMessage::Button(button_event)).await?;
        }
    }
    Ok(())
}
