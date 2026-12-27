import json
import subprocess
import sys
import time

from flow import run

EXE = sys.argv[1] if len(sys.argv) > 1 else "overlaykit"
SESSION = "demo-cli"


def cli(*args, data=None):
    done = subprocess.run([EXE, "--json", *args], input=data and json.dumps(data), capture_output=True, text=True)
    if done.returncode:
        sys.exit(done.stdout or done.stderr)
    print(done.stdout.strip())


cli("session", "create", SESSION)
run(
    lambda a: cli("draw", "--session", SESSION, "--wait-render", data=a),
    lambda: cli("clear", "--session", SESSION),
    lambda: cli("session", "end", SESSION),
    lambda: time.sleep(1.5),
)
