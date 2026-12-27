import type { Animation, Annotation, Point, Rect } from "./types";

export interface Motion {
  alpha: number;
  scale: number;
  dy: number;
  draw: number;
  ripple: number;
  active: boolean;
}

const LOOPING = new Set(["pulsing_border", "ripple", "pointer"]);

export const loops = (a: Annotation) => LOOPING.has(a.type) || a.status === "loading";

export function motion(a: Annotation, age: number, still: boolean): Motion {
  const m: Motion = { alpha: 1, scale: 1, dy: 0, draw: 1, ripple: -1, active: false };
  if (still) return m;
  m.active = loops(a);
  const n = a.animation;
  if (n) apply(m, n, a, age);
  return m;
}

function apply(m: Motion, n: Animation, a: Annotation, age: number) {
  if (n.type === "fade_out") {
    const start = a.duration_ms ? Math.max(0, a.duration_ms - n.duration_ms) : 0;
    const p = Math.min(1, Math.max(0, (age - start) / n.duration_ms));
    m.alpha = 1 - p;
    m.active ||= p < 1;
    return;
  }
  if (n.repeat && age >= n.duration_ms * n.repeat) return;
  m.active = true;
  const p = (age % n.duration_ms) / n.duration_ms;
  const wave = Math.sin(Math.PI * p);
  switch (n.type) {
    case "fade_in":
      m.alpha = p;
      break;
    case "pulse":
      m.scale = 1 + 0.08 * wave;
      m.alpha = 1 - 0.35 * wave;
      break;
    case "bounce":
      m.dy = -14 * Math.abs(Math.sin(2 * Math.PI * p)) * (1 - p);
      break;
    case "scale_in":
      m.scale = 1 + 2.7 * (p - 1) ** 3 + 1.7 * (p - 1) ** 2;
      m.alpha = Math.min(1, p * 3);
      break;
    case "draw":
      m.draw = 1 - (1 - p) ** 2;
      break;
    case "ripple":
      m.ripple = p;
      break;
  }
}

const mix = (a: number, b: number, t: number) => a + (b - a) * t;
const point = (a: Point, b: Point, t: number): Point => ({ x: mix(a.x, b.x, t), y: mix(a.y, b.y, t) });
const rect = (a: Rect, b: Rect, t: number): Rect => ({ ...point(a, b, t), width: mix(a.width, b.width, t), height: mix(a.height, b.height, t) });

export function blend(from: Annotation, to: Annotation, p: number): Annotation {
  const t = 1 - (1 - p) ** 3;
  const out = { ...to, style: { ...to.style } };
  for (const k of ["position", "from", "to"] as const) if (from[k] && to[k]) out[k] = point(from[k], to[k], t);
  for (const k of ["bounds", "target"] as const) if (from[k] && to[k]) out[k] = rect(from[k], to[k], t);
  for (const k of ["radius", "radius_x", "radius_y", "percent"] as const) {
    if (from[k] !== undefined && to[k] !== undefined) out[k] = mix(from[k], to[k], t);
  }
  const old = from.points;
  if (old && to.points?.length === old.length) out.points = to.points.map((q, i) => point(old[i]!, q, t));
  out.style.opacity = mix(from.style.opacity ?? 1, to.style.opacity ?? 1, t);
  return out;
}
