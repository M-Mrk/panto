use anyhow::{Ok, Result};
use tokio::sync::mpsc::Receiver;

use crate::{bridge::InputDevice, data::StylusDataPoint};

use super::platform;

pub enum BridgeMessage {
    Data(StylusDataPoint),
    Shutdown,
}

pub fn bridge_task(mut rx: Receiver<BridgeMessage>) -> Result<()> {
    let mut device = platform::Device::new();
    while let Some(msg) = rx.blocking_recv() {
        match msg {
            BridgeMessage::Shutdown => break,
            BridgeMessage::Data(data_point) => handle_data_point(data_point)?,
        };
    }
    println!("Stopping bridge task");
    Ok(())
}

fn handle_data_point(data_point: StylusDataPoint) -> Result<()> {
    dbg!(data_point);
    Ok(())
}
