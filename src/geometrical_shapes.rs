use rand::Rng;
use raster::{ Color, Image };
use std::sync::Mutex;

// for no duplicate colors
static USED_COLORS: Mutex<Vec<Color>> = Mutex::new(Vec::new()); //protect access to used colors

/* Traits */
/// Trait for shapes that can be drawn on an image
pub trait Drawable {
    fn draw(&self, image: &mut raster::Image);

    /// Generate a unique random color that hasn't been used before
    /// Ensures no two shapes have the same color
    fn color() -> Color {
        let mut rng = rand::thread_rng();

        loop {
            let r = rng.gen_range(0..=255);
            let g = rng.gen_range(0..=255);
            let b = rng.gen_range(0..=255);

            let c = Color { r, g, b, a: 255 };

            // Thread-safe access to color history
            let mut used = USED_COLORS.lock().unwrap();
            if !used.iter().any(|col| col.r == c.r && col.g == c.g && col.b == c.b) {
                used.push(c.clone());
                return c;
            }
        }
    }
}

/// Trait for objects that can display pixels
pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

/* Implementations */
/********************* Point ********************/
/// A point in 2D space with x, y coordinates
#[derive(Clone, Debug)]
pub struct Point(pub i32, pub i32);

impl Point {
    /// Create a new point at the given coordinates
    pub fn new(a: i32, b: i32) -> Self {
        Self(a, b)
    }

    /// Generate a random point within the given dimensions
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

/// A line connecting two points
pub struct Line {
    a: Point,
    b: Point,
}

impl Line {
    /// Create a line between two given points
    //pub fn new(a: &Point, b: &Point) -> Line {
      //  Line { a: a.clone(), b: b.clone() }
    //}
    /// Generate a line with random endpoints within given dimensions
    pub fn random(w: i32, h: i32) -> Line {
        Line {
            a: Point::random(w, h),
            b: Point::random(w, h),
        }
    }
}

impl Drawable for Line {
    /// Draw the line using the DDA algorithm
    fn draw(&self, image: &mut raster::Image) {
        let color = Self::color();
        draw_line(self.a.0, self.a.1, self.b.0, self.b.1, image, color)
    }
}

/// A triangle with three vertices
pub struct Triangle {
    a: Point,
    b: Point,
    c: Point,
}
impl Triangle {
    /// Create a triangle from three points
    pub fn new(a: &Point, b: &Point, c: &Point) -> Triangle {
        Triangle { a: a.clone(), b: b.clone(), c: c.clone() }
    }
}
impl Drawable for Triangle {
    /// Draw the triangle by connecting all three vertices with lines
    fn draw(&self, image: &mut raster::Image) {
        let color = Self::color();
        // Draw three sides of the triangle
        draw_line(self.a.0, self.a.1, self.b.0, self.b.1, image, color.clone());
        draw_line(self.a.0, self.a.1, self.c.0, self.c.1, image, color.clone());
        draw_line(self.b.0, self.b.1, self.c.0, self.c.1, image, color);
    }
}

/// A rectangle defined by top-left and bottom-right corners
pub struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

impl Rectangle {
    /// Create a rectangle from top-left and bottom-right points
    pub fn new(a: &Point, b: &Point) -> Rectangle {
        Rectangle { top_left: a.clone(), bottom_right: b.clone() }
    }
}

impl Drawable for Rectangle {
    /// Draw the rectangle by connecting all four corners with lines
    fn draw(&self, image: &mut raster::Image) {
        let color = Self::color();
        // Calculate the other two corners
        let top_right = Point::new(self.bottom_right.0, self.top_left.1);
        let bottom_left = Point::new(self.top_left.0, self.bottom_right.1);

        // Draw the four sides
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

/********************* Circle ********************/
#[derive(Clone, Debug)]
pub struct Circle {
    pub center: Point,
    pub radius: i32,
    pub color: Color,
}

impl Circle {
    pub fn new(center: Point, radius: i32) -> Self {
        Self { center, radius, color: Self::color() }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        Self::new(
            Point::random(width, height),
            rng.gen_range(0..width.min(height) / 2),
        )
    }
}

impl Drawable for Circle {
    fn draw(&self, image: &mut Image) {
        let cx = self.center.0;
        let cy = self.center.1;
        let r = self.radius;
        let color = self.color.clone();

        // Using Bresenham's circle algorithm
        let mut x = 0;
        let mut y = r;
        let mut d = 3 - 2 * r;

        while y >= x {
            // Draw eight symmetric points
            if cx + x >= 0 && cx + x < image.width && cy + y >= 0 && cy + y < image.height {
                image.display(cx + x, cy + y, color.clone());
            }
            if cx + x >= 0 && cx + x < image.width && cy - y >= 0 && cy - y < image.height {
                image.display(cx + x, cy - y, color.clone());
            }
            if cx - x >= 0 && cx - x < image.width && cy + y >= 0 && cy + y < image.height {
                image.display(cx - x, cy + y, color.clone());
            }
            if cx - x >= 0 && cx - x < image.width && cy - y >= 0 && cy - y < image.height {
                image.display(cx - x, cy - y, color.clone());
            }
            if cx + y >= 0 && cx + y < image.width && cy + x >= 0 && cy + x < image.height {
                image.display(cx + y, cy + x, color.clone());
            }
            if cx + y >= 0 && cx + y < image.width && cy - x >= 0 && cy - x < image.height {
                image.display(cx + y, cy - x, color.clone());
            }
            if cx - y >= 0 && cx - y < image.width && cy + x >= 0 && cy + x < image.height {
                image.display(cx - y, cy + x, color.clone());
            }
            if cx - y >= 0 && cx - y < image.width && cy - x >= 0 && cy - x < image.height {
                image.display(cx - y, cy - x, color.clone());
            }

            if d <= 0 {
                d += 4 * x + 6;
            } else {
                d += 4 * (x - y) + 10;
                y -= 1;
            }
            x += 1;
        }
    }

}

/// Draw a line from (x0, y0) to (x1, y1) using the Digital Differential Analyzer (DDA) algorithm
/// This algorithm increments x and y by small amounts to approximate a straight line
fn draw_line(x0: i32, y0: i32, x1: i32, y1: i32, image: &mut impl Displayable, color: Color) {
    // Calculate the differences in coordinates
    let dx = x1 - x0;
    let dy = y1 - y0;
    
    // Determine the number of steps based on the longer dimension
    let steps = dx.abs().max(dy.abs());
    
    // Calculate the increment for each step
    let add_x = (dx as f32) / (steps as f32);
    let add_y = (dy as f32) / (steps as f32);

    // Plot points from start to end
    let mut x = x0 as f32;
    let mut y = y0 as f32;
    for _ in 0..=steps {
        image.display(x.round() as i32, y.round() as i32, color.clone());
        x += add_x;
        y += add_y;
    }
}
