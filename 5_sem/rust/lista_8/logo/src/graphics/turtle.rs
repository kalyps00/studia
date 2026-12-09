#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const ORIGIN: Self = Self { x: 0.0, y: 0.0 };
}

#[derive(Debug, Clone, PartialEq)]
pub struct Turtle {
    pub pos: Point,
    pub heading_deg: f64,
    pub pen_down: bool,
    pub visible: bool,
    pub pen_color: String,
    pub label_height: f64,
    pub label_font: String,
    pub scale: (f64, f64),
}

impl Default for Turtle {
    fn default() -> Self {
        Self {
            pos: Point::ORIGIN,
            heading_deg: 0.0,
            pen_down: true,
            visible: true,
            pen_color: "black".into(),
            label_height: 20.0,
            label_font: "sans-serif".into(),
            scale: (1.0, 1.0),
        }
    }
}

impl Turtle {
    pub fn step_pos(&self, distance: f64) -> Point {
        let rad = self.heading_deg.to_radians();
        Point {
            x: self.pos.x + distance * rad.sin(),
            y: self.pos.y + distance * rad.cos(),
        }
    }

    pub fn rotated_heading(&self, angle_deg: f64) -> f64 {
        (self.heading_deg + angle_deg).rem_euclid(360.0)
    }
}
