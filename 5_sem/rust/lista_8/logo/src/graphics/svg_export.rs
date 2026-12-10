use svg::Document;
use svg::node::element::{Line, Polygon, Rectangle, Text};

use crate::graphics::scene::{DrawCmd, Scene};
use crate::graphics::turtle::Turtle;

#[derive(Debug, Clone, Copy)]
pub struct SvgConfig {
    pub width: f64,
    pub height: f64,
}

impl Default for SvgConfig {
    fn default() -> Self {
        Self {
            width: 500.0,
            height: 500.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Bounds {
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
}

impl Bounds {
    fn from_config(config: &SvgConfig) -> Self {
        Self {
            min_x: -config.width / 2.0,
            min_y: -config.height / 2.0,
            max_x: config.width / 2.0,
            max_y: config.height / 2.0,
        }
    }

    fn include_point(self, x: f64, y: f64, pad: f64) -> Self {
        Self {
            min_x: self.min_x.min(x - pad),
            min_y: self.min_y.min(y - pad),
            max_x: self.max_x.max(x + pad),
            max_y: self.max_y.max(y + pad),
        }
    }

    fn width(self) -> f64 {
        self.max_x - self.min_x
    }

    fn height(self) -> f64 {
        self.max_y - self.min_y
    }
}

fn compute_bounds(scene: &Scene, config: &SvgConfig) -> Bounds {
    let base = Bounds::from_config(config);
    if !scene.window_mode {
        return base;
    }

    let bounds = scene.commands.iter().fold(base, |acc, cmd| match cmd {
        DrawCmd::Line { from, to, .. } => acc
            .include_point(from.x, -from.y, 20.0)
            .include_point(to.x, -to.y, 20.0),
        DrawCmd::Label {
            text,
            pos,
            font_size,
            ..
        } => {
            let approx_extent = (text.chars().count().max(1) as f64) * font_size * 0.65;
            let pad = approx_extent.max(*font_size) + 20.0;
            acc.include_point(pos.x, -pos.y, pad)
        }
    });

    scene
        .turtles
        .values()
        .filter(|turtle| turtle.visible)
        .fold(bounds, |acc, turtle| {
            acc.include_point(turtle.pos.x, -turtle.pos.y, 20.0)
        })
}

fn render_turtle_marker(turtle: &Turtle) -> Polygon {
    let transform = format!(
        "translate({}, {}) rotate({})",
        turtle.pos.x, -turtle.pos.y, turtle.heading_deg
    );
    Polygon::new()
        .set("points", "0,-10 6,6 -6,6")
        .set("fill", "none")
        .set("stroke", "forestgreen")
        .set("stroke-width", 1.5)
        .set("transform", transform)
}

pub fn to_document(scene: &Scene, config: &SvgConfig) -> Document {
    let bounds = compute_bounds(scene, config);
    let vb_w = bounds.width();
    let vb_h = bounds.height();

    let background = Rectangle::new()
        .set("x", bounds.min_x)
        .set("y", bounds.min_y)
        .set("width", vb_w)
        .set("height", vb_h)
        .set("fill", "white");

    let doc = Document::new()
        .set("width", config.width)
        .set("height", config.height)
        .set("viewBox", (bounds.min_x, bounds.min_y, vb_w, vb_h))
        .add(background);

    let doc = scene.commands.iter().fold(doc, |doc, cmd| match cmd {
        DrawCmd::Line { from, to, stroke } => {
            let line = Line::new()
                .set("x1", from.x)
                .set("y1", -from.y)
                .set("x2", to.x)
                .set("y2", -to.y)
                .set("stroke", stroke.as_str())
                .set("stroke-width", 1.5)
                .set("stroke-linecap", "round");
            doc.add(line)
        }
        DrawCmd::Label {
            text,
            pos,
            heading_deg,
            font_size,
            fill,
        } => {
            let transform = format!(
                "translate({}, {}) rotate({})",
                pos.x,
                -pos.y,
                heading_deg - 90.0
            );
            let label_el = Text::new(text.as_str())
                .set("transform", transform)
                .set("font-size", *font_size)
                .set("font-family", "sans-serif")
                .set("fill", fill.as_str());
            doc.add(label_el)
        }
    });

    scene
        .turtles
        .values()
        .filter(|turtle| turtle.visible)
        .fold(doc, |doc, turtle| doc.add(render_turtle_marker(turtle)))
}
