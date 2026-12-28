use crate::{connect, launch};
use overlay_core::*;
use overlay_ipc::Client;
use rmcp::handler::server::{router::tool::ToolRouter, wrapper::Parameters};
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, ServiceExt, tool, tool_handler, tool_router, transport::stdio};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::sync::Arc;
use tokio::sync::Mutex;

type Reply = std::result::Result<String, String>;

const INSTRUCTIONS: &str = "OverlayKit draws annotations on the user's screen. It is click-through and cannot see, click or type. \
Workflow: call get_displays once, draw with a draw_* or show_* tool, then remove or clear. \
Coordinates are relative to the top-left of the display. If you work from a screenshot, prefer coordinate_space 'normalized' with x / screenshot_width and y / screenshot_height, which is correct at any scale. \
Annotations expire after duration_ms, 0 keeps them until the session ends. Your annotations belong to your own session and disappear when you disconnect. \
Annotations in session 'user' were drawn by the user by hand: when the user refers to something they marked, read it with list_annotations. You cannot change them. \
Error 'paused' means the user stopped drawing: do not retry, continue without annotations.";

#[derive(Clone)]
struct Overlay {
    client: Arc<Mutex<Option<Client>>>,
    session: String,
    autostart: bool,
    tool_router: ToolRouter<Self>,
}

#[derive(Deserialize, Serialize, JsonSchema)]
struct Common {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Display id from get_displays. Default 'primary'.")]
    display_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(description = "logical (default), physical pixels, normalized 0..1, or global desktop coordinates.")]
    coordinate_space: Option<CoordinateSpace>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Session that owns the annotation. Default is your own connection session.")]
    session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Main color, any CSS color such as '#FF4444' or 'red'.")]
    color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stroke_width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Lifetime in milliseconds. 0 keeps it until the session ends. Default is the user's setting, normally 5000.")]
    duration_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    animation: Option<Animation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    style: Option<Style>,
    #[serde(skip_serializing_if = "Option::is_none")]
    z_index: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Wait until the overlay has drawn it. The reply then contains 'rendered'.")]
    wait_render: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
struct Circle {
    #[schemars(description = "Center x")]
    x: f64,
    #[schemars(description = "Center y")]
    y: f64,
    radius: f64,
    #[schemars(description = "Vertical radius, makes an ellipse")]
    radius_y: Option<f64>,
    #[serde(flatten)]
    common: Common,
}

#[derive(Deserialize, JsonSchema)]
struct Rectangle {
    #[schemars(description = "Left edge")]
    x: f64,
    #[schemars(description = "Top edge")]
    y: f64,
    width: f64,
    height: f64,
    #[schemars(description = "Rounded corners")]
    rounded: Option<bool>,
    #[serde(flatten)]
    common: Common,
}

#[derive(Deserialize, JsonSchema)]
struct Line {
    from: Point,
    to: Point,
    #[serde(flatten)]
    common: Common,
}

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum PathKind {
    Freehand,
    Polyline,
    Polygon,
}

#[derive(Deserialize, JsonSchema)]
struct PathArgs {
    #[schemars(description = "At least 2 points, 3 for a polygon")]
    points: Vec<Point>,
    #[schemars(description = "freehand is smoothed (default), polyline has straight segments, polygon is closed")]
    kind: Option<PathKind>,
    #[serde(flatten)]
    common: Common,
}

#[derive(Deserialize, JsonSchema)]
struct TextArgs {
    #[schemars(description = "Left edge")]
    x: f64,
    #[schemars(description = "Top edge")]
    y: f64,
    text: String,
    #[serde(flatten)]
    common: Common,
}

#[derive(Deserialize, JsonSchema)]
struct Callout {
    #[schemars(description = "Element the bubble points at")]
    target: Rect,
    text: String,
    #[schemars(description = "Side of the target, default auto avoids the display edges")]
    placement: Option<Placement>,
    #[serde(flatten)]
    common: Common,
}

#[derive(Deserialize, JsonSchema)]
struct Region {
    #[schemars(description = "Left edge")]
    x: f64,
    #[schemars(description = "Top edge")]
    y: f64,
    width: f64,
    height: f64,
    shape: Option<RegionShape>,
    #[serde(flatten)]
    common: Common,
}

#[derive(Deserialize, JsonSchema)]
struct Toast {
    text: String,
    #[schemars(description = "Default info")]
    status: Option<Status>,
    #[serde(flatten)]
    common: Common,
}

