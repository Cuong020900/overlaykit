use crate::*;

impl Topology {
    pub fn find(&self, id: &str) -> Result<&Display> {
        self.displays
            .iter()
            .find(|d| d.id == id || (id == "primary" && d.primary))
            .ok_or_else(|| OverlayError {
                field: Some("display_id".into()),
                ..OverlayError::new(ErrorCode::UnknownDisplay, format!("display '{id}' does not exist, call get_displays"))
            })
    }

    fn global_size(&self, d: &Display) -> Size {
        match self.global_unit {
            GlobalUnit::PhysicalPixels => d.physical_size,
            GlobalUnit::LogicalPoints => d.logical_size,
        }
    }

    fn at_global(&self, p: Point) -> Result<&Display> {
        self.displays
            .iter()
            .find(|d| {
                let s = self.global_size(d);
                p.x >= d.position.x && p.y >= d.position.y && p.x < d.position.x + s.width && p.y < d.position.y + s.height
            })
            .ok_or_else(|| OverlayError::new(ErrorCode::AmbiguousCoordinates, format!("global point {},{} is not on any display", p.x, p.y)))
    }
}

struct Mapper {
    origin: Point,
    x: f64,
    y: f64,
    length: f64,
}

impl Mapper {
    fn point(&self, p: Point) -> Point {
        Point {
            x: (p.x - self.origin.x) * self.x,
            y: (p.y - self.origin.y) * self.y,
        }
    }

    fn rect(&self, r: Rect) -> Rect {
        let p = self.point(Point { x: r.x, y: r.y });
        Rect {
            x: p.x,
            y: p.y,
            width: r.width * self.x,
            height: r.height * self.y,
        }
    }
}

fn anchor(s: &AnnotationSpec) -> Option<Point> {
    let corner = |r: Rect| Point { x: r.x, y: r.y };
    s.position
        .or(s.from)
        .or(s.bounds.map(corner))
        .or(s.target.map(corner))
        .or(s.points.as_ref().and_then(|p| p.first().copied()))
}

pub fn has_geometry(s: &AnnotationSpec) -> bool {
    anchor(s).is_some()
}

pub fn resolve(source: &AnnotationSpec, topology: &Topology) -> Result<AnnotationSpec> {
    let display = match (source.coordinate_space, anchor(source)) {
        (CoordinateSpace::Global, Some(p)) => topology.at_global(p)?,
        _ => topology.find(&source.display_id)?,
    };
    let zero = Point { x: 0.0, y: 0.0 };
    let uniform = |origin, k| Mapper { origin, x: k, y: k, length: k };
    let map = match source.coordinate_space {
        CoordinateSpace::Logical => uniform(zero, 1.0),
        CoordinateSpace::Physical => uniform(zero, 1.0 / display.scale_factor),
        CoordinateSpace::Normalized => {
            let Size { width, height } = display.logical_size;
            Mapper {
                origin: zero,
                x: width,
                y: height,
                length: width.min(height),
            }
        }
        CoordinateSpace::Global => match topology.global_unit {
            GlobalUnit::PhysicalPixels => uniform(display.position, 1.0 / display.scale_factor),
            GlobalUnit::LogicalPoints => uniform(display.position, 1.0),
        },
    };
    let mut out = source.clone();
    out.display_id = display.id.clone();
    out.coordinate_space = CoordinateSpace::Logical;
    out.position = source.position.map(|p| map.point(p));
    out.from = source.from.map(|p| map.point(p));
    out.to = source.to.map(|p| map.point(p));
    out.bounds = source.bounds.map(|r| map.rect(r));
    out.target = source.target.map(|r| map.rect(r));
    out.points = source.points.as_ref().map(|v| v.iter().map(|p| map.point(*p)).collect());
    out.radius = source.radius.map(|r| r * map.length);
    out.radius_x = source.radius_x.map(|r| r * map.x);
    out.radius_y = source.radius_y.map(|r| r * map.y);
    Ok(out)
}
