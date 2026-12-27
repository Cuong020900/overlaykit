import { invoke } from "@tauri-apps/api/core";

type Settings = Record<string, string | number | boolean>;
interface View {
  settings: Settings;
  start_at_login: boolean;
  problems: string[];
}

const form = document.querySelector("form")!;
const message = document.querySelector<HTMLElement>("#message")!;
let current: Settings = {};

const field = (name: string) => form.elements.namedItem(name) as HTMLInputElement | HTMLSelectElement | null;

function fill(view: View) {
  current = view.settings;
  for (const [name, value] of Object.entries({ ...view.settings, start_at_login: view.start_at_login })) {
    const input = field(name);
    if (!input) continue;
    if (input instanceof HTMLInputElement && input.type === "checkbox") input.checked = Boolean(value);
    else input.value = String(value);
  }
  message.textContent = view.problems.join("\n");
}

function read(name: string, old: string | number | boolean) {
  const input = field(name);
  if (!input) return old;
  if (input instanceof HTMLInputElement && input.type === "checkbox") return input.checked;
  return typeof old === "number" ? Number(input.value) : input.value;
}

async function attempt(action: () => Promise<string>) {
  try {
    const text = await action();
    if (text) message.textContent = text;
  } catch (error) {
    message.textContent = String(error);
  }
}

form.addEventListener("submit", (event) => {
  event.preventDefault();
  void attempt(async () => {
    const settings = Object.fromEntries(Object.entries(current).map(([k, v]) => [k, read(k, v)]));
    const view = await invoke<View>("save_settings", { settings, startAtLogin: read("start_at_login", false) });
    fill(view);
    return view.problems.length ? "" : "Saved";
  });
});

const copy = async (command: string, done: string) => {
  await navigator.clipboard.writeText(await invoke<string>(command));
  return done;
};
document.querySelector("#copy")!.addEventListener("click", () => void attempt(() => copy("get_token", "Token copied")));
document.querySelector("#regenerate")!.addEventListener("click", () => void attempt(() => copy("regenerate_token", "New token copied")));

void attempt(async () => {
  fill(await invoke<View>("get_settings"));
  return "";
});
