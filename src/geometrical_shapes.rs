use rand::Rng;
use raster::{ Color, Image };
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
pub struct Point(pub i32, pub i32); // point (x, y)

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

pub struct Line {
    pub a: Point,
    pub b: Point,
}

impl Line {
    pub fn new(a: &Point, b: &Point) -> Line {
        Line { a: a.clone(), b: b.clone() }
    }
    pub fn random(w: i32, h: i32) -> Line {
        Line {
            a: Point::random(w, h),
            b: Point::random(w, h),
        }
    }
}

impl Drawable for Line {
    fn draw(&self, image: &mut raster::Image) {
        let color = Self::color();
        draw_line(self.a.0, self.a.1, self.b.0, self.b.1, image, color)
    }
}

pub struct Triangle {
    a: Point,
    b: Point,
    c: Point,
}
impl Triangle {
    pub fn new(a: &Point, b: &Point, c: &Point) -> Triangle {
        Triangle { a: a.clone(), b: b.clone(), c: c.clone() }
    }
}
impl Drawable for Triangle {
    fn draw(&self, image: &mut raster::Image) {
        let color = Self::color();
        draw_line(self.a.0, self.a.1, self.b.0, self.b.1, image, color.clone());
        draw_line(self.a.0, self.a.1, self.c.0, self.c.1, image, color.clone());
        draw_line(self.b.0, self.b.1, self.c.0, self.c.1, image, color);
    }
}

pub struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

impl Rectangle {
    pub fn new(a: &Point, b: &Point) -> Rectangle {
        Rectangle { top_left: a.clone(), bottom_right: b.clone() }
    }
}

impl Drawable for Rectangle {
    fn draw(&self, image: &mut raster::Image) {
        let color = Self::color();
        let top_right = Point::new(self.bottom_right.0, self.top_left.1);
        let bottom_left = Point::new(self.top_left.0, self.bottom_right.1);

        draw_line(self.top_left.0, self.top_left.1, top_right.0, top_right.1, image, color.clone());
        draw_line(
            self.top_left.0,
            self.top_left.1,
            bottom_left.0,
            bottom_left.1,
            image,
            color.clone()
        );
        draw_line(
            self.bottom_right.0,
            self.bottom_right.1,
            bottom_left.0,
            bottom_left.1,
            image,
            color.clone()
        );
        draw_line(self.bottom_right.0, self.bottom_right.1, top_right.0, top_right.1, image, color);
    }
}

fn draw_line(x0: i32, y0: i32, x1: i32, y1: i32, image: &mut impl Displayable, color: Color) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let steps = dx.abs().max(dy.abs());
    let add_x = (dx as f32) / (steps as f32);
    let add_y = (dy as f32) / (steps as f32);

    let mut x = x0 as f32;
    let mut y = y0 as f32;
    for _ in 0..=steps {
        image.display(x.round() as i32, y.round() as i32, color.clone());
        x += add_x;
        y += add_y;
    }
}
