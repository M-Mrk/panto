use anyhow::{Ok, Result};
use tokio::sync::mpsc::Receiver;
use tracing::{error, info, warn};

use crate::{
    bridge::InputDevice,
    data::{ButtonEvent, InputAreaData, StylusDataPoint},
};

use super::platform;

pub enum BridgeMessage {
    Data(StylusDataPoint),
    Area(InputAreaData),
    Button(ButtonEvent),
    Shutdown,
}

pub fn bridge_task(rx: Receiver<BridgeMessage>) -> Result<()> {
    info!("Starting bridge task");
    let mut device = platform::Device::new();
    let res = inner_bridge_task(rx, &mut device);

    if let Err(err) = &res {
        error!("Bridge task encountered error: {}", err);
    }
    res?;

    info!("Stopping bridge task");
    device.stop()?;
    Ok(())
}

fn inner_bridge_task(mut rx: Receiver<BridgeMessage>, device: &mut platform::Device) -> Result<()> {
    while let Some(msg) = rx.blocking_recv() {
        if cfg!(feature = "disable-input") {
            continue;
        }

        match msg {
            BridgeMessage::Shutdown => break,
            BridgeMessage::Data(data_point) => handle_data_point(device, data_point)?,
            BridgeMessage::Area(area) => handle_area_data(device, area)?,
            BridgeMessage::Button(button_event) => handle_button_event(device, button_event)?,
        };
    }
    Ok(())
}

fn handle_data_point(device: &mut platform::Device, mut data_point: StylusDataPoint) -> Result<()> {
    if !device.is_initliased() {
        warn!("Virtual Device not initalised!");
        return Ok(());
    }

    // Shim for getting touch to also draw
    if data_point.pointer_type == "touch" {
        data_point.pressure = 0.5;
    }

    if let Err(err) = device.send_position_input(data_point) {
        error!("{:?}", err);
        device.stop()?;
    }
    Ok(())
}

fn handle_area_data(device: &mut platform::Device, area: InputAreaData) -> Result<()> {
    device.input_area = Some(area);
    device.init()?;
    info!("Virtual Device is initalised");
    Ok(())
}

fn handle_button_event(device: &mut platform::Device, button_event: ButtonEvent) -> Result<()> {
    if let Err(err) = device.send_button_input(button_event) {
        error!("{:?}", err);
        device.stop()?;
    }
    Ok(())
}
