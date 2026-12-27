use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    pub width: f64,
    #[serde(default)]
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AnnotationType {
    Circle,
    Ellipse,
    Rectangle,
    RoundedRectangle,
    Line,
    Arrow,
    Polyline,
    Polygon,
    Path,
    Text,
    Tooltip,
    Callout,
    Toast,
    Badge,
    Step,
    Progress,
    Highlight,
    Spotlight,
    PulsingBorder,
    Ripple,
    Pointer,
    Marker,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CoordinateSpace {
    #[default]
    Logical,
    Physical,
    Normalized,
    Global,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Success,
    Warning,
    Error,
    Info,
    Loading,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Placement {
    Auto,
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RegionShape {
    Rectangle,
    Ellipse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AnimationType {
    FadeIn,
    FadeOut,
    Pulse,
    Bounce,
    ScaleIn,
    #[serde(alias = "animated_arrow", alias = "stroke")]
    Draw,
    Ripple,
}

fn animation_duration() -> u64 {
    1000
}

fn one() -> u32 {
    1
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Animation {
    #[serde(rename = "type")]
    pub kind: AnimationType,
    #[serde(default = "animation_duration")]
    pub duration_ms: u64,
    #[serde(default = "one")]
    #[schemars(description = "Number of repetitions. 0 repeats until the annotation expires.")]
    pub repeat: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arrowhead {
    #[serde(default)]
    pub start: bool,
    #[serde(default = "yes")]
    pub end: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
#[schemars(description = "Visual overrides. Colors accept CSS names, hex, rgb() and hsl().")]
pub struct Style {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stroke_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_weight: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_radius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dash: Option<Vec<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arrowhead: Option<Arrowhead>,
}

fn primary() -> String {
    "primary".into()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnnotationSpec {
    #[serde(rename = "type")]
    pub kind: AnnotationType,
    #[serde(default = "primary")]
    pub display_id: String,
    #[serde(default)]
    pub coordinate_space: CoordinateSpace,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Center of circle, ellipse, ripple, pointer and marker. Top-left of text, badge, step and progress.")]
    pub position: Option<Point>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Rectangle for rectangle, rounded_rectangle, highlight, spotlight, pulsing_border, or an ellipse box.")]
    pub bounds: Option<Rect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius_x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius_y: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Vertices for polyline, polygon and path.")]
    pub points: Option<Vec<Point>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Start of line and arrow.")]
    pub from: Option<Point>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "End of line and arrow.")]
    pub to: Option<Point>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Element a callout or tooltip points at.")]
    pub target: Option<Rect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<Placement>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Region shape for highlight and spotlight.")]
    pub shape: Option<RegionShape>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Status for toast, badge and marker.")]
    pub status: Option<Status>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Current step, starting at 1.")]
    pub step: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Progress from 0 to 100.")]
    pub percent: Option<f64>,
    #[serde(default)]
    pub style: Style,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
    #[serde(default)]
    pub z_index: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Lifetime in milliseconds. 0 keeps it until the session ends. Omit for the default.")]
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Display {
    pub id: String,
    pub name: String,
    pub primary: bool,
    pub position: Point,
    pub logical_size: Size,
    pub physical_size: Size,
    pub scale_factor: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GlobalUnit {
    PhysicalPixels,
    LogicalPoints,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Topology {
    pub topology_revision: u64,
    pub global_unit: GlobalUnit,
    pub displays: Vec<Display>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Annotation {
    pub id: String,
    pub created_at: u64,
    pub age_ms: u64,
    pub transition_ms: u64,
    pub version: u64,
    #[serde(flatten)]
    pub spec: AnnotationSpec,
}
