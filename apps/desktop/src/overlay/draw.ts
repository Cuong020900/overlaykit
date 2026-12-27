import type { Annotation, Frame, Item, Placement, Point, Rect, Scene, Status } from "./types";

const STATUS: Record<Status, string> = { success: "#22c55e", warning: "#f59e0b", error: "#ef4444", info: "#3b82f6", loading: "#3b82f6" };
const PANEL = "#172033f2";
const FAMILY = '"Segoe UI", system-ui, -apple-system, "Helvetica Neue", sans-serif';
const MARGIN = 12;

export interface Env {
  g: CanvasRenderingContext2D;
  width: number;
  height: number;
  scene: Scene;
  toastY: number;
}

const clamp = (v: number, min: number, max: number) => Math.max(min, Math.min(v, Math.max(min, max)));
const centerOf = (r: Rect): Point => ({ x: r.x + r.width / 2, y: r.y + r.height / 2 });
const grow = (r: Rect, by: number): Rect => ({ x: r.x - by, y: r.y - by, width: r.width + by * 2, height: r.height + by * 2 });

function hull(points: Point[]): Rect {
  let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const p of points) {
    x0 = Math.min(x0, p.x);
    y0 = Math.min(y0, p.y);
    x1 = Math.max(x1, p.x);
    y1 = Math.max(y1, p.y);
  }
  return { x: x0, y: y0, width: x1 - x0, height: y1 - y0 };
}

const colorOf = (a: Annotation, env: Env) => a.style.stroke_color ?? (a.status ? STATUS[a.status] : env.scene.stroke_color);
const widthOf = (a: Annotation, env: Env) => a.style.stroke_width ?? env.scene.stroke_width;

function item(bounds: Rect, pad: number, paint: Item["paint"]): Item {
  const swell = Math.max(bounds.width, bounds.height) * 0.1;
  return { box: grow(bounds, pad + swell + 24), center: centerOf(bounds), paint };
}

function shadow(g: CanvasRenderingContext2D, on: boolean) {
  g.shadowColor = on ? "rgba(0,0,0,0.45)" : "transparent";
  g.shadowBlur = on ? 14 : 0;
  g.shadowOffsetY = on ? 4 : 0;
}

function stroke(f: Frame, a: Annotation, env: Env, path: Path2D, length: number) {
  const { g } = f;
  shadow(g, a.style.shadow ?? false);
  if (a.style.fill_color) {
    g.fillStyle = a.style.fill_color;
    g.fill(path);
  }
  const width = widthOf(a, env);
  if (!width) return;
  g.lineWidth = width;
  g.lineCap = "round";
  g.lineJoin = "round";
  g.strokeStyle = colorOf(a, env);
  g.setLineDash(f.draw < 1 ? [length * f.draw, length * 2] : (a.style.dash ?? []));
  g.stroke(path);
  g.setLineDash([]);
}

function ellipse(a: Annotation, env: Env): Item {
  const b = a.bounds;
  const c = b ? centerOf(b) : a.position!;
  const rx = b ? b.width / 2 : (a.radius_x ?? a.radius!);
  const ry = b ? b.height / 2 : (a.radius_y ?? a.radius!);
  const path = new Path2D();
  path.ellipse(c.x, c.y, rx, ry, 0, -Math.PI / 2, Math.PI * 1.5);
  const length = 2 * Math.PI * Math.max(rx, ry);
  return item({ x: c.x - rx, y: c.y - ry, width: rx * 2, height: ry * 2 }, widthOf(a, env), (f) => stroke(f, a, env, path, length));
}

function regionPath(a: Annotation, radius: number): Path2D {
  const b = a.bounds!;
  const path = new Path2D();
  if (a.shape === "ellipse") {
    const c = centerOf(b);
    path.ellipse(c.x, c.y, b.width / 2, b.height / 2, 0, 0, Math.PI * 2);
  } else path.roundRect(b.x, b.y, b.width, b.height, a.style.border_radius ?? radius);
  return path;
}

function rectangle(a: Annotation, env: Env): Item {
  const b = a.bounds!;
  const path = regionPath(a, a.type === "rounded_rectangle" ? 12 : 0);
  return item(b, widthOf(a, env), (f) => stroke(f, a, env, path, 2 * (b.width + b.height)));
}

