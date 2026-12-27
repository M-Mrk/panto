use anyhow::{Result, bail};
use serde::Deserialize;

#[derive(Deserialize, Debug)]
#[serde(tag = "kind", content = "data")]
pub enum UiMessage {
    #[serde(rename = "stylus_point")]
    StylusPoint(StylusDataPoint),

    #[serde(rename = "input_area")]
    InputArea(InputAreaData),

    #[serde(rename = "button")]
    Button(ButtonEvent),
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StylusDataPoint {
    pub pointer_type: String,
    pub normalized_x: f64,
    pub normalized_y: f64,
    pub pressure: f64,
    pub tilt_x: i32,
    pub tilt_y: i32,
    pub time_stamp: f64,
}

impl StylusDataPoint {
    pub fn validate(&self) -> Result<()> {
        if !(0.0..=1.0).contains(&self.normalized_x) {
            bail!(
                "normalized_x value is not between 0 and 1: {}",
                self.normalized_x
            )
        }

        if !(0.0..=1.0).contains(&self.normalized_y) {
            bail!(
                "normalized_y value is not between 0 and 1: {}",
                self.normalized_y
            )
        }

        if !(0.0..=1.0).contains(&self.pressure) {
            bail!("pressure value is not between 0 and 1: {}", self.pressure)
        }

        Ok(())
    }
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct InputAreaData {
    pub pixel_width: f64,
    pub pixel_height: f64,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub enum ButtonKind {
    Primary,
    Secondary,
    Aux,
    Fourth,
    Fifth,
    Eraser,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub enum ButtonInteraction {
    Down,
    Up,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ButtonEvent {
    pub kind: ButtonKind,
    pub interaction: ButtonInteraction,
}