#[derive(Deserialize, JsonSchema)]
struct StepArgs {
    #[schemars(description = "Current step, starting at 1")]
    step: u32,
    total: u32,
    text: Option<String>,
    #[schemars(description = "Top-left corner, default bottom center")]
    position: Option<Point>,
    #[serde(flatten)]
    common: Common,
}

#[derive(Deserialize, JsonSchema)]
struct ProgressArgs {
    #[schemars(description = "0 to 100")]
    percent: f64,
    text: Option<String>,
    #[schemars(description = "Top-left corner, default bottom center")]
    position: Option<Point>,
    #[serde(flatten)]
    common: Common,
}

#[derive(Deserialize, JsonSchema)]
struct Batch {
    annotations: Vec<AnnotationSpec>,
    #[schemars(description = "Session for items without their own")]
    session_id: Option<String>,
    #[schemars(description = "Lifetime for items without their own")]
    duration_ms: Option<u64>,
    wait_render: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
struct Update {
    annotation_id: String,
    #[schemars(description = "Fields to change, same names as in draw_batch items. null removes a field. duration_ms restarts the lifetime.")]
    patch: Map<String, Value>,
    #[schemars(description = "Animate position, size and opacity over this time")]
    transition_ms: Option<u64>,
    wait_render: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
struct AnnotationId {
    annotation_id: String,
}

#[derive(Deserialize, JsonSchema)]
struct Clear {
    #[schemars(description = "Clear this session")]
    session_id: Option<String>,
    #[schemars(description = "Clear this display, including other sessions")]
    display_id: Option<String>,
    #[schemars(description = "Clear everything. The user must allow this in settings.")]
    all: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
struct Filter {
    session_id: Option<String>,
    display_id: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
struct NewSession {
    #[schemars(description = "Letters, digits, '-', '_', '.', ':'. Generated when omitted.")]
    session_id: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
struct SessionId {
    session_id: String,
}

impl Overlay {
    async fn open(&self) -> Result<Client> {
        let mut client = match connect(&self.session).await {
            Err(_) if self.autostart => {
                launch::start().await?;
                connect(&self.session).await?
            }
            other => other?,
        };
        match client
            .request(Command::CreateSession {
                session_id: Some(self.session.clone()),
                bind_to_connection: true,
            })
            .await
        {
            Err(e) if e.code != ErrorCode::Paused => Err(e),
            _ => Ok(client),
        }
    }

    async fn send(&self, command: Command) -> Reply {
        let mut slot = self.client.lock().await;
        let reused = slot.is_some();
        let mut result = Err(OverlayError::new(ErrorCode::Unavailable, ""));
        if let Some(client) = slot.as_mut() {
            result = client.request(command.clone()).await;
        }
        if !reused || matches!(&result, Err(e) if e.code == ErrorCode::Unavailable) {
            *slot = None;
            result = match self.open().await {
                Ok(mut client) => {
                    let result = client.request(command).await;
                    *slot = Some(client);
                    result
                }
                Err(e) => Err(e),
            };
        }
        if matches!(&result, Err(e) if e.code == ErrorCode::Timeout) {
            *slot = None;
        }
        match result {
            Ok(v) => Ok(v.to_string()),
            Err(e) => Err(json!({ "error": e }).to_string()),
        }
    }

    async fn draw(&self, kind: &str, fields: Value, common: Common) -> Reply {
        let mut spec = match serde_json::to_value(common) {
            Ok(Value::Object(m)) => m,
            _ => Map::new(),
        };
        let wait_render = spec.remove("wait_render") == Some(json!(true));
        let mut style = match spec.remove("style") {
            Some(Value::Object(m)) => m,
            _ => Map::new(),
        };
        for (from, to) in [("color", "stroke_color"), ("stroke_width", "stroke_width")] {
            if let Some(v) = spec.remove(from) {
                style.insert(to.into(), v);
            }
        }
        spec.insert("style".into(), Value::Object(style));
        spec.insert("type".into(), json!(kind));
        if let Value::Object(f) = fields {
            spec.extend(f.into_iter().filter(|(_, v)| !v.is_null()));
        }
        self.send(Command::Create {
            annotation: Value::Object(spec),
            options: WriteOptions {
                wait_render,
                topology_revision: None,
            },
        })
        .await
    }
}

#[tool_router]
impl Overlay {
    #[tool(description = "List monitors with id, position, logical_size, physical_size and scale_factor. Call this before drawing.")]
    async fn get_displays(&self) -> Reply {
        self.send(Command::GetDisplays).await
    }

