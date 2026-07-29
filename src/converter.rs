use anyhow::Error;
use color_thief::Color;

pub fn rgb2hex(color: &Color) -> Result<String, Error> {
    Ok(format!("#{:02X}{:02X}{:02X}", color.r, color.g, color.b))
}
