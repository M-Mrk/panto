use crate::bridge::InputDevice;

pub struct Device {}

impl InputDevice for Device {
    fn new() -> Self {
        Self {}
    }

    fn init(&mut self) -> anyhow::Result<()> {
        todo!()
    }

    fn send_input(&mut self, data: crate::data::StylusDataPoint) -> anyhow::Result<()> {
        todo!()
    }

    fn stop(&mut self) -> anyhow::Result<()> {
        todo!()
    }
}
