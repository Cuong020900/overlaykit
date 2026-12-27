use clap::{Args, Parser, Subcommand};
use overlay_core::*;
use serde_json::{Map, Value, json};
use std::io::Read;

#[derive(Parser)]
#[command(name = "overlaykit", version, about = "Draw annotations on top of the desktop")]
pub struct Cli {
    #[arg(long, global = true, help = "Print machine-readable JSON")]
    pub json: bool,
    #[command(subcommand)]
    pub op: Op,
}

#[derive(Args, Default)]
pub struct Common {
    #[arg(long, help = "Display id, default primary")]
    display: Option<String>,
    #[arg(long, help = "logical, physical, normalized or global")]
    space: Option<String>,
    #[arg(long, help = "Main color, any CSS color")]
    color: Option<String>,
    #[arg(long, help = "Fill color")]
    fill: Option<String>,
    #[arg(long)]
    text_color: Option<String>,
    #[arg(long)]
    background: Option<String>,
    #[arg(long)]
    stroke_width: Option<f64>,
    #[arg(long)]
    opacity: Option<f64>,
    #[arg(long)]
    font_size: Option<f64>,
    #[arg(long, help = "Lifetime in ms, 0 keeps it until the session ends")]
    duration: Option<u64>,
    #[arg(long, help = "TYPE[:DURATION_MS[:REPEAT]], for example pulse:1000:3")]
    animate: Option<String>,
    #[arg(long)]
    z_index: Option<i32>,
    #[arg(long, help = "Session id, default cli")]
    session: Option<String>,
    #[arg(long, help = "Wait until the overlay has drawn it")]
    wait_render: bool,
}

#[derive(Args)]
pub struct Area {
    #[arg(long, allow_negative_numbers = true)]
    x: f64,
    #[arg(long, allow_negative_numbers = true)]
    y: f64,
    #[arg(long)]
    width: f64,
    #[arg(long)]
    height: f64,
}

#[derive(Args)]
pub struct At {
    #[arg(long, allow_negative_numbers = true, requires = "y")]
    x: Option<f64>,
    #[arg(long, allow_negative_numbers = true, requires = "x")]
    y: Option<f64>,
}

#[derive(Args)]
pub struct Input {
    #[arg(long, help = "JSON file, default stdin")]
    file: Option<std::path::PathBuf>,
    #[arg(long)]
    session: Option<String>,
    #[arg(long)]
    wait_render: bool,
}

#[derive(Subcommand)]
pub enum SessionOp {
    Create { id: Option<String> },
    End { id: String },
}

