# Drawing

A Rust library for generating and drawing geometric shapes on images. This project provides a framework for creating visual compositions with various geometric primitives including points, lines, rectangles, triangles, and more.

## Features

- **Geometric Shapes**: Support for drawing Points, Lines, Rectangles, Triangles, and Circles
- **Random Generation**: Shapes can be randomly generated within specified dimensions
- **Unique Color Assignment**: Automatic color management to ensure each shape gets a unique color
- **Image Output**: Save generated compositions as PNG files
- **Extensible Design**: Traits for custom shape implementations

## Project Structure

```
src/
├── main.rs                  # Entry point with example usage
└── geometrical_shapes.rs    # Shape definitions and drawing logic
```

## Dependencies

- **raster** (0.2.0) - Image manipulation and rendering
- **rand** (0.8.5) - Random number generation for shape placement and colors

## Usage

### Basic Example

```rust
use drawing::geometrical_shapes as gs;
use drawing::geometrical_shapes::{Drawable, Displayable};

let mut image = Image::blank(1000, 1000);

// Draw a random line
gs::Line::random(image.width, image.height).draw(&mut image);

// Draw a rectangle
let rectangle = gs::Rectangle::new(
    &gs::Point::new(150, 300),
    &gs::Point::new(50, 60)
);
rectangle.draw(&mut image);

// Draw a triangle
let triangle = gs::Triangle::new(
    &gs::Point::new(500, 500),
    &gs::Point::new(250, 700),
    &gs::Point::new(700, 800),
);
triangle.draw(&mut image);

// Save the image
raster::save(&image, "image.png").unwrap();
```

## Core Traits

### `Drawable`
Defines how geometric shapes are rendered onto an image. Includes automatic color generation to ensure unique colors for each shape.

### `Displayable`
Defines how individual pixels are displayed on the image canvas.

## Building and Running

```bash
# Build the project
cargo build

# Run the example
cargo run

# Run in release mode for optimized performance
cargo run --release
```

The default example generates a 1000x1000 PNG image with various geometric shapes and saves it as `image.png`.

## Color Management

The library uses a thread-safe mutex to track used colors and automatically generates unique RGB colors for each shape to avoid duplication.

## License

This project is licensed under the MIT License - see the LICENSE file for details.

```
MIT License

Copyright (c) 2026

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Contributing

Contributions are welcome! Feel free to submit issues or pull requests.