function head(g: CanvasRenderingContext2D, tip: Point, angle: number, size: number) {
  g.beginPath();
  g.moveTo(tip.x, tip.y);
  g.lineTo(tip.x - size * Math.cos(angle - 0.45), tip.y - size * Math.sin(angle - 0.45));
  g.lineTo(tip.x - size * Math.cos(angle + 0.45), tip.y - size * Math.sin(angle + 0.45));
  g.closePath();
  g.fill();
}

function line(a: Annotation, env: Env): Item {
  const from = a.from!;
  const to = a.to!;
  const width = widthOf(a, env);
  const heads = a.style.arrowhead ?? { start: false, end: a.type === "arrow" };
  const length = Math.hypot(to.x - from.x, to.y - from.y);
  const size = Math.min(heads.size ?? 10 + width * 2.5, length || 1);
  const angle = Math.atan2(to.y - from.y, to.x - from.x);
  return item(hull([from, to]), width + size, (f) => {
    const { g } = f;
    const reach = length * f.draw;
    const at = (d: number): Point => ({ x: from.x + Math.cos(angle) * d, y: from.y + Math.sin(angle) * d });
    const tip = at(reach);
    const a0 = at(heads.start ? Math.min(size * 0.8, reach) : 0);
    const a1 = at(heads.end ? Math.max(0, reach - size * 0.8) : reach);
    const path = new Path2D();
    path.moveTo(a0.x, a0.y);
    path.lineTo(a1.x, a1.y);
    stroke({ ...f, draw: 1 }, a, env, path, length);
    g.fillStyle = colorOf(a, env);
    if (heads.end) head(g, tip, angle, size);
    if (heads.start) head(g, from, angle + Math.PI, size);
  });
}

function points(a: Annotation, env: Env): Item {
  const p = a.points!;
  const path = new Path2D();
  path.moveTo(p[0]!.x, p[0]!.y);
  let length = 0;
  for (let i = 1; i < p.length; i++) {
    const [u, v] = [p[i - 1]!, p[i]!];
    length += Math.hypot(v.x - u.x, v.y - u.y);
    if (a.type === "path" && i < p.length - 1) path.quadraticCurveTo(v.x, v.y, (v.x + p[i + 1]!.x) / 2, (v.y + p[i + 1]!.y) / 2);
    else path.lineTo(v.x, v.y);
  }
  if (a.type === "polygon") {
    path.closePath();
    length += Math.hypot(p[0]!.x - p.at(-1)!.x, p[0]!.y - p.at(-1)!.y);
  }
  return item(hull(p), widthOf(a, env), (f) => stroke(f, a, env, path, length));
}

interface Block {
  lines: string[];
  font: string;
  size: number;
  pad: number;
  width: number;
  height: number;
}

function layout(text: string, a: Annotation, env: Env, maximum: number, bold = 500): Block {
  const size = a.style.font_size ?? env.scene.font_size;
  const font = `${a.style.font_weight ?? bold} ${size}px ${FAMILY}`;
  const { g } = env;
  g.font = font;
  const limit = Math.max(maximum, size * 4);
  const lines: string[] = [];
  for (const paragraph of text.split(/\r?\n/)) {
    let current = "";
    for (const word of paragraph.split(" ")) {
      const next = current ? `${current} ${word}` : word;
      if (g.measureText(next).width <= limit) {
        current = next;
        continue;
      }
      if (current) lines.push(current);
      current = "";
      for (const c of word) {
        if (current && g.measureText(current + c).width > limit) {
          lines.push(current);
          current = "";
        }
        current += c;
      }
    }
    lines.push(current);
  }
  const pad = a.style.padding ?? Math.round(size * 0.6);
  const width = Math.max(...lines.map((l) => g.measureText(l).width));
  return { lines, font, size, pad, width, height: lines.length * size * 1.35 };
}

function write(g: CanvasRenderingContext2D, b: Block, x: number, y: number, color: string) {
  shadow(g, false);
  g.font = b.font;
  g.fillStyle = color;
  g.textAlign = "left";
  g.textBaseline = "middle";
  b.lines.forEach((l, i) => g.fillText(l, x, y + (i + 0.5) * b.size * 1.35));
}

