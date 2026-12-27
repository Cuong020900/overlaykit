import itertools
import json
import subprocess
import sys
import time

from flow import run

EXE = sys.argv[1] if len(sys.argv) > 1 else "overlaykit"
SESSION = "demo-mcp"
server = subprocess.Popen([EXE, "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
ids = itertools.count(1)


def send(message):
    server.stdin.write(json.dumps({"jsonrpc": "2.0", **message}) + "\n")
    server.stdin.flush()


def request(method, params):
    send({"id": next(ids), "method": method, "params": params})
    reply = json.loads(server.stdout.readline())
    if "error" in reply:
        sys.exit(json.dumps(reply["error"]))
    return reply["result"]


def tool(name, arguments):
    result = request("tools/call", {"name": name, "arguments": arguments})
    text = result["content"][0]["text"]
    if result.get("isError"):
        sys.exit(text)
    print(name, text)


info = request("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "demo", "version": "1"}})
print(info["serverInfo"])
send({"method": "notifications/initialized"})
print(len(request("tools/list", {})["tools"]), "tools")
tool("get_displays", {})
tool("create_session", {"session_id": SESSION})
run(
    lambda a: tool("draw_batch", {"annotations": [a], "session_id": SESSION, "wait_render": True}),
    lambda: tool("clear_annotations", {"session_id": SESSION}),
    lambda: tool("end_session", {"session_id": SESSION}),
    lambda: time.sleep(1.5),
)
server.stdin.close()
server.wait(5)
