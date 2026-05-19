use raylib::prelude::*;

#[derive(Debug, Clone)]
pub struct PixelMap {
    pixels: Vec<Color>,
    width: i32,
}

impl PixelMap {
    pub fn from_image(mut image: Image) -> Self {
        let (w, h) = (image.width(), image.height());
        let mut pixels = Vec::with_capacity((w * h) as usize);
        for y in 0..h {
            for x in 0..w {
                pixels.push(image.get_color(x, y));
            }
        }
        Self {
            pixels,
            width: w,
        }
    }

    pub fn get_color(&self, x: i32, y: i32) -> Color {
        self.pixels[(y * self.width + x) as usize]
    }
}

impl From<Image> for PixelMap {
    fn from(image: Image) -> Self {
        Self::from_image(image)
    }
}
