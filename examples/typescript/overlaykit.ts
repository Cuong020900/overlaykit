export class OverlayKit {
  constructor(private token: string, private url = "http://127.0.0.1:37291") {}

  async call<T>(method: string, path: string, body?: unknown): Promise<T> {
    const reply = await fetch(this.url + path, {
      method,
      headers: { Authorization: `Bearer ${this.token}`, "Content-Type": "application/json" },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
    const result = await reply.json();
    if (!reply.ok) throw new Error(`${result.error.code}: ${result.error.message}`);
    return result as T;
  }

  async draw(type: string, fields: Record<string, unknown>): Promise<string> {
    const { annotation_id } = await this.call<{ annotation_id: string }>("POST", "/v1/annotations", { type, ...fields });
    return annotation_id;
  }

  clear() {
    return this.call("POST", "/v1/clear", {});
  }
}
