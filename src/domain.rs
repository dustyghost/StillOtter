//! Versioned portable board data and geometry. No UI or filesystem dependencies.
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
pub const VERSION: u32 = 1;
pub const MAX_IMAGES: usize = 100;
pub const MAX_IMAGE_BYTES: usize = 20 * 1024 * 1024;
pub const MAX_ASSET_BYTES: usize = 64 * 1024 * 1024;
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
pub fn id() -> String {
    static N: AtomicU64 = AtomicU64::new(0);
    format!(
        "{:x}-{:x}-{:x}",
        now(),
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    )
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}
impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn distance(self, b: Self) -> f32 {
        (self.x - b.x).hypot(self.y - b.y)
    }
    pub fn finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Filters {
    pub grayscale: f32,
    pub hue: f32,
    pub saturation: f32,
    pub contrast: f32,
    pub brightness: f32,
}
impl Default for Filters {
    fn default() -> Self {
        Self {
            grayscale: 0.,
            hue: 0.,
            saturation: 1.,
            contrast: 1.,
            brightness: 1.,
        }
    }
}
impl Filters {
    pub fn valid(self) -> bool {
        [
            self.grayscale,
            self.hue,
            self.saturation,
            self.contrast,
            self.brightness,
        ]
        .iter()
        .all(|v| v.is_finite())
            && (0. ..=1.).contains(&self.grayscale)
            && (-180. ..=180.).contains(&self.hue)
            && [self.saturation, self.contrast, self.brightness]
                .iter()
                .all(|v| (0. ..=2.).contains(v))
    }
}
// Arc assets make history snapshots cheap: original image bytes are never duplicated.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reference {
    pub id: String,
    pub name: String,
    pub data: std::sync::Arc<Vec<u8>>,
    pub center: Point,
    pub size: Point,
    pub angle: f32,
    #[serde(default)]
    pub locked: bool,
    pub clip: Option<Vec<Point>>,
    pub filters: Filters,
}
impl Reference {
    pub fn local_to_world(&self, p: Point) -> Point {
        let x = (p.x - 0.5) * self.size.x;
        let y = (p.y - 0.5) * self.size.y;
        let (s, c) = self.angle.sin_cos();
        Point::new(self.center.x + x * c - y * s, self.center.y + x * s + y * c)
    }
    pub fn world_to_local(&self, p: Point) -> Point {
        let x = p.x - self.center.x;
        let y = p.y - self.center.y;
        let (s, c) = self.angle.sin_cos();
        Point::new(
            (x * c + y * s) / self.size.x + 0.5,
            (-x * s + y * c) / self.size.y + 0.5,
        )
    }
    pub fn contains(&self, p: Point) -> bool {
        let q = self.world_to_local(p);
        (0. ..=1.).contains(&q.x)
            && (0. ..=1.).contains(&q.y)
            && self.clip.as_ref().is_none_or(|ps| point_in_polygon(q, ps))
    }
    pub fn visible_outline(&self) -> Vec<Point> {
        self.clip.as_ref().map_or_else(
            || self.corners().to_vec(),
            |points| points.iter().map(|p| self.local_to_world(*p)).collect(),
        )
    }
    pub fn corners(&self) -> [Point; 4] {
        [
            Point::new(0., 0.),
            Point::new(1., 0.),
            Point::new(1., 1.),
            Point::new(0., 1.),
        ]
        .map(|p| self.local_to_world(p))
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Board {
    pub format: String,
    pub version: u32,
    pub id: String,
    pub name: String,
    pub updated: u64,
    pub images: Vec<Reference>,
}
impl Board {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            format: "stillroom".into(),
            version: VERSION,
            id: id(),
            name: name.into(),
            updated: now(),
            images: vec![],
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.format != "stillroom" || self.version != VERSION {
            return Err("Unsupported board format or version".into());
        }
        if !safe_id(&self.id)
            || self.name.is_empty()
            || self.name.len() > 500
            || self.images.len() > MAX_IMAGES
        {
            return Err("Invalid board metadata".into());
        }
        let mut ids = std::collections::HashSet::new();
        let mut total = 0usize;
        for i in &self.images {
            total = total.saturating_add(i.data.len());
            if !safe_id(&i.id)
                || !ids.insert(&i.id)
                || i.name.len() > 1000
                || i.data.len() > MAX_IMAGE_BYTES
                || !i.center.finite()
                || !i.size.finite()
                || !i.angle.is_finite()
                || i.angle.abs() > 1e6
                || i.center.x.abs() > 1e7
                || i.center.y.abs() > 1e7
                || ![i.size.x, i.size.y].iter().all(|v| (1. ..=1e6).contains(v))
                || !i.filters.valid()
            {
                return Err("Invalid reference data or geometry".into());
            }
            if let Some(ps) = &i.clip {
                if ps.len() < 3
                    || ps.len() > 5000
                    || ps.iter().any(|p| {
                        !p.finite() || !(0. ..=1.).contains(&p.x) || !(0. ..=1.).contains(&p.y)
                    })
                    || polygon_area(ps) < 0.0001
                {
                    return Err("Invalid cutout".into());
                }
            }
        }
        if total > MAX_ASSET_BYTES {
            return Err(
                "Board exceeds 64 MB of embedded image data; split it into smaller boards".into(),
            );
        }
        Ok(())
    }
    pub fn imported_copy(mut self) -> Self {
        self.id = id();
        self.name = format!("{} (imported)", self.name);
        self.name.truncate(self.name.floor_char_boundary(500));
        self.updated = now();
        for i in &mut self.images {
            i.id = id()
        }
        self
    }
}
pub fn safe_id(s: &str) -> bool {
    !s.is_empty() && s.len() < 100 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}
pub fn polygon_area(ps: &[Point]) -> f32 {
    if ps.len() < 3 {
        return 0.;
    }
    ps.iter()
        .zip(ps.iter().cycle().skip(1))
        .take(ps.len())
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum::<f32>()
        .abs()
        * 0.5
}
pub fn point_in_polygon(p: Point, ps: &[Point]) -> bool {
    if ps.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = ps.len() - 1;
    for i in 0..ps.len() {
        let (a, b) = (ps[i], ps[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside
        }
        j = i
    }
    inside
}
