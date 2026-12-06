//! View transforms and gesture geometry, separated from the rendering framework.
use crate::domain::{Board, Point, Reference};
#[derive(Clone, Copy, Debug)]
pub struct Viewport {
    pub offset: Point,
    pub zoom: f32,
}
impl Default for Viewport {
    fn default() -> Self {
        Self {
            offset: Point::default(),
            zoom: 1.,
        }
    }
}
impl Viewport {
    pub fn screen(&self, p: Point) -> Point {
        Point::new(
            p.x * self.zoom + self.offset.x,
            p.y * self.zoom + self.offset.y,
        )
    }
    pub fn world(&self, p: Point) -> Point {
        Point::new(
            (p.x - self.offset.x) / self.zoom,
            (p.y - self.offset.y) / self.zoom,
        )
    }
    pub fn zoom_at(&mut self, factor: f32, anchor: Point) {
        let q = self.world(anchor);
        self.zoom = (self.zoom * factor).clamp(0.03, 8.);
        self.offset = Point::new(anchor.x - q.x * self.zoom, anchor.y - q.y * self.zoom)
    }
    pub fn fit(&mut self, b: &Board, size: Point) {
        if b.images.is_empty() {
            self.offset = Point::new(size.x * 0.5, size.y * 0.5);
            self.zoom = 1.;
            return;
        }
        let pts: Vec<_> = b.images.iter().flat_map(|i| i.visible_outline()).collect();
        let min = Point::new(
            pts.iter().map(|p| p.x).fold(f32::INFINITY, f32::min),
            pts.iter().map(|p| p.y).fold(f32::INFINITY, f32::min),
        );
        let max = Point::new(
            pts.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max),
            pts.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max),
        );
        self.fit_bounds(min, max, size);
    }
    pub fn fit_bounds(&mut self, min: Point, max: Point, size: Point) {
        self.zoom = ((size.x - 100.) / (max.x - min.x).max(1.))
            .min((size.y - 100.) / (max.y - min.y).max(1.))
            .clamp(0.03, 3.);
        self.offset = Point::new(
            size.x * 0.5 - (min.x + max.x) * 0.5 * self.zoom,
            size.y * 0.5 - (min.y + max.y) * 0.5 * self.zoom,
        )
    }
}
#[derive(Clone, Debug)]
pub enum Drag {
    Pan {
        start: Point,
        offset: Point,
    },
    Move {
        start: Point,
        original: Reference,
    },
    Resize {
        start: Point,
        original: Reference,
    },
    Rotate {
        start_angle: f32,
        original: Reference,
    },
    Lasso {
        points: Vec<Point>,
    },
}
pub fn resized(original: &Reference, start: Point, current: Point) -> Point {
    let k = (current.distance(original.center) / start.distance(original.center).max(0.01))
        .clamp(0.01, 100.);
    let min = (1. / original.size.x).max(1. / original.size.y);
    let max = (1e6 / original.size.x).min(1e6 / original.size.y);
    let k = k.clamp(min, max);
    Point::new(original.size.x * k, original.size.y * k)
}
