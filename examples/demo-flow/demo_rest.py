import json
import os
import time
import urllib.request

from flow import run

BASE = os.environ.get("OVERLAYKIT_URL", "http://127.0.0.1:37291")
TOKEN = os.environ["OVERLAYKIT_TOKEN"]
SESSION = "demo-rest"


def call(method, path, body=None):
    headers = {"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json"}
    data = None if body is None else json.dumps(body).encode()
    with urllib.request.urlopen(urllib.request.Request(BASE + path, data, headers, method=method)) as reply:
        print(reply.status, reply.read().decode())


call("POST", "/v1/sessions", {"session_id": SESSION})
run(
    lambda a: call("POST", "/v1/annotations?wait_render=true", {**a, "session_id": SESSION}),
    lambda: call("POST", "/v1/clear", {"session_id": SESSION}),
    lambda: call("DELETE", f"/v1/sessions/{SESSION}"),
    lambda: time.sleep(1.5),
)