function panel(g: CanvasRenderingContext2D, a: Annotation, r: Rect, fill: string, border?: string, radius = 8) {
  shadow(g, a.style.shadow ?? true);
  g.beginPath();
  g.roundRect(r.x, r.y, r.width, r.height, a.style.border_radius ?? radius);
  g.fillStyle = a.style.background_color ?? fill;
  g.fill();
  shadow(g, false);
  if (border) {
    g.strokeStyle = border;
    g.lineWidth = a.style.stroke_width ?? 2;
    if (g.lineWidth) g.stroke();
  }
}

function label(a: Annotation, env: Env): Item {
  const p = a.position!;
  const badge = a.type === "badge";
  const b = layout(a.text!, a, env, 360, badge ? 600 : 500);
  const icon = badge && a.status ? b.size * 1.4 : 0;
  const r = { x: p.x, y: p.y, width: b.width + b.pad * 2 + icon, height: b.height + b.pad * (badge ? 1 : 1.4) };
  const accent = colorOf(a, env);
  return item(r, 4, (f) => {
    panel(f.g, a, r, badge ? accent : PANEL, undefined, badge ? r.height / 2 : 8);
    const color = a.style.text_color ?? (badge ? "#ffffff" : (a.style.stroke_color ?? "#ffffff"));
    if (icon) symbol(f, a.status!, { x: r.x + b.pad + b.size * 0.5, y: r.y + r.height / 2 }, b.size * 0.5, color);
    write(f.g, b, r.x + b.pad + icon, r.y + (r.height - b.height) / 2, color);
  });
}

function bubble(a: Annotation, env: Env): Item {
  const t = a.target!;
  const callout = a.type === "callout";
  const b = layout(a.text!, a, env, 360);
  const w = b.width + b.pad * 2;
  const h = b.height + b.pad * 1.6;
  const gap = callout ? 18 : 10;
  const c = centerOf(t);
  const spots: Record<Exclude<Placement, "auto">, Point> = {
    bottom: { x: c.x - w / 2, y: t.y + t.height + gap },
    top: { x: c.x - w / 2, y: t.y - gap - h },
    right: { x: t.x + t.width + gap, y: c.y - h / 2 },
    left: { x: t.x - gap - w, y: c.y - h / 2 },
  };
  const fits = (p: Point) => p.x >= MARGIN && p.y >= MARGIN && p.x + w <= env.width - MARGIN && p.y + h <= env.height - MARGIN;
  const roomy = (side: keyof typeof spots) => {
    const p = spots[side];
    return side === "top" || side === "bottom" ? p.y >= MARGIN && p.y + h <= env.height - MARGIN : p.x >= MARGIN && p.x + w <= env.width - MARGIN;
  };
  const order = ["bottom", "top", "right", "left"] as const;
  const wanted = a.placement && a.placement !== "auto" ? a.placement : undefined;
  const side = wanted && roomy(wanted) ? wanted : (order.find((s) => fits(spots[s])) ?? order.find(roomy) ?? "bottom");
  const r = {
    x: clamp(spots[side].x, MARGIN, env.width - w - MARGIN),
    y: clamp(spots[side].y, MARGIN, env.height - h - MARGIN),
    width: w,
    height: h,
  };
  const vertical = side === "top" || side === "bottom";
  const half = callout ? 9 : 6;
  const tip = {
    x: vertical ? c.x : side === "right" ? t.x + t.width + 2 : t.x - 2,
    y: vertical ? (side === "bottom" ? t.y + t.height + 2 : t.y - 2) : c.y,
  };
  const base = {
    x: vertical ? clamp(c.x, r.x + half + 8, r.x + w - half - 8) : side === "right" ? r.x : r.x + w,
    y: vertical ? (side === "bottom" ? r.y : r.y + h) : clamp(c.y, r.y + half + 4, r.y + h - half - 4),
  };
  const accent = a.style.stroke_color ?? (callout ? "#3b82f6" : undefined);
  const fill = a.style.background_color ?? PANEL;
  return item(hull([{ x: r.x, y: r.y }, { x: r.x + w, y: r.y + h }, tip]), 4, ({ g }) => {
    panel(g, a, r, PANEL, accent);
    const [dx, dy] = vertical ? [half, 0] : [0, half];
    const inset = (a.style.stroke_width ?? 2) / 2 + 0.5;
    const inward = { x: vertical ? 0 : side === "right" ? inset : -inset, y: vertical ? (side === "bottom" ? inset : -inset) : 0 };
    if (accent) {
      g.beginPath();
      g.moveTo(base.x - dx, base.y - dy);
      g.lineTo(tip.x, tip.y);
      g.lineTo(base.x + dx, base.y + dy);
      g.stroke();
    }
    g.save();
    g.globalCompositeOperation = accent ? "destination-out" : "source-over";
    g.beginPath();
    g.moveTo(base.x - dx + inward.x, base.y - dy + inward.y);
    g.lineTo(tip.x, tip.y);
    g.lineTo(base.x + dx + inward.x, base.y + dy + inward.y);
    g.closePath();
    if (accent) {
      g.fillStyle = "#000";
      g.fill();
      g.globalCompositeOperation = "source-over";
    }
    g.fillStyle = fill;
    g.fill();
    g.restore();
    write(g, b, r.x + b.pad, r.y + b.pad * 0.8, a.style.text_color ?? "#ffffff");
  });
}