    #[tool(
        description = "Draw a circle, or an ellipse when radius_y is set. x and y are the center. Example: {\"x\":820,\"y\":460,\"radius\":50,\"color\":\"#FF4444\",\"animation\":{\"type\":\"pulse\",\"duration_ms\":1000,\"repeat\":3}}"
    )]
    async fn draw_circle(&self, Parameters(a): Parameters<Circle>) -> Reply {
        let position = json!({ "x": a.x, "y": a.y });
        match a.radius_y {
            Some(ry) => {
                self.draw("ellipse", json!({ "position": position, "radius_x": a.radius, "radius_y": ry }), a.common)
                    .await
            }
            None => self.draw("circle", json!({ "position": position, "radius": a.radius }), a.common).await,
        }
    }

    #[tool(description = "Draw a rectangular outline. Example: {\"x\":800,\"y\":450,\"width\":150,\"height\":40,\"color\":\"red\"}")]
    async fn draw_rectangle(&self, Parameters(a): Parameters<Rectangle>) -> Reply {
        let kind = if a.rounded == Some(true) { "rounded_rectangle" } else { "rectangle" };
        self.draw(
            kind,
            json!({ "bounds": { "x": a.x, "y": a.y, "width": a.width, "height": a.height } }),
            a.common,
        )
        .await
    }

    #[tool(
        description = "Draw an arrow whose head is at 'to'. Example: {\"from\":{\"x\":100,\"y\":200},\"to\":{\"x\":500,\"y\":300},\"animation\":{\"type\":\"draw\",\"duration_ms\":600}}"
    )]
    async fn draw_arrow(&self, Parameters(a): Parameters<Line>) -> Reply {
        self.draw("arrow", json!({ "from": a.from, "to": a.to }), a.common).await
    }

    #[tool(description = "Draw a straight line between two points.")]
    async fn draw_line(&self, Parameters(a): Parameters<Line>) -> Reply {
        self.draw("line", json!({ "from": a.from, "to": a.to }), a.common).await
    }

    #[tool(description = "Draw a custom path through points: smoothed freehand, polyline or closed polygon.")]
    async fn draw_path(&self, Parameters(a): Parameters<PathArgs>) -> Reply {
        let kind = match a.kind {
            None | Some(PathKind::Freehand) => "path",
            Some(PathKind::Polyline) => "polyline",
            Some(PathKind::Polygon) => "polygon",
        };
        self.draw(kind, json!({ "points": a.points }), a.common).await
    }

    #[tool(description = "Show a text label with its top-left corner at x, y. Plain text, newlines allowed.")]
    async fn draw_text(&self, Parameters(a): Parameters<TextArgs>) -> Reply {
        self.draw("text", json!({ "position": { "x": a.x, "y": a.y }, "text": a.text }), a.common).await
    }

