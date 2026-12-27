use crate::*;

pub const MAX_ANNOTATIONS: usize = 500;
pub const MAX_SESSIONS: usize = 64;
pub const MAX_BATCH: usize = 100;
pub const MAX_POINTS: usize = 2000;
pub const MAX_TEXT: usize = 2000;
pub const MAX_DURATION_MS: u64 = 86_400_000;
const MAX_COORD: f64 = 100_000.0;

fn range(field: &str, v: Option<f64>, min: f64, max: f64) -> Result<()> {
    match v {
        Some(v) if !v.is_finite() || v < min || v > max => Err(OverlayError::invalid(field, format!("must be between {min} and {max}"))),
        _ => Ok(()),
    }
}

fn color(field: &str, v: &mut Option<String>) -> Result<()> {
    if let Some(c) = v {
        *c = csscolorparser::parse(c)
            .map_err(|_| OverlayError::invalid(field, format!("'{}' is not a CSS color", c.chars().take(40).collect::<String>())))?
            .to_css_hex()
            .to_string();
    }
    Ok(())
}

pub fn session_id(id: &str) -> Result<()> {
    if id.is_empty() || id.len() > 64 || !id.chars().all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c)) {
        return Err(OverlayError::invalid("session_id", "use 1 to 64 characters from a-z, 0-9, '-', '_', '.', ':'"));
    }
    Ok(())
}

pub fn spec(s: &mut AnnotationSpec) -> Result<()> {
    use AnnotationType::*;
    let need = |ok: bool, field: &str| {
        if ok {
            Ok(())
        } else {
            Err(OverlayError::invalid(field, format!("'{field}' is required for this annotation type")))
        }
    };

    if let Some(id) = &s.session_id {
        session_id(id)?;
    }
    match s.kind {
        Circle => need(s.position.is_some(), "position").and(need(s.radius.is_some(), "radius"))?,
        Ellipse => {
            if s.bounds.is_none() {
                need(s.position.is_some(), "position")?;
                need(s.radius_x.is_some(), "radius_x")?;
                need(s.radius_y.is_some(), "radius_y")?;
            }
        }
        Rectangle | RoundedRectangle | Highlight | Spotlight | PulsingBorder => need(s.bounds.is_some(), "bounds")?,
        Line | Arrow => need(s.from.is_some(), "from").and(need(s.to.is_some(), "to"))?,
        Polyline | Path => need(s.points.as_ref().is_some_and(|p| p.len() >= 2), "points")?,
        Polygon => need(s.points.as_ref().is_some_and(|p| p.len() >= 3), "points")?,
        Text | Badge => need(s.position.is_some(), "position").and(need(s.text.is_some(), "text"))?,
        Tooltip | Callout => need(s.target.is_some(), "target").and(need(s.text.is_some(), "text"))?,
        Toast => need(s.text.is_some(), "text")?,
        Step => {
            need(s.step.is_some(), "step")?;
            need(s.total.is_some(), "total")?;
            let (step, total) = (s.step.unwrap_or(0), s.total.unwrap_or(0));
            if step == 0 || total > 1000 || step > total {
                return Err(OverlayError::invalid("step", "step must be between 1 and total, total at most 1000"));
            }
        }
        Progress => need(s.percent.is_some(), "percent")?,
        Ripple | Pointer | Marker => need(s.position.is_some(), "position")?,
    }

    let limit = if s.coordinate_space == CoordinateSpace::Normalized {
        (0.0, 1.0)
    } else {
        (-MAX_COORD, MAX_COORD)
    };
    let coord = |field: &str, x: f64, y: f64| range(field, Some(x), limit.0, limit.1).and(range(field, Some(y), limit.0, limit.1));
    for (field, p) in [("position", s.position), ("from", s.from), ("to", s.to)] {
        if let Some(p) = p {
            coord(field, p.x, p.y)?;
        }
    }
    for (field, r) in [("bounds", s.bounds), ("target", s.target)] {
        if let Some(r) = r {
            coord(field, r.x, r.y)?;
            range(field, Some(r.width), 0.0, limit.1)?;
            range(field, Some(r.height), 0.0, limit.1)?;
        }
    }
    if s.bounds.is_some_and(|b| b.width <= 0.0 || b.height <= 0.0) {
        return Err(OverlayError::invalid("bounds", "width and height must be greater than 0"));
    }
    if let Some(points) = &s.points {
        if points.len() > MAX_POINTS {
            return Err(OverlayError::new(ErrorCode::LimitExceeded, format!("at most {MAX_POINTS} points")));
        }
        for p in points {
            coord("points", p.x, p.y)?;
        }
    }
    for (field, r) in [("radius", s.radius), ("radius_x", s.radius_x), ("radius_y", s.radius_y)] {
        range(field, r, 0.0, limit.1)?;
        if r == Some(0.0) {
            return Err(OverlayError::invalid(field, "must be greater than 0"));
        }
    }
    range("percent", s.percent, 0.0, 100.0)?;
    if s.text.as_ref().is_some_and(|t| t.chars().count() > MAX_TEXT) {
        return Err(OverlayError::new(ErrorCode::LimitExceeded, format!("text is limited to {MAX_TEXT} characters")));
    }
    if s.duration_ms.is_some_and(|d| d > MAX_DURATION_MS) {
        return Err(OverlayError::invalid("duration_ms", format!("at most {MAX_DURATION_MS}")));
    }
    if let Some(a) = &s.animation {
        range("animation.duration_ms", Some(a.duration_ms as f64), 50.0, 60_000.0)?;
    }
    let st = &mut s.style;
    color("style.stroke_color", &mut st.stroke_color)?;
    color("style.fill_color", &mut st.fill_color)?;
    color("style.text_color", &mut st.text_color)?;
    color("style.background_color", &mut st.background_color)?;
    range("style.stroke_width", st.stroke_width, 0.0, 200.0)?;
    range("style.opacity", st.opacity, 0.0, 1.0)?;
    range("style.font_size", st.font_size, 6.0, 200.0)?;
    range("style.font_weight", st.font_weight.map(f64::from), 100.0, 900.0)?;
    range("style.border_radius", st.border_radius, 0.0, 1000.0)?;
    range("style.padding", st.padding, 0.0, 200.0)?;
    range("style.arrowhead.size", st.arrowhead.as_ref().and_then(|a| a.size), 1.0, 500.0)?;
    if let Some(dash) = &st.dash {
        if dash.len() > 8 {
            return Err(OverlayError::invalid("style.dash", "at most 8 values"));
        }
        for d in dash {
            range("style.dash", Some(*d), 0.0, 1000.0)?;
        }
    }
    Ok(())
}