#[derive(Subcommand)]
pub enum Op {
    #[command(about = "Start the desktop app")]
    Start,
    #[command(about = "Show the desktop app state")]
    Status,
    #[command(about = "List displays")]
    Displays,
    #[command(about = "Draw a circle, or an ellipse with --radius-y")]
    Circle {
        #[arg(long, allow_negative_numbers = true)]
        x: f64,
        #[arg(long, allow_negative_numbers = true)]
        y: f64,
        #[arg(long)]
        radius: f64,
        #[arg(long)]
        radius_y: Option<f64>,
        #[command(flatten)]
        common: Common,
    },
    #[command(about = "Draw a rectangle")]
    Rect {
        #[command(flatten)]
        area: Area,
        #[arg(long)]
        rounded: bool,
        #[command(flatten)]
        common: Common,
    },
    #[command(about = "Draw a line")]
    Line {
        #[arg(long, value_parser = point, allow_hyphen_values = true)]
        from: Point,
        #[arg(long, value_parser = point, allow_hyphen_values = true)]
        to: Point,
        #[command(flatten)]
        common: Common,
    },
    #[command(about = "Draw an arrow")]
    Arrow {
        #[arg(long, value_parser = point, allow_hyphen_values = true)]
        from: Point,
        #[arg(long, value_parser = point, allow_hyphen_values = true)]
        to: Point,
        #[command(flatten)]
        common: Common,
    },
    #[command(about = "Draw a freehand path, polyline or polygon")]
    Path {
        #[arg(long, value_parser = point, num_args = 2.., allow_hyphen_values = true, help = "X,Y pairs separated by spaces")]
        points: Vec<Point>,
        #[arg(long, conflicts_with = "closed", help = "Straight segments")]
        straight: bool,
        #[arg(long, help = "Closed polygon")]
        closed: bool,
        #[command(flatten)]
        common: Common,
    },
    #[command(about = "Show text")]
    Text {
        #[arg(long, allow_negative_numbers = true)]
        x: f64,
        #[arg(long, allow_negative_numbers = true)]
        y: f64,
        #[arg(long)]
        text: String,
        #[command(flatten)]
        common: Common,
    },
    #[command(about = "Show a message pointing at an area")]
    Callout {
        #[command(flatten)]
        area: Area,
        #[arg(long)]
        text: String,
        #[arg(long, default_value = "auto")]
        placement: String,
        #[command(flatten)]
        common: Common,
    },
    #[command(about = "Highlight an area")]
    Highlight {
        #[command(flatten)]
        area: Area,
        #[arg(long)]
        ellipse: bool,
        #[command(flatten)]
        common: Common,
    },
    #[command(about = "Dim everything except an area")]
    Spotlight {
        #[command(flatten)]
        area: Area,
        #[arg(long)]
        ellipse: bool,
        #[command(flatten)]
        common: Common,
    },
    #[command(about = "Show a notification")]
    Toast {
        #[arg(long)]
        text: String,
        #[arg(long = "type", default_value = "info", help = "success, warning, error, info or loading")]
        status: String,
        #[command(flatten)]
        common: Common,
    },
    #[command(about = "Show a workflow step")]
    Step {
        #[arg(long)]
        step: u32,
        #[arg(long)]
        total: u32,
        #[arg(long)]
        text: Option<String>,
        #[command(flatten)]
        at: At,
        #[command(flatten)]
        common: Common,
    },
    #[command(about = "Show a progress bar")]
    Progress {
        #[arg(long)]
        percent: f64,
        #[arg(long)]
        text: Option<String>,
        #[command(flatten)]
        at: At,
        #[command(flatten)]
        common: Common,
    },
    #[command(about = "Show a status marker")]
    Marker {
        #[arg(long, allow_negative_numbers = true)]
        x: f64,
        #[arg(long, allow_negative_numbers = true)]
        y: f64,
        #[arg(long = "type", default_value = "success", help = "success, warning, error, info or loading")]
        status: String,
        #[arg(long)]
        text: Option<String>,
        #[command(flatten)]
        common: Common,
    },
    #[command(about = "Create one annotation from JSON")]
    Draw(Input),
    #[command(about = "Create many annotations from JSON, all or nothing")]
    Batch(Input),
    #[command(about = "Change an annotation with a JSON patch object")]
    Update {
        id: String,
        #[arg(long, help = "For example '{\"text\":\"new\"}'")]
        patch: String,
        #[arg(long, default_value_t = 0)]
        transition: u64,
        #[arg(long)]
        wait_render: bool,
    },
    #[command(about = "Remove one annotation")]
    Remove { id: String },
    #[command(about = "Clear the cli session, or the given scope")]
    Clear {
        #[arg(long, conflicts_with_all = ["display", "all"])]
        session: Option<String>,
        #[arg(long, conflicts_with = "all")]
        display: Option<String>,
        #[arg(long, help = "Every session, must be allowed in settings")]
        all: bool,
    },
    #[command(about = "List active annotations")]
    List {
        #[arg(long)]
        session: Option<String>,
        #[arg(long)]
        display: Option<String>,
    },
    #[command(subcommand, about = "Create or end a session")]
    Session(SessionOp),
    #[command(about = "Print the REST API token")]
    Token,
    #[command(about = "Measure command-to-render latency")]
    Bench {
        #[arg(long, default_value_t = 200)]
        count: u32,
    },
    #[command(about = "Run the MCP server on stdio")]
    Mcp {
        #[arg(long, help = "Start the desktop app when it is not running")]
        autostart: bool,
    },
}

