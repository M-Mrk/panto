use anyhow::Result;
use evdev::{
    AbsInfo, AbsoluteAxisCode, AttributeSet, KeyCode, PropType, UinputAbsSetup,
    uinput::VirtualDevice,
};

use crate::bridge::InputDevice;

pub struct Device {
    virt_dev: Option<VirtualDevice>,
}

impl InputDevice for Device {
    fn new() -> Self {
        Self { virt_dev: None }
    }

    fn init(&mut self) -> anyhow::Result<()> {
        let virt_dev = build_virtual_tablet()?;
        self.virt_dev = Some(virt_dev);

        Ok(())
    }

    fn send_input(&mut self, _data: crate::data::StylusDataPoint) -> anyhow::Result<()> {
        todo!()
    }

    fn stop(&mut self) -> anyhow::Result<()> {
        todo!()
    }
}

fn build_virtual_tablet() -> Result<VirtualDevice> {
    let mut keys = AttributeSet::<KeyCode>::new();
    keys.insert(KeyCode::BTN_TOOL_PEN);
    keys.insert(KeyCode::BTN_TOUCH);
    keys.insert(KeyCode::BTN_STYLUS);
    keys.insert(KeyCode::BTN_STYLUS2);

    let mut props = AttributeSet::<PropType>::new();
    props.insert(PropType::DIRECT);

    // flat -> deadzone
    // fuzz -> any value smaller than is ignored
    // resolution -> untis/mm
    let pressure_axis = UinputAbsSetup::new(
        AbsoluteAxisCode::ABS_PRESSURE,
        AbsInfo::new(0, 0, 1, 0, 0, 100),
    );
    let x_axis = UinputAbsSetup::new(AbsoluteAxisCode::ABS_X, AbsInfo::new(0, 0, 1, 0, 0, 100));
    let y_axis = UinputAbsSetup::new(AbsoluteAxisCode::ABS_Y, AbsInfo::new(0, 0, 1, 0, 0, 100));
    // TODO: implement actual values for axis setups above

    let virt_dev = VirtualDevice::builder()?
        .name("Styltran virtual graphic tablet")
        .with_keys(&keys)?
        .with_properties(&props)?
        .with_absolute_axis(&pressure_axis)?
        .with_absolute_axis(&x_axis)?
        .with_absolute_axis(&y_axis)?
        .build()?;

    Ok(virt_dev)
}
