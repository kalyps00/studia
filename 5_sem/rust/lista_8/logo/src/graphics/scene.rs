use std::collections::BTreeMap;

use crate::graphics::turtle::{Point, Turtle};

#[derive(Debug, Clone, PartialEq)]
pub enum DrawCmd {
    Line {
        from: Point,
        to: Point,
        stroke: String,
    },
    Label {
        text: String,
        pos: Point,
        heading_deg: f64,
        font_size: f64,
        font_family: String,
        fill: String,
        scale: (f64, f64),
    },
}

#[derive(Debug)]
pub struct Scene {
    pub turtles: BTreeMap<usize, Turtle>,
    pub active_turtle: usize,
    pub commands: Vec<DrawCmd>,
    pub window_mode: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene {
    pub fn new() -> Self {
        Self {
            turtles: BTreeMap::from([(1, Turtle::default())]),
            active_turtle: 1,
            commands: Vec::new(),
            window_mode: false,
        }
    }

    pub fn active_turtle(&self) -> &Turtle {
        &self.turtles[&self.active_turtle]
    }

    fn active_turtle_mut(&mut self) -> &mut Turtle {
        self.turtles.entry(self.active_turtle).or_default()
    }

    pub fn turtle(&self, id: usize) -> Option<&Turtle> {
        self.turtles.get(&id)
    }

    pub fn set_turtle(&mut self, id: usize) {
        self.active_turtle = id;
        self.turtles.entry(id).or_default();
    }

    pub fn clear(&mut self) {
        self.turtles.clear();
        self.turtles.insert(1, Turtle::default());
        self.active_turtle = 1;
        self.commands.clear();
    }

    pub fn set_window_mode(&mut self, enabled: bool) {
        self.window_mode = enabled;
    }

    pub fn set_pen_down(&mut self, pen_down: bool) {
        self.active_turtle_mut().pen_down = pen_down;
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.active_turtle_mut().visible = visible;
    }

    pub fn forward(&mut self, distance: f64) {
        let turtle = self.active_turtle_mut();
        let from = turtle.pos;
        let to = turtle.step_pos(distance);
        turtle.pos = to;
        let line = turtle.pen_down.then(|| DrawCmd::Line {
            from,
            to,
            stroke: turtle.pen_color.clone(),
        });
        if let Some(cmd) = line {
            self.commands.push(cmd);
        }
    }

    pub fn back(&mut self, distance: f64) {
        self.forward(-distance);
    }

    pub fn turn_right(&mut self, angle_deg: f64) {
        let turtle = self.active_turtle_mut();
        turtle.heading_deg = turtle.rotated_heading(angle_deg);
    }

    pub fn turn_left(&mut self, angle_deg: f64) {
        self.turn_right(-angle_deg);
    }

    pub fn set_color(&mut self, color: String) {
        self.active_turtle_mut().pen_color = color;
    }

    pub fn set_label_height(&mut self, height: f64) {
        self.active_turtle_mut().label_height = height;
    }

    pub fn label(&mut self, text: String) {
        let turtle = self.active_turtle();
        self.commands.push(DrawCmd::Label {
            text,
            pos: turtle.pos,
            heading_deg: turtle.heading_deg,
            font_size: turtle.label_height,
            font_family: turtle.label_font.clone(),
            fill: turtle.pen_color.clone(),
            scale: turtle.scale,
        });
    }
}
