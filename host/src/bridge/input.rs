use anyhow::{Ok, Result};
use tokio::sync::mpsc::Receiver;
use tracing::{info, warn};

use crate::{
    bridge::InputDevice,
    data::{InputAreaData, StylusDataPoint},
};

use super::platform;

pub enum BridgeMessage {
    Data(StylusDataPoint),
    Area(InputAreaData),
    Shutdown,
}

pub fn bridge_task(mut rx: Receiver<BridgeMessage>) -> Result<()> {
    info!("Starting bridge task");
    let mut device = platform::Device::new();
    while let Some(msg) = rx.blocking_recv() {
        match msg {
            BridgeMessage::Shutdown => break,
            BridgeMessage::Data(data_point) => handle_data_point(&mut device, data_point)?,
            BridgeMessage::Area(area) => handle_area_data(&mut device, area)?,
        };
    }
    info!("Stopping bridge task");
    device.stop()?;
    Ok(())
}

fn handle_data_point(device: &mut platform::Device, data_point: StylusDataPoint) -> Result<()> {
    if !device.is_initliased() {
        warn!("Virtual Device not initalised!");
        return Ok(());
    }
    device.send_input(data_point)?;
    Ok(())
}

fn handle_area_data(device: &mut platform::Device, area: InputAreaData) -> Result<()> {
    device.input_area = Some(area);
    device.init()?;
    info!("Virtual Device is initalised");
    Ok(())
}
