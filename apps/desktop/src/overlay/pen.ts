import { invoke } from "@tauri-apps/api/core";
import type { Annotation, Point } from "./types";

type Tool = "arrow" | "rectangle" | "ellipse" | "path" | "text";
type Sketch = (spec: Partial<Annotation> | undefined) => void;

const TOOLS: [Tool, string, string][] = [
  ["arrow", "KeyA", "Arrow (A)"],
  ["rectangle", "KeyR", "Rectangle (R)"],
  ["ellipse", "KeyO", "Oval (O)"],
  ["path", "KeyF", "Freehand (F)"],
  ["text", "KeyT", "Text (T)"],
];
const COLORS = ["#ff4444", "#facc15", "#22c55e", "#3b82f6", "#ffffff"];
const MAX_POINTS = 2000;

export function startPen(sketch: Sketch) {
  const canvas = document.querySelector("canvas")!;
  const bar = document.querySelector<HTMLElement>("#bar")!;
  let tool: Tool = "arrow";
  let color = COLORS[0]!;
  let on = false;
  let start: Point | undefined;
  let trail: Point[] = [];
  let input: HTMLTextAreaElement | undefined;

  const button = (text: string, pressed: () => boolean, act: () => void, swatch?: string) => {
    const b = document.createElement("button");
    b.textContent = text;
    if (swatch) {
      b.className = "color";
      b.style.background = swatch;
      b.ariaLabel = `Color ${swatch}`;
    }
    b.addEventListener("pointerdown", (e) => e.preventDefault());
    b.addEventListener("click", () => {
      act();
      refresh();
    });
    bar.append(b);
    return () => (b.ariaPressed = String(pressed()));
  };

  const undo = () => void invoke("draw_undo");
  const exit = () => void invoke("draw_exit");
  const marks = [
    ...TOOLS.map(([t, , name]) => button(name, () => tool === t, () => (tool = t))),
    ...COLORS.map((c) => button("", () => color === c, () => (color = c), c)),
    button("Undo", () => false, undo),
    button("Done (Esc)", () => false, exit),
  ];
  const refresh = () => marks.forEach((mark) => mark());

  const style = () => ({ stroke_color: color, stroke_width: 4 });

  function shape(a: Point, b: Point): Partial<Annotation> | undefined {
    if (tool === "path") return trail.length > 1 ? { type: "path", points: trail.slice(), style: style() } : undefined;
    if (Math.hypot(b.x - a.x, b.y - a.y) < 5) return undefined;
    if (tool === "arrow") return { type: "arrow", from: a, to: b, style: style() };
    const bounds = { x: Math.min(a.x, b.x), y: Math.min(a.y, b.y), width: Math.max(1, Math.abs(b.x - a.x)), height: Math.max(1, Math.abs(b.y - a.y)) };
    return { type: tool, bounds, style: style() };
  }

  async function save(spec: Partial<Annotation>) {
    try {
      await invoke("draw_create", { annotation: spec });
    } catch (error) {
      sketch(undefined);
      console.error(error);
    }
  }

  function closeText(keep: boolean) {
    const field = input;
    if (!field) return;
    input = undefined;
    const text = field.value.trim();
    const position = { x: field.offsetLeft, y: field.offsetTop };
    field.remove();
    if (keep && text) void save({ type: "text", position, text, style: { text_color: color } });
  }

  function openText(at: Point) {
    const field = document.createElement("textarea");
    field.rows = 1;
    field.maxLength = 2000;
    field.style.left = `${Math.min(at.x, innerWidth - 260)}px`;
    field.style.top = `${Math.min(at.y, innerHeight - 60)}px`;
    field.style.color = color;
    field.addEventListener("input", () => (field.rows = field.value.split("\n").length));
    document.body.append(field);
    input = field;
    field.focus();
  }

  canvas.addEventListener("pointerdown", (e) => {
    if (!on || e.button !== 0) return;
    e.preventDefault();
    if (input) {
      closeText(true);
      return;
    }
    const at = { x: e.clientX, y: e.clientY };
    if (tool === "text") {
      openText(at);
      return;
    }
    canvas.setPointerCapture(e.pointerId);
    start = at;
    trail = [at];
  });

  canvas.addEventListener("pointermove", (e) => {
    if (!start) return;
    if (tool === "path") {
      for (const p of e.getCoalescedEvents().concat(e)) {
        const last = trail.at(-1)!;
        if (trail.length < MAX_POINTS && Math.hypot(p.clientX - last.x, p.clientY - last.y) >= 3) trail.push({ x: p.clientX, y: p.clientY });
      }
    }
    sketch(shape(start, { x: e.clientX, y: e.clientY }));
  });

  canvas.addEventListener("pointerup", (e) => {
    if (!start) return;
    const spec = shape(start, { x: e.clientX, y: e.clientY });
    start = undefined;
    if (spec) void save(spec);
    else sketch(undefined);
  });

  canvas.addEventListener("pointercancel", () => {
    start = undefined;
    sketch(undefined);
  });

  addEventListener("keydown", (e) => {
    if (!on || e.isComposing) return;
    if (input) {
      if (e.code === "Escape") closeText(false);
      else if (e.key === "Enter" && !e.shiftKey) {
        e.preventDefault();
        closeText(true);
      }
      return;
    }
    if (e.code === "Escape") exit();
    else if (e.code === "KeyZ" && (e.ctrlKey || e.metaKey)) undo();
    else if (!e.ctrlKey && !e.metaKey && !e.altKey && !start) {
      tool = TOOLS.find(([, code]) => code === e.code)?.[0] ?? tool;
      color = COLORS[Number(/^(?:Digit|Numpad)(\d)$/.exec(e.code)?.[1] ?? 0) - 1] ?? color;
      refresh();
    }
    e.preventDefault();
  });

  return {
    sketching: () => start !== undefined,
    toggle(next: boolean) {
      if (on && !next) {
        closeText(true);
        start = undefined;
        sketch(undefined);
      }
      on = next;
      bar.hidden = !on;
      document.body.classList.toggle("drawing", on);
      refresh();
    },
  };
}