fn point(s: &str) -> std::result::Result<Point, String> {
    let (x, y) = s.split_once(',').ok_or("expected X,Y")?;
    let number = |v: &str| v.trim().parse::<f64>().map_err(|e| e.to_string());
    Ok(Point { x: number(x)?, y: number(y)? })
}

fn animation(s: &str) -> Result<Value> {
    let mut parts = s.split(':');
    let mut out = json!({ "type": parts.next() });
    for key in ["duration_ms", "repeat"] {
        if let Some(v) = parts.next() {
            out[key] = json!(
                v.parse::<u64>()
                    .map_err(|_| OverlayError::invalid("animate", "expected TYPE[:DURATION_MS[:REPEAT]]"))?
            );
        }
    }
    Ok(out)
}

fn put<T: serde::Serialize>(map: &mut Map<String, Value>, key: &str, value: Option<T>) {
    if let Some(v) = value {
        map.insert(key.into(), json!(v));
    }
}

fn create(kind: &str, geometry: Value, c: Common) -> Result<Command> {
    let mut style = Map::new();
    put(&mut style, "stroke_color", c.color);
    put(&mut style, "fill_color", c.fill);
    put(&mut style, "text_color", c.text_color);
    put(&mut style, "background_color", c.background);
    put(&mut style, "stroke_width", c.stroke_width);
    put(&mut style, "opacity", c.opacity);
    put(&mut style, "font_size", c.font_size);
    let mut spec = Map::from_iter([("type".to_string(), json!(kind)), ("style".to_string(), Value::Object(style))]);
    if let Value::Object(g) = geometry {
        spec.extend(g.into_iter().filter(|(_, v)| !v.is_null()));
    }
    put(&mut spec, "display_id", c.display);
    put(&mut spec, "coordinate_space", c.space);
    put(&mut spec, "duration_ms", c.duration);
    put(&mut spec, "z_index", c.z_index);
    put(&mut spec, "session_id", c.session);
    put(&mut spec, "animation", c.animate.as_deref().map(animation).transpose()?);
    Ok(Command::Create {
        annotation: Value::Object(spec),
        options: WriteOptions {
            wait_render: c.wait_render,
            topology_revision: None,
        },
    })
}