function symbol(f: Frame, status: Status, c: Point, r: number, color: string) {
  const { g } = f;
  g.strokeStyle = color;
  g.fillStyle = color;
  g.lineWidth = Math.max(1.5, r * 0.24);
  g.lineCap = "round";
  g.lineJoin = "round";
  g.beginPath();
  if (status === "success") {
    g.moveTo(c.x - r * 0.55, c.y + r * 0.05);
    g.lineTo(c.x - r * 0.12, c.y + r * 0.48);
    g.lineTo(c.x + r * 0.6, c.y - r * 0.42);
  } else if (status === "error") {
    const d = r * 0.45;
    g.moveTo(c.x - d, c.y - d);
    g.lineTo(c.x + d, c.y + d);
    g.moveTo(c.x + d, c.y - d);
    g.lineTo(c.x - d, c.y + d);
  } else if (status === "loading") {
    const start = f.still ? 0 : (f.age / 900) * Math.PI * 2;
    g.arc(c.x, c.y, r * 0.62, start, start + Math.PI * 1.4);
  } else {
    const flip = status === "info" ? -1 : 1;
    g.moveTo(c.x, c.y - r * 0.55 * flip);
    g.lineTo(c.x, c.y + r * 0.12 * flip);
    g.moveTo(c.x, c.y + r * 0.55 * flip);
    g.lineTo(c.x, c.y + r * 0.56 * flip);
  }
  g.stroke();
}

function marker(a: Annotation, env: Env): Item {
  const p = a.position!;
  const r = a.radius ?? 16;
  const status = a.status ?? "success";
  const fill = a.style.fill_color ?? a.style.stroke_color ?? STATUS[status];
  const b = a.text ? layout(a.text, a, env, 300) : undefined;
  const text = b && { x: p.x + r + 8, y: p.y - b.height / 2 - b.pad * 0.5, width: b.width + b.pad * 2, height: b.height + b.pad };
  const box = { x: p.x - r, y: p.y - r, width: r * 2, height: r * 2 };
  const all = text ? hull([box, { x: box.x + r * 2, y: box.y + r * 2 }, text, { x: text.x + text.width, y: text.y + text.height }]) : box;
  return item(all, 6, (f) => {
    const { g } = f;
    shadow(g, a.style.shadow ?? true);
    g.fillStyle = fill;
    g.beginPath();
    g.arc(p.x, p.y, r, 0, Math.PI * 2);
    g.fill();
    shadow(g, false);
    symbol(f, status, p, r * 0.85, "#ffffff");
    if (b && text) {
      panel(g, a, text, PANEL);
      write(g, b, text.x + b.pad, text.y + b.pad * 0.5, a.style.text_color ?? "#ffffff");
    }
  });
}

