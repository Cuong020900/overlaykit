export interface Point {
  x: number;
  y: number;
}

export interface Rect extends Point {
  width: number;
  height: number;
}

export type Status = "success" | "warning" | "error" | "info" | "loading";
export type Placement = "auto" | "top" | "bottom" | "left" | "right";
export type AnimationType = "fade_in" | "fade_out" | "pulse" | "bounce" | "scale_in" | "draw" | "ripple";

export interface Animation {
  type: AnimationType;
  duration_ms: number;
  repeat: number;
}

export interface Style {
  stroke_color?: string;
  fill_color?: string;
  text_color?: string;
  background_color?: string;
  stroke_width?: number;
  opacity?: number;
  font_size?: number;
  font_weight?: number;
  border_radius?: number;
  padding?: number;
  shadow?: boolean;
  dash?: number[];
  arrowhead?: { start: boolean; end: boolean; size?: number };
}

export type Kind =
  | "circle" | "ellipse" | "rectangle" | "rounded_rectangle" | "line" | "arrow" | "polyline" | "polygon" | "path"
  | "text" | "tooltip" | "callout" | "toast" | "badge" | "step" | "progress"
  | "highlight" | "spotlight" | "pulsing_border" | "ripple" | "pointer" | "marker";

export interface Annotation {
  id: string;
  age_ms: number;
  transition_ms: number;
  version: number;
  type: Kind;
  position?: Point;
  bounds?: Rect;
  radius?: number;
  radius_x?: number;
  radius_y?: number;
  points?: Point[];
  from?: Point;
  to?: Point;
  target?: Rect;
  placement?: Placement;
  shape?: "rectangle" | "ellipse";
  text?: string;
  status?: Status;
  step?: number;
  total?: number;
  percent?: number;
  style: Style;
  animation?: Animation;
  z_index: number;
  duration_ms: number;
}

export interface Scene {
  revision: number;
  animations: "on" | "reduced" | "off";
  max_fps: number;
  stroke_color: string;
  stroke_width: number;
  font_size: number;
  annotations: Annotation[];
}

export interface Frame {
  g: CanvasRenderingContext2D;
  age: number;
  draw: number;
  still: boolean;
}

export interface Item {
  box: Rect;
  center: Point;
  paint(f: Frame): void;
}
