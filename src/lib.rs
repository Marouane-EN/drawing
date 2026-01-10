use rand::Rng;
use raster::{Color, Image};
use std::sync::Mutex;

// for no duplicate colors
static USED_COLORS: Mutex<Vec<Color>> = Mutex::new(Vec::new()); //protect access to used colors

/* Traits */
pub trait Drawable {
    fn draw(&self, image: &mut raster::Image);

    fn color() -> Color {
        let mut rng = rand::thread_rng();

        loop {
            let r = rng.gen_range(0..=255);
            let g = rng.gen_range(0..=255);
            let b = rng.gen_range(0..=255);

            let c = Color { r, g, b, a: 255 };

            let mut used = USED_COLORS.lock().unwrap(); // accès protégé
            if !used.iter().any(|col| col.r == c.r && col.g == c.g && col.b == c.b) {
                used.push(c.clone());
                return c;
            }
        }
    }
}

pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

/* Implementations */
/********************* Point ********************/
#[derive(Clone, Debug)]
pub struct Point(
    pub i32,
    pub i32
); // point (x, y)

impl Point {
    // create a new point
    pub fn new(a: i32, b: i32) -> Self {
        Self(a, b)
    }

    // create a random point in a given width and height
    pub fn random(width: i32, height: i32) -> Self {

        let mut rng = rand::thread_rng();
        let x = rng.gen_range(0..width);
        let y = rng.gen_range(0..height);

        Self(x, y)
    }
}

impl Drawable for Point {

    fn draw(&self, image: &mut Image) {

        let color = Self::color();

        if self.0 >= 0 && self.0 < image.width && self.1 >= 0 && self.1 < image.height {

            image.display(self.0, self.1, color);

        }

    }
}