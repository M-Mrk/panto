use anyhow::{Ok, Result};
use evdev::{
    AbsInfo, AbsoluteAxisCode, AttributeSet, EventType, InputEvent, KeyCode, PropType,
    UinputAbsSetup, uinput::VirtualDevice,
};
use tracing::{error, warn};

use crate::{bridge::InputDevice, data::InputAreaData};

const SCALE: i32 = 1000;
pub struct Device {
    pub input_area: Option<InputAreaData>,
    virt_dev: Option<VirtualDevice>,
    initalised: bool,
}

// TODO: actually error handle here!
impl InputDevice for Device {
    fn new() -> Self {
        Self {
            input_area: None,
            virt_dev: None,
            initalised: false,
        }
    }

    fn init(&mut self) -> anyhow::Result<()> {
        if self.input_area.is_none() {
            warn!("Missing input area data for virtual device initalisation");
            return Ok(());
        }
        let virt_dev = build_virtual_tablet(self.input_area.clone().unwrap())?;
        self.virt_dev = Some(virt_dev);

        self.initalised = true;
        Ok(())
    }

    fn is_initliased(&self) -> bool {
        self.initalised
    }

    fn send_input(&mut self, data: crate::data::StylusDataPoint) -> anyhow::Result<()> {
        match &mut self.virt_dev {
            None => {
                warn!("Missing virtual device for sending input to OS");
                return Ok(());
            }
            Some(v) => {
                if self.input_area.is_none() {
                    error!(
                        "Tried to send stylus data to OS, but input area data was none? This shouldn't happen due to it being needed for initliasing the virtual device!"
                    );
                    return Ok(());
                }
                let area = self.input_area.clone().unwrap();

                let events = [
                    InputEvent::new(
                        EventType::ABSOLUTE.0,
                        AbsoluteAxisCode::ABS_X.0,
                        (area.pixel_width * data.normalized_x).round_ties_even() as i32,
                    ),
                    InputEvent::new(
                        EventType::ABSOLUTE.0,
                        AbsoluteAxisCode::ABS_Y.0,
                        (area.pixel_height * data.normalized_y).round_ties_even() as i32,
                    ),
                    InputEvent::new(
                        EventType::ABSOLUTE.0,
                        AbsoluteAxisCode::ABS_PRESSURE.0,
                        (data.pressure * SCALE as f64).round_ties_even() as i32,
                    ),
                ];
                v.emit(&events)?;
            }
        }

        Ok(())
    }

    fn stop(&mut self) -> anyhow::Result<()> {
        todo!()
    }
}

fn build_virtual_tablet(input_area: InputAreaData) -> Result<VirtualDevice> {
    let mut keys = AttributeSet::<KeyCode>::new();
    keys.insert(KeyCode::BTN_TOOL_PEN);
    keys.insert(KeyCode::BTN_TOUCH);
    keys.insert(KeyCode::BTN_STYLUS);
    keys.insert(KeyCode::BTN_STYLUS2);

    let mut props = AttributeSet::<PropType>::new();
    props.insert(PropType::DIRECT);

    // flat -> deadzone
    // fuzz -> any value smaller than is ignored
    // resolution -> untis/mm (for x and y)
    let pressure_axis = UinputAbsSetup::new(
        AbsoluteAxisCode::ABS_PRESSURE,
        AbsInfo::new(0, 0, SCALE, 0, 0, 1),
    );
    let x_axis = UinputAbsSetup::new(
        AbsoluteAxisCode::ABS_X,
        AbsInfo::new(
            0,
            0,
            input_area.pixel_width.round_ties_even() as i32,
            0,
            0,
            100,
        ),
    );
    let y_axis = UinputAbsSetup::new(
        AbsoluteAxisCode::ABS_Y,
        AbsInfo::new(
            0,
            0,
            input_area.pixel_height.round_ties_even() as i32,
            0,
            0,
            100,
        ),
    );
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
