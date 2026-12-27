use anyhow::{Ok, Result, bail};
use evdev::{
    AbsInfo, AbsoluteAxisCode, AttributeSet, EventType, InputEvent, KeyCode, PropType,
    UinputAbsSetup, uinput::VirtualDevice,
};
use tracing::{error, info, warn};

use crate::{
    bridge::InputDevice,
    data::{ButtonInteraction, ButtonKind, InputAreaData},
};

const SCALE: f64 = 1000.0;
pub struct Device {
    pub input_area: Option<InputAreaData>,
    virt_dev: Option<VirtualDevice>,
    initalised: bool,
}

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

    fn send_position_input(&mut self, data: crate::data::StylusDataPoint) -> anyhow::Result<()> {
        match &mut self.virt_dev {
            None => {
                bail!("Missing virtual device for sending input to OS")
            }
            Some(v) => {
                if self.input_area.is_none() {
                    error!(
                        "Tried to send stylus data to OS, but input area data was none? This shouldn't happen due to it being needed for initialising the virtual device!"
                    );
                    return Ok(());
                }
                let area = self.input_area.clone().unwrap();

                let events = [
                    InputEvent::new(
                        EventType::ABSOLUTE.0,
                        AbsoluteAxisCode::ABS_X.0,
                        (area.pixel_width * data.normalized_x * SCALE).round_ties_even() as i32,
                    ),
                    InputEvent::new(
                        EventType::ABSOLUTE.0,
                        AbsoluteAxisCode::ABS_Y.0,
                        (area.pixel_height * data.normalized_y * SCALE).round_ties_even() as i32,
                    ),
                    InputEvent::new(
                        EventType::ABSOLUTE.0,
                        AbsoluteAxisCode::ABS_PRESSURE.0,
                        (data.pressure * SCALE).round_ties_even() as i32,
                    ),
                    InputEvent::new(
                        EventType::ABSOLUTE.0,
                        AbsoluteAxisCode::ABS_TILT_X.0,
                        data.tilt_x,
                    ),
                    InputEvent::new(
                        EventType::ABSOLUTE.0,
                        AbsoluteAxisCode::ABS_TILT_Y.0,
                        data.tilt_y,
                    ),
                ];
                v.emit(&events)?;
            }
        }

        Ok(())
    }

    fn send_button_input(&mut self, data: crate::data::ButtonEvent) -> Result<()> {
        info!("linux.rs received event");
        match &mut self.virt_dev {
            None => {
                bail!("Missing virtual device for sending button input to OS");
            }
            Some(v) => {
                let key_code = match data.kind {
                    ButtonKind::Primary => KeyCode::BTN_TOUCH,
                    ButtonKind::Secondary => KeyCode::BTN_STYLUS,
                    ButtonKind::Aux => KeyCode::BTN_STYLUS2,
                    ButtonKind::Fourth => KeyCode::BTN_SIDE,
                    ButtonKind::Fifth => KeyCode::BTN_EXTRA,
                    ButtonKind::Eraser => KeyCode::BTN_TOOL_RUBBER,
                };
                let value = match data.interaction {
                    ButtonInteraction::Down => 1,
                    ButtonInteraction::Up => 0,
                };

                let event = InputEvent::new(EventType::KEY.0, key_code.0, value);
                v.emit(&[event])?;
            }
        }
        Ok(())
    }

    fn stop(&mut self) -> anyhow::Result<()> {
        if self.virt_dev.is_none() {
            return Ok(());
        }
        self.virt_dev = None;
        Ok(())
    }
}

fn build_virtual_tablet(input_area: InputAreaData) -> Result<VirtualDevice> {
    let mut keys = AttributeSet::<KeyCode>::new();
    keys.insert(KeyCode::BTN_TOUCH);
    keys.insert(KeyCode::BTN_STYLUS);
    keys.insert(KeyCode::BTN_STYLUS2);
    keys.insert(KeyCode::BTN_TOOL_RUBBER);

    let mut props = AttributeSet::<PropType>::new();
    props.insert(PropType::DIRECT);

    let scaled_max_x: i32 = (input_area.pixel_width * SCALE).round_ties_even() as i32;
    let scaled_max_y: i32 = (input_area.pixel_height * SCALE).round_ties_even() as i32;

    // flat -> dead zone
    // fuzz -> any value smaller than is ignored
    // resolution -> units/mm (for x and y)
    let pressure_axis = UinputAbsSetup::new(
        AbsoluteAxisCode::ABS_PRESSURE,
        AbsInfo::new(0, 0, SCALE as i32, 0, 0, 1),
    );
    let x_axis = UinputAbsSetup::new(
        AbsoluteAxisCode::ABS_X,
        AbsInfo::new(0, 0, scaled_max_x, 0, 0, 100),
    );
    let y_axis = UinputAbsSetup::new(
        AbsoluteAxisCode::ABS_Y,
        AbsInfo::new(0, 0, scaled_max_y, 0, 0, 100),
    );
    let tilt_x_axis = UinputAbsSetup::new(
        AbsoluteAxisCode::ABS_TILT_X,
        AbsInfo::new(0, -90, 90, 0, 0, 1),
    );
    let tilt_y_axis = UinputAbsSetup::new(
        AbsoluteAxisCode::ABS_TILT_Y,
        AbsInfo::new(0, -90, 90, 0, 0, 1),
    );

    let virt_dev = VirtualDevice::builder()?
        .name("panto virtual graphic tablet")
        .with_keys(&keys)?
        .with_properties(&props)?
        .with_absolute_axis(&pressure_axis)?
        .with_absolute_axis(&x_axis)?
        .with_absolute_axis(&y_axis)?
        .with_absolute_axis(&tilt_x_axis)?
        .with_absolute_axis(&tilt_y_axis)?
        .build()?;

    Ok(virt_dev)
}

impl Drop for Device {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