function toast(a: Annotation, env: Env): Item {
  const status = a.status ?? "info";
  const accent = a.style.stroke_color ?? STATUS[status];
  const b = layout(a.text!, a, env, 320);
  const icon = b.size * 1.9;
  const w = b.width + b.pad * 2 + icon + 6;
  const h = b.height + b.pad * 2;
  const at = a.position ?? { x: env.width - w - 24, y: env.toastY };
  if (!a.position) env.toastY += h + 12;
  const r = { x: at.x, y: at.y, width: w, height: h };
  return item(r, 8, (f) => {
    const { g } = f;
    panel(g, a, r, PANEL, undefined, 10);
    g.save();
    g.beginPath();
    g.roundRect(r.x, r.y, r.width, r.height, a.style.border_radius ?? 10);
    g.clip();
    g.fillStyle = accent;
    g.fillRect(r.x, r.y, 5, r.height);
    g.restore();
    symbol(f, status, { x: r.x + 6 + b.pad + b.size * 0.6, y: r.y + r.height / 2 }, b.size * 0.75, accent);
    write(g, b, r.x + 6 + b.pad + icon, r.y + b.pad, a.style.text_color ?? "#ffffff");
  });
}

function bar(a: Annotation, env: Env): Item {
  const isStep = a.type === "step";
  const accent = a.style.stroke_color ?? STATUS[a.status ?? "info"];
  const percent = isStep ? (a.step! / a.total!) * 100 : a.percent!;
  const title = isStep ? `Step ${a.step} of ${a.total}` : `${Math.round(percent)}%`;
  const b = layout(a.text ? `${title}  ${a.text}` : title, a, env, 420, 600);
  const w = Math.max(b.width, 280) + b.pad * 2;
  const h = b.height + b.pad * 2 + 14;
  const at = a.position ?? { x: (env.width - w) / 2, y: env.height - h - (isStep ? 150 : 70) };
  const r = { x: at.x, y: at.y, width: w, height: h };
  return item(r, 8, ({ g }) => {
    panel(g, a, r, PANEL, undefined, 10);
    write(g, b, r.x + b.pad, r.y + b.pad, a.style.text_color ?? "#ffffff");
    const y = r.y + h - b.pad - 6;
    const inner = w - b.pad * 2;
    const cells = isStep && a.total! <= 12 ? a.total! : 1;
    const gap = cells > 1 ? 5 : 0;
    const cell = (inner - gap * (cells - 1)) / cells;
    for (let i = 0; i < cells; i++) {
      const x = r.x + b.pad + i * (cell + gap);
      const filled = cells > 1 ? Number(i < a.step!) : percent / 100;
      g.fillStyle = "#ffffff33";
      g.beginPath();
      g.roundRect(x, y, cell, 6, 3);
      g.fill();
      if (!filled) continue;
      g.fillStyle = accent;
      g.beginPath();
      g.roundRect(x, y, cell * filled, 6, 3);
      g.fill();
    }
  });
}

function highlight(a: Annotation): Item {
  const path = regionPath(a, 4);
  const color = a.style.stroke_color ?? "#facc15";
  return item(a.bounds!, 6, ({ g }) => {
    if (a.style.fill_color) {
      g.fillStyle = a.style.fill_color;
      g.fill(path);
    } else {
      g.save();
      g.globalAlpha *= 0.3;
      g.fillStyle = color;
      g.fill(path);
      g.restore();
    }
    g.strokeStyle = color;
    g.lineWidth = a.style.stroke_width ?? 2;
    if (g.lineWidth) g.stroke(path);
  });
}

function pulsing(a: Annotation, env: Env): Item {
  const b = a.bounds!;
  const width = widthOf(a, env);
  const color = colorOf(a, env);
  return item(b, width + 20, (f) => {
    const { g } = f;
    const p = f.still ? 0 : (f.age % 1400) / 1400;
    g.strokeStyle = color;
    g.lineWidth = width;
    g.stroke(regionPath(a, 6));
    if (f.still) return;
    const outer = grow(b, p * 16);
    g.save();
    g.globalAlpha *= 1 - p;
    g.stroke(regionPath({ ...a, bounds: outer, style: { ...a.style, border_radius: (a.style.border_radius ?? 6) + p * 16 } }, 6));
    g.restore();
  });
}

