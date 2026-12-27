import json
import urllib.request


class OverlayKit:
    def __init__(self, token, url="http://127.0.0.1:37291"):
        self.token = token
        self.url = url

    def call(self, method, path, body=None):
        headers = {"Authorization": f"Bearer {self.token}", "Content-Type": "application/json"}
        data = None if body is None else json.dumps(body).encode()
        with urllib.request.urlopen(urllib.request.Request(self.url + path, data, headers, method=method)) as reply:
            return json.load(reply)

    def draw(self, kind, **fields):
        return self.call("POST", "/v1/annotations", {"type": kind, **fields})["annotation_id"]

    def update(self, annotation_id, transition_ms=0, **patch):
        return self.call("PATCH", f"/v1/annotations/{annotation_id}?transition_ms={transition_ms}", patch)

    def clear(self):
        return self.call("POST", "/v1/clear", {})


if __name__ == "__main__":
    import os

    kit = OverlayKit(os.environ["OVERLAYKIT_TOKEN"])
    bar = kit.draw("progress", percent=10, text="Working", duration_ms=4000)
    kit.update(bar, transition_ms=1500, percent=100)
