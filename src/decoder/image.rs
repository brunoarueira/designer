use color_thief::{get_palette, Color, ColorFormat};

use std::path::Path;

fn color_format(color_type: image::ColorType) -> Option<ColorFormat> {
    match color_type {
        image::ColorType::Rgb8 => Some(ColorFormat::Rgb),
        image::ColorType::Rgba8 => Some(ColorFormat::Rgba),
        image::ColorType::Bgr8 => Some(ColorFormat::Bgr),
        image::ColorType::Bgra8 => Some(ColorFormat::Bgra),
        _ => None,
    }
}

#[derive(Debug)]
pub struct Image<'a> {
    path: &'a str,
}

impl<'a> Image<'a> {
    const DEFAULT_PALETTE_SIZE: u8 = 10;

    pub fn new(path: &'a str) -> Self {
        Image { path }
    }

    fn resolved_path(&self) -> &Path {
        Path::new(&self.path)
    }

    pub fn palette(&self, size: Option<u8>) -> Option<Vec<Color>> {
        let size = size.unwrap_or(Self::DEFAULT_PALETTE_SIZE);

        match image::open(self.resolved_path()) {
            Ok(image) => {
                let format = color_format(image.color());
                let bytes = match format {
                    Some(_) => image.into_bytes(),
                    None => image.to_rgba8().into_raw(),
                };
                let colors =
                    get_palette(&bytes, format.unwrap_or(ColorFormat::Rgba), 10, size).unwrap();

                Some(colors)
            }
            Err(error) => {
                match error {
                    image::ImageError::IoError(_error) => {
                        println!("Problem opening the file: {}", self.path);
                    }
                    _ => {
                        panic!("Unexpected error when opening the file: {}", self.path)
                    }
                }

                None
            }
        }
    }

    pub fn file_basename(&self) -> &str {
        self.resolved_path().file_stem().unwrap().to_str().unwrap()
    }

    pub fn dominant_color(&self, palette_size: Option<u8>) -> Color {
        self.palette(palette_size).unwrap()[0]
    }
}