function rings(g: CanvasRenderingContext2D, c: Point, radius: number, p: number, color: string, width: number) {
  g.save();
  const base = g.globalAlpha;
  g.strokeStyle = color;
  g.lineWidth = width;
  for (const shift of [0, 0.5]) {
    const q = (p + shift) % 1;
    g.globalAlpha = base * (1 - q);
    g.beginPath();
    g.arc(c.x, c.y, radius * q, 0, Math.PI * 2);
    g.stroke();
  }
  g.restore();
}

function ripple(a: Annotation, env: Env): Item {
  const c = a.position!;
  const r = a.radius ?? 48;
  return item({ x: c.x - r, y: c.y - r, width: r * 2, height: r * 2 }, 6, (f) => {
    rings(f.g, c, r, f.still ? 0.6 : (f.age % 1400) / 1400, colorOf(a, env), widthOf(a, env));
  });
}

function pointer(a: Annotation, env: Env): Item {
  const p = a.position!;
  const color = a.style.fill_color ?? colorOf(a, env);
  const s = a.radius ?? 28;
  const b = a.text ? layout(a.text, a, env, 300) : undefined;
  const text = b && { x: p.x + s * 1.1, y: p.y + s * 0.9, width: b.width + b.pad * 2, height: b.height + b.pad };
  const corners = [p, { x: p.x - s, y: p.y - s }, { x: p.x + s, y: p.y + s * 1.4 }];
  if (text) corners.push({ x: text.x + text.width, y: text.y + text.height });
  return item(hull(corners), 10, (f) => {
    const { g } = f;
    const shift = f.still ? 0 : 5 * Math.abs(Math.sin(f.age / 280));
    if (!f.still) rings(g, p, s, (f.age % 1400) / 1400, color, 2);
    g.save();
    g.translate(p.x + shift, p.y + shift);
    g.scale(s / 28, s / 28);
    shadow(g, a.style.shadow ?? true);
    g.beginPath();
    for (const [x, y] of [[0, 0], [0, 26], [7, 20], [12, 31], [17, 29], [12, 18], [21, 18]] as const) g.lineTo(x, y);
    g.closePath();
    g.fillStyle = color;
    g.fill();
    shadow(g, false);
    g.strokeStyle = "#ffffff";
    g.lineWidth = 2;
    g.lineJoin = "round";
    g.stroke();
    g.restore();
    if (b && text) {
      panel(g, a, text, PANEL);
      write(g, b, text.x + b.pad, text.y + b.pad * 0.5, a.style.text_color ?? "#ffffff");
    }
  });
}

function spotlight(a: Annotation, env: Env): Item {
  const path = regionPath(a, 8);
  const full = { x: 0, y: 0, width: env.width, height: env.height };
  return {
    box: full,
    center: centerOf(a.bounds!),
    paint: ({ g }) => {
      g.globalCompositeOperation = "destination-out";
      g.fillStyle = "#000";
      g.fill(path);
      g.globalCompositeOperation = "source-over";
      if (!a.style.stroke_color) return;
      g.strokeStyle = a.style.stroke_color;
      g.lineWidth = widthOf(a, env);
      g.stroke(path);
    },
  };
}

export function dim(g: CanvasRenderingContext2D, a: Annotation, width: number, height: number) {
  g.fillStyle = a.style.background_color ?? "rgba(0,0,0,0.6)";
  g.fillRect(0, 0, width, height);
}

export function ringAround(f: Frame, it: Item, a: Annotation, env: Env, p: number) {
  rings(f.g, it.center, Math.max(24, Math.min(it.box.width, it.box.height) / 2), p, colorOf(a, env), widthOf(a, env));
}

const BUILD: Record<Annotation["type"], (a: Annotation, env: Env) => Item> = {
  circle: ellipse,
  ellipse,
  rectangle,
  rounded_rectangle: rectangle,
  line,
  arrow: line,
  polyline: points,
  polygon: points,
  path: points,
  text: label,
  badge: label,
  tooltip: bubble,
  callout: bubble,
  toast,
  step: bar,
  progress: bar,
  highlight,
  spotlight,
  pulsing_border: pulsing,
  ripple,
  pointer,
  marker,
};

export const build = (a: Annotation, env: Env): Item => BUILD[a.type](a, env);