fn read(input: &Input) -> Result<Value> {
    let failed = |e: std::io::Error| OverlayError::new(ErrorCode::InvalidInput, e.to_string());
    let mut bytes = vec![];
    match &input.file {
        Some(p) => bytes = std::fs::read(p).map_err(failed)?,
        None => {
            std::io::stdin()
                .take(overlay_ipc::MAX_MESSAGE as u64 + 1)
                .read_to_end(&mut bytes)
                .map_err(failed)?;
        }
    }
    let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    serde_json::from_slice(text).map_err(|e| OverlayError::new(ErrorCode::InvalidInput, format!("invalid JSON: {e}")))
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct BatchFile {
    annotations: Vec<Value>,
    session_id: Option<String>,
    duration_ms: Option<u64>,
}

impl Op {
    pub fn into_command(self) -> Result<Command> {
        let shape = |ellipse| if ellipse { "ellipse" } else { "rectangle" };
        let bounds = |a: &Area| json!({ "x": a.x, "y": a.y, "width": a.width, "height": a.height });
        let place = |at: &At| at.x.zip(at.y).map(|(x, y)| json!({ "x": x, "y": y }));
        match self {
            Op::Status => Ok(Command::GetStatus),
            Op::Displays => Ok(Command::GetDisplays),
            Op::Circle {
                x,
                y,
                radius,
                radius_y: None,
                common,
            } => create("circle", json!({ "position": { "x": x, "y": y }, "radius": radius }), common),
            Op::Circle {
                x,
                y,
                radius,
                radius_y,
                common,
            } => create(
                "ellipse",
                json!({ "position": { "x": x, "y": y }, "radius_x": radius, "radius_y": radius_y }),
                common,
            ),
            Op::Rect { area, rounded, common } => create(
                if rounded { "rounded_rectangle" } else { "rectangle" },
                json!({ "bounds": bounds(&area) }),
                common,
            ),
            Op::Line { from, to, common } => create("line", json!({ "from": from, "to": to }), common),
            Op::Arrow { from, to, common } => create("arrow", json!({ "from": from, "to": to }), common),
            Op::Path {
                points,
                straight,
                closed,
                common,
            } => create(
                if closed {
                    "polygon"
                } else if straight {
                    "polyline"
                } else {
                    "path"
                },
                json!({ "points": points }),
                common,
            ),
            Op::Text { x, y, text, common } => create("text", json!({ "position": { "x": x, "y": y }, "text": text }), common),
            Op::Callout { area, text, placement, common } => {
                create("callout", json!({ "target": bounds(&area), "text": text, "placement": placement }), common)
            }
            Op::Highlight { area, ellipse, common } => create("highlight", json!({ "bounds": bounds(&area), "shape": shape(ellipse) }), common),
            Op::Spotlight { area, ellipse, common } => create("spotlight", json!({ "bounds": bounds(&area), "shape": shape(ellipse) }), common),
            Op::Toast { text, status, common } => create("toast", json!({ "text": text, "status": status }), common),
            Op::Step { step, total, text, at, common } => create("step", json!({ "step": step, "total": total, "text": text, "position": place(&at) }), common),
            Op::Progress { percent, text, at, common } => create("progress", json!({ "percent": percent, "text": text, "position": place(&at) }), common),
            Op::Marker { x, y, status, text, common } => create("marker", json!({ "position": { "x": x, "y": y }, "status": status, "text": text }), common),
            Op::Draw(input) => {
                let mut annotation = read(&input)?;
                if let (Some(s), Some(map)) = (&input.session, annotation.as_object_mut()) {
                    map.insert("session_id".into(), json!(s));
                }
                Ok(Command::Create {
                    annotation,
                    options: WriteOptions {
                        wait_render: input.wait_render,
                        topology_revision: None,
                    },
                })
            }
            Op::Batch(input) => {
                let value = read(&input)?;
                let value = if value.is_array() { json!({ "annotations": value }) } else { value };
                let b: BatchFile = serde_json::from_value(value).map_err(|e| OverlayError::new(ErrorCode::InvalidInput, e.to_string()))?;
                Ok(Command::Batch {
                    annotations: b.annotations,
                    session_id: input.session.or(b.session_id),
                    duration_ms: b.duration_ms,
                    options: WriteOptions {
                        wait_render: input.wait_render,
                        topology_revision: None,
                    },
                })
            }
            Op::Update {
                id,
                patch,
                transition,
                wait_render,
            } => {
                let patch = serde_json::from_str(&patch).map_err(|e| OverlayError::invalid("patch", e.to_string()))?;
                Ok(Command::Update {
                    id,
                    patch,
                    transition_ms: transition,
                    options: WriteOptions {
                        wait_render,
                        topology_revision: None,
                    },
                })
            }
            Op::Remove { id } => Ok(Command::Remove { id }),
            Op::Clear { all: true, .. } => Ok(Command::Clear { scope: ClearScope::All }),
            Op::Clear { display: Some(d), .. } => Ok(Command::Clear { scope: ClearScope::Display(d) }),
            Op::Clear { session, .. } => Ok(Command::Clear {
                scope: ClearScope::Session(session.unwrap_or_else(|| "cli".into())),
            }),
            Op::List { session, display } => Ok(Command::List {
                session_id: session,
                display_id: display,
            }),
            Op::Session(SessionOp::Create { id }) => Ok(Command::CreateSession {
                session_id: id,
                bind_to_connection: false,
            }),
            Op::Session(SessionOp::End { id }) => Ok(Command::EndSession { session_id: id }),
            Op::Start | Op::Token | Op::Bench { .. } | Op::Mcp { .. } => Err(OverlayError::new(ErrorCode::InvalidInput, "not a desktop command")),
        }
    }
}
