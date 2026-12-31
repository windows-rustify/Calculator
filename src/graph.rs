//! Bounded plot geometry, independent of the Windows renderer.
use crate::expression::{evaluate, Angle};

pub const MAX_FUNCTIONS: usize = 6;
const SAMPLES: usize = 180;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub a: Point,
    pub b: Point,
}
#[derive(Clone, Debug)]
pub struct Graph {
    pub expressions: Vec<String>,
    pub scale: f64,
    pub center: Point,
    pub cursor: Option<Point>,
}
impl Default for Graph {
    fn default() -> Self {
        Self {
            expressions: vec![String::new()],
            scale: 40.0,
            center: Point { x: 0.0, y: 0.0 },
            cursor: None,
        }
    }
}
impl Graph {
    pub fn add(&mut self) {
        if self.expressions.len() < MAX_FUNCTIONS {
            self.expressions.push(String::new());
        }
    }
    pub fn remove(&mut self, index: usize) {
        if index < self.expressions.len() {
            self.expressions.remove(index);
        }
        if self.expressions.is_empty() {
            self.expressions.push(String::new());
        }
    }
    pub fn edit(&mut self, index: usize, text: &str) {
        if let Some(expr) = self.expressions.get_mut(index) {
            *expr = crate::model::bounded_text(text, 512);
        }
    }
    pub fn zoom(&mut self, factor: f64) {
        if factor.is_finite() && factor > 0.0 {
            self.scale = (self.scale * factor).clamp(5.0, 1000.0);
        }
    }
    pub fn pan(&mut self, dx: f64, dy: f64) {
        if dx.is_finite() && dy.is_finite() {
            self.center.x = (self.center.x + dx).clamp(-100_000.0, 100_000.0);
            self.center.y = (self.center.y + dy).clamp(-100_000.0, 100_000.0);
        }
    }
    pub fn reset(&mut self) {
        self.scale = 40.0;
        self.center = Point { x: 0.0, y: 0.0 };
        self.cursor = None;
    }
    pub fn origin(&self, width: f64, height: f64) -> Point {
        Point { x: width / 2.0 + self.center.x, y: height / 2.0 + self.center.y }
    }
    pub fn world_point(&self, p: Point, width: f64, height: f64) -> Point {
        let origin = self.origin(width, height);
        Point { x: (p.x - origin.x) / self.scale, y: (origin.y - p.y) / self.scale }
    }
    pub fn segments(&self, expression: &str, width: f64, height: f64) -> Vec<Segment> {
        if expression.trim().is_empty() || !width.is_finite() || !height.is_finite()
            || width <= 0.0 || height <= 0.0
        {
            return Vec::new();
        }
        let origin = self.origin(width, height);
        let mut previous: Option<Point> = None;
        let mut result = Vec::with_capacity(SAMPLES);
        for i in 0..=SAMPLES {
            let px = width * i as f64 / SAMPLES as f64;
            let x = (px - origin.x) / self.scale;
            let current = evaluate(expression, x, Angle::Radians).ok().and_then(|y| {
                let py = origin.y - y * self.scale;
                (py.is_finite() && py >= 0.0 && py <= height).then_some(Point { x: px, y: py })
            });
            if let (Some(a), Some(b)) = (previous, current) {
                // Never draw tall discontinuities or off-plot coordinates.
                if (a.y - b.y).abs() < height * 0.65 {
                    result.push(Segment { a, b });
                }
            }
            previous = current;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graph_geometry_is_bounded() {
        let graph = Graph::default();
        let lines = graph.segments("sin(x)", 400.0, 320.0);
        assert!(!lines.is_empty());
        assert!(lines.len() <= SAMPLES);
        for line in lines {
            for p in [line.a, line.b] {
                assert!((0.0..=400.0).contains(&p.x));
                assert!((0.0..=320.0).contains(&p.y));
            }
        }
        assert!(graph.segments("1/0", 400.0, 320.0).is_empty());
        assert!(graph.segments("x", f64::NAN, 320.0).is_empty());
    }

    #[test]
    fn graph_limits_and_coordinate_mapping() {
        let mut graph = Graph::default();
        for _ in 0..20 {
            graph.add();
        }
        assert_eq!(graph.expressions.len(), MAX_FUNCTIONS);
        graph.edit(0, &"a".repeat(1000));
        assert_eq!(graph.expressions[0].len(), 512);
        for _ in 0..20 {
            graph.remove(0);
        }
        assert_eq!(graph.expressions.len(), 1);
        graph.pan(40.0, -40.0);
        let p = graph.world_point(Point { x: 240.0, y: 120.0 }, 400.0, 320.0);
        assert_eq!(p, Point { x: 0.0, y: 0.0 });
        graph.zoom(f64::INFINITY);
        assert_eq!(graph.scale, 40.0);
    }
}
