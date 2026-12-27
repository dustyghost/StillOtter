//! Compact packing of visible world-aligned bounds. No UI, decoding or filesystem work.
use crate::domain::Point;
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub min: Point,
    pub max: Point,
}
impl Bounds {
    pub fn width(self) -> f32 {
        self.max.x - self.min.x
    }
    pub fn height(self) -> f32 {
        self.max.y - self.min.y
    }
    pub fn translated(self, by: Point) -> Self {
        Self {
            min: Point::new(self.min.x + by.x, self.min.y + by.y),
            max: Point::new(self.max.x + by.x, self.max.y + by.y),
        }
    }
    pub fn union(self, other: Self) -> Self {
        Self {
            min: Point::new(self.min.x.min(other.min.x), self.min.y.min(other.min.y)),
            max: Point::new(self.max.x.max(other.max.x), self.max.y.max(other.max.y)),
        }
    }
    fn separated(self, other: Self, gap: f32) -> bool {
        self.max.x + gap <= other.min.x
            || other.max.x + gap <= self.min.x
            || self.max.y + gap <= other.min.y
            || other.max.y + gap <= self.min.y
    }
}
pub struct Layout {
    pub centers: Vec<(String, Point)>,
    pub bounds: Bounds,
}
/// Bounds are relative to each image's center and already include rotation.
/// Largest-first bottom-left placement fills space below shorter neighbours.
pub fn pack(items: &[(String, Bounds)], aspect: f32, gap: f32) -> Result<Layout, String> {
    if items.is_empty() {
        return Err("There are no visible images to arrange".into());
    }
    if !aspect.is_finite()
        || aspect <= 0.
        || !gap.is_finite()
        || gap < 0.
        || items
            .iter()
            .any(|(_, b)| !b.min.finite() || !b.max.finite() || b.width() <= 0. || b.height() <= 0.)
    {
        return Err("Invalid arrangement dimensions".into());
    }
    let mut order: Vec<_> = (0..items.len()).collect();
    order.sort_by(|&a, &b| {
        items[b]
            .1
            .height()
            .total_cmp(&items[a].1.height())
            .then_with(|| items[b].1.width().total_cmp(&items[a].1.width()))
            .then(a.cmp(&b))
    });
    let area: f32 = items
        .iter()
        .map(|(_, b)| (b.width() + gap) * (b.height() + gap))
        .sum();
    if !area.is_finite() {
        return Err("Arrangement is too large".into());
    }
    let widest = items.iter().map(|(_, b)| b.width()).fold(0., f32::max);
    let mut best: Option<(f32, Vec<(usize, Bounds)>, f32, f32)> = None;
    for factor in [0.7, 0.85, 1., 1.2, 1.5] {
        let limit = (area * aspect.clamp(0.2, 5.))
            .sqrt()
            .mul_add(factor, 0.)
            .max(widest);
        let mut placed: Vec<(usize, Bounds)> = vec![];
        for &index in &order {
            let bounds = items[index].1;
            let mut xs = vec![0.];
            let mut ys = vec![0.];
            for (_, b) in &placed {
                xs.push(b.max.x + gap);
                ys.push(b.max.y + gap);
            }
            xs.sort_by(f32::total_cmp);
            ys.sort_by(f32::total_cmp);
            xs.dedup();
            ys.dedup();
            let mut found = None;
            'positions: for &y in &ys {
                for &x in &xs {
                    if x + bounds.width() > limit + 0.01 {
                        continue;
                    }
                    let at = Bounds {
                        min: Point::new(x, y),
                        max: Point::new(x + bounds.width(), y + bounds.height()),
                    };
                    if placed.iter().all(|(_, p)| at.separated(*p, gap - 0.001)) {
                        found = Some(at);
                        break 'positions;
                    }
                }
            }
            placed.push((index, found.ok_or("Could not fit image into arrangement")?));
        }
        let width = placed.iter().map(|(_, b)| b.max.x).fold(0., f32::max);
        let height = placed.iter().map(|(_, b)| b.max.y).fold(0., f32::max);
        let score = width * height * (1. + 0.35 * ((width / height) / aspect).ln().abs());
        if best.as_ref().is_none_or(|b| score < b.0) {
            best = Some((score, placed, width, height));
        }
    }
    let (_, placed, width, height) = best.ok_or("Could not arrange references")?;
    let origin = Point::new(-width * 0.5, -height * 0.5);
    let mut centers = vec![];
    for (index, b) in placed {
        centers.push((
            items[index].0.clone(),
            Point::new(
                b.min.x + origin.x - items[index].1.min.x,
                b.min.y + origin.y - items[index].1.min.y,
            ),
        ));
    }
    Ok(Layout {
        centers,
        bounds: Bounds {
            min: origin,
            max: Point::new(width * 0.5, height * 0.5),
        },
    })
}
