import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { blend, motion } from "./animate";
import { startPen } from "./pen";
import { build, dim, ringAround, type Env } from "./draw";
import type { Annotation, Frame, Item, Rect, Scene } from "./types";

interface Live {
  key: string;
  spec: Annotation;
  previous?: Annotation;
  changed: number;
  born: number;
  item: Item;
  active: boolean;
}

const canvas = document.querySelector("canvas")!;
const g = canvas.getContext("2d")!;
const calm = matchMedia("(prefers-reduced-motion: reduce)");
let scene: Scene | undefined;
let base: Annotation[] = [];
let preview: Annotation | undefined;
let live = new Map<string, Live>();
let dirty: Rect | undefined;
let queued = false;
let last = 0;
let acknowledged = 0;

const still = () => scene!.animations !== "on" || calm.matches;
const everything = (): Rect => ({ x: 0, y: 0, width: innerWidth, height: innerHeight });

function mark(r: Rect) {
  if (!dirty) {
    dirty = { ...r };
    return;
  }
  const x = Math.min(dirty.x, r.x);
  const y = Math.min(dirty.y, r.y);
  dirty = {
    x,
    y,
    width: Math.max(dirty.x + dirty.width, r.x + r.width) - x,
    height: Math.max(dirty.y + dirty.height, r.y + r.height) - y,
  };
}

const environment = (): Env => ({ g, width: innerWidth, height: innerHeight, scene: scene!, toastY: 24 });

function apply(next: Scene, force = false) {
  if (scene && next.revision < scene.revision) return;
  scene = next;
  const now = performance.now();
  const env = environment();
  const defaults = [next.stroke_color, next.stroke_width, next.font_size, next.animations].join();
  const updated = new Map<string, Live>();
  for (const spec of next.annotations) {
    const { age_ms, ...rest } = spec;
    const old = live.get(spec.id);
    const y = env.toastY;
    const item = build(spec, env);
    const key = JSON.stringify(rest) + defaults + (spec.type === "toast" ? y : "");
    if (old && old.key === key && !force) {
      updated.set(spec.id, old);
      continue;
    }
    if (old) mark(old.item.box);
    mark(item.box);
    const moving = old && old.spec.version !== spec.version && spec.transition_ms > 0 && !still();
    updated.set(spec.id, { key, spec, previous: moving ? old.spec : undefined, changed: now, born: now - age_ms, item, active: true });
  }
  for (const [id, old] of live) if (!updated.has(id)) mark(old.item.box);
  live = updated;
  schedule();
}

function receive(next: Scene) {
  base = next.annotations;
  if (!pen.sketching()) preview = undefined;
  apply(preview ? { ...next, annotations: [...base, preview] } : next);
}

function sketch(spec: Partial<Annotation> | undefined) {
  if (!scene) return;
  preview = spec && ({ id: "sketch", age_ms: 0, transition_ms: 0, version: 0, z_index: 0, duration_ms: 0, style: {}, ...spec } as Annotation);
  apply({ ...scene, annotations: preview ? [...base, preview] : base });
}

const pen = startPen(sketch);

function schedule() {
  if (queued) return;
  queued = true;
  requestAnimationFrame(frame);
}

function overlaps(a: Rect, b: Rect) {
  return a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height;
}

function frame(now: number) {
  queued = false;
  if (!scene) return;
  const fresh = acknowledged !== scene.revision;
  if (!fresh && now - last < 1000 / scene.max_fps - 2) {
    schedule();
    return;
  }
  last = now;
  const time = performance.now();
  const quiet = still();
  const env = environment();
  let running = false;
  for (const l of live.values()) {
    if (l.previous) {
      const p = (time - l.changed) / l.spec.transition_ms;
      mark(l.item.box);
      l.item = build(p < 1 ? blend(l.previous, l.spec, p) : l.spec, env);
      if (p >= 1) l.previous = undefined;
      l.active = true;
    }
    if (l.active) mark(l.item.box);
    l.active = l.previous !== undefined || motion(l.spec, time - l.born, quiet).active;
    running ||= l.active;
  }
  if (dirty) {
    const x = Math.floor(dirty.x);
    const y = Math.floor(dirty.y);
    const area = { x, y, width: Math.ceil(dirty.x + dirty.width) - x, height: Math.ceil(dirty.y + dirty.height) - y };
    dirty = undefined;
    paint(area, time, quiet, env);
  }
  if (fresh) {
    acknowledged = scene.revision;
    void invoke("rendered", { revision: acknowledged });
  }
  if (running) schedule();
}

function paint(area: Rect, time: number, quiet: boolean, env: Env) {
  g.save();
  g.beginPath();
  g.rect(area.x, area.y, area.width, area.height);
  g.clip();
  g.clearRect(area.x, area.y, area.width, area.height);
  const all = [...live.values()];
  const spots = all.filter((l) => l.spec.type === "spotlight");
  if (spots.length) {
    g.save();
    const strongest = Math.max(...spots.map((l) => (l.spec.style.opacity ?? 1) * motion(l.spec, time - l.born, quiet).alpha));
    g.globalAlpha = strongest;
    dim(g, spots[0]!.spec, env.width, env.height);
    g.restore();
  }
  for (const l of [...spots, ...all.filter((l) => l.spec.type !== "spotlight")]) {
    if (!overlaps(l.item.box, area)) continue;
    const age = time - l.born;
    const m = motion(l.spec, age, quiet);
    const f: Frame = { g, age, draw: m.draw, still: quiet };
    const spot = l.spec.type === "spotlight";
    g.save();
    if (!spot) g.globalAlpha = Math.max(0, (l.spec.style.opacity ?? 1) * m.alpha);
    if (!spot && (m.scale !== 1 || m.dy)) {
      const { x, y } = l.item.center;
      g.translate(x, y + m.dy);
      g.scale(m.scale, m.scale);
      g.translate(-x, -y);
    }
    l.item.paint(f);
    if (m.ripple >= 0) ringAround(f, l.item, l.spec, env, m.ripple);
    g.restore();
  }
  g.restore();
}

function resize() {
  const ratio = devicePixelRatio;
  canvas.width = Math.round(innerWidth * ratio);
  canvas.height = Math.round(innerHeight * ratio);
  g.setTransform(ratio, 0, 0, ratio, 0, 0);
  if (!scene) return;
  const time = performance.now();
  const aged = [...live.values()].map((l) => ({ ...l.spec, age_ms: time - l.born }));
  mark(everything());
  apply({ ...scene, annotations: aged }, true);
}

addEventListener("resize", resize);
calm.addEventListener("change", resize);
resize();
await getCurrentWebviewWindow().listen<Scene>("scene", (event) => receive(event.payload));
await getCurrentWebviewWindow().listen<boolean>("draw", (event) => pen.toggle(event.payload));
const first = await invoke<Scene | null>("snapshot");
if (first) receive(first);