    #[tool(
        description = "Show a message bubble that points at an element. Best tool to explain something on screen. Example: {\"target\":{\"x\":800,\"y\":450,\"width\":150,\"height\":40},\"text\":\"Click here to sign in\"}"
    )]
    async fn draw_callout(&self, Parameters(a): Parameters<Callout>) -> Reply {
        self.draw("callout", json!({ "target": a.target, "text": a.text, "placement": a.placement }), a.common)
            .await
    }

    #[tool(description = "Highlight a region with a translucent marker color. Set shape to 'ellipse' for a round region.")]
    async fn highlight(&self, Parameters(a): Parameters<Region>) -> Reply {
        self.draw(
            "highlight",
            json!({ "bounds": { "x": a.x, "y": a.y, "width": a.width, "height": a.height }, "shape": a.shape }),
            a.common,
        )
        .await
    }

    #[tool(description = "Dim the whole display except one region, to direct all attention there.")]
    async fn spotlight(&self, Parameters(a): Parameters<Region>) -> Reply {
        self.draw(
            "spotlight",
            json!({ "bounds": { "x": a.x, "y": a.y, "width": a.width, "height": a.height }, "shape": a.shape }),
            a.common,
        )
        .await
    }

    #[tool(description = "Show a temporary notification in the top right corner. Example: {\"text\":\"Login test passed\",\"status\":\"success\"}")]
    async fn show_toast(&self, Parameters(a): Parameters<Toast>) -> Reply {
        self.draw("toast", json!({ "text": a.text, "status": a.status }), a.common).await
    }

    #[tool(description = "Show the current workflow step. Example: {\"step\":2,\"total\":5,\"text\":\"Enter the password\"}")]
    async fn show_step(&self, Parameters(a): Parameters<StepArgs>) -> Reply {
        self.draw(
            "step",
            json!({ "step": a.step, "total": a.total, "text": a.text, "position": a.position }),
            a.common,
        )
        .await
    }

    #[tool(description = "Show a progress bar. Change it later with update_annotation and {\"percent\":80}.")]
    async fn show_progress(&self, Parameters(a): Parameters<ProgressArgs>) -> Reply {
        self.draw("progress", json!({ "percent": a.percent, "text": a.text, "position": a.position }), a.common)
            .await
    }

    #[tool(
        description = "Create up to 100 annotations at once. If one is invalid nothing is drawn. Also gives access to every type: tooltip, badge, marker, ripple, pointer, pulsing_border. Example: {\"annotations\":[{\"type\":\"rectangle\",\"bounds\":{\"x\":800,\"y\":450,\"width\":150,\"height\":40}},{\"type\":\"text\",\"position\":{\"x\":800,\"y\":410},\"text\":\"Step 3\"}],\"duration_ms\":5000}"
    )]
    async fn draw_batch(&self, Parameters(a): Parameters<Batch>) -> Reply {
        let annotations = a.annotations.iter().map(|s| serde_json::to_value(s).unwrap_or_default()).collect();
        let options = WriteOptions {
            wait_render: a.wait_render == Some(true),
            topology_revision: None,
        };
        self.send(Command::Batch {
            annotations,
            session_id: a.session_id,
            duration_ms: a.duration_ms,
            options,
        })
        .await
    }

    #[tool(
        description = "Change an existing annotation. Example: {\"annotation_id\":\"ann_3\",\"patch\":{\"position\":{\"x\":300,\"y\":200}},\"transition_ms\":400}"
    )]
    async fn update_annotation(&self, Parameters(a): Parameters<Update>) -> Reply {
        let options = WriteOptions {
            wait_render: a.wait_render == Some(true),
            topology_revision: None,
        };
        self.send(Command::Update {
            id: a.annotation_id,
            patch: Value::Object(a.patch),
            transition_ms: a.transition_ms.unwrap_or(0),
            options,
        })
        .await
    }

    #[tool(description = "Remove one annotation by its annotation_id.")]
    async fn remove_annotation(&self, Parameters(a): Parameters<AnnotationId>) -> Reply {
        self.send(Command::Remove { id: a.annotation_id }).await
    }

    #[tool(description = "Clear annotations. Without arguments it clears only your own session.")]
    async fn clear_annotations(&self, Parameters(a): Parameters<Clear>) -> Reply {
        let scope = match a {
            Clear { all: Some(true), .. } => ClearScope::All,
            Clear { session_id: Some(s), .. } => ClearScope::Session(s),
            Clear { display_id: Some(d), .. } => ClearScope::Display(d),
            _ => ClearScope::Session(self.session.clone()),
        };
        self.send(Command::Clear { scope }).await
    }

    #[tool(description = "List active annotations, optionally for one session or display.")]
    async fn list_annotations(&self, Parameters(a): Parameters<Filter>) -> Reply {
        self.send(Command::List {
            session_id: a.session_id,
            display_id: a.display_id,
        })
        .await
    }

    #[tool(description = "Create a named session to group annotations. It ends after 30 idle minutes or with end_session.")]
    async fn create_session(&self, Parameters(a): Parameters<NewSession>) -> Reply {
        self.send(Command::CreateSession {
            session_id: a.session_id,
            bind_to_connection: false,
        })
        .await
    }

    #[tool(description = "End a session and remove its annotations.")]
    async fn end_session(&self, Parameters(a): Parameters<SessionId>) -> Reply {
        self.send(Command::EndSession { session_id: a.session_id }).await
    }

    #[tool(description = "Show whether the overlay is running, visible or paused, plus counts and version.")]
    async fn get_status(&self) -> Reply {
        self.send(Command::GetStatus).await
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Overlay {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("overlaykit", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }
}

pub async fn run(autostart: bool) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let overlay = Overlay {
        client: Arc::default(),
        session: format!("mcp-{}", std::process::id()),
        autostart,
        tool_router: Overlay::tool_router(),
    };
    overlay.serve(stdio()).await?.waiting().await?;
    Ok(())
}
