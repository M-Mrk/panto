use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StylusDataPoint {
    pointer_type: String,
    normalized_x: f64,
    normalized_y: f64,
    pressure: f64,
    time_stamp: f64,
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
