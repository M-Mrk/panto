use crate::{StylusDataPoint, data::ButtonEvent};
use anyhow::Result;

pub trait InputDevice {
    fn new() -> Self;
    fn init(&mut self) -> Result<()>;
    fn is_initliased(&self) -> bool;
    fn send_position_input(&mut self, data: StylusDataPoint) -> Result<()>;
    fn send_button_input(&mut self, data: ButtonEvent) -> Result<()>;
    fn stop(&mut self) -> Result<()>;
}
pub mod input;

#[cfg(target_os = "linux")]
mod linux;
use linux as platform;
