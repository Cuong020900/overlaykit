def run(draw, clear, end, pause):
    field = {"x": 0.42, "y": 0.44, "width": 0.16, "height": 0.05}
    button = {"x": 0.5, "y": 0.6}
    n = {"coordinate_space": "normalized", "duration_ms": 0}

    draw({"type": "toast", "text": "Starting software test.", "status": "info", "duration_ms": 3000})
    pause()
    draw({"type": "highlight", "bounds": field, **n})
    draw({"type": "callout", "target": field, "text": "Enter the user's email address.", **n})
    pause()
    draw({"type": "arrow", "from": {"x": 0.3, "y": 0.75}, "to": {"x": 0.42, "y": 0.61}, "animation": {"type": "draw", "duration_ms": 700}, **n})
    draw({"type": "step", "step": 2, "total": 3, "text": "Submit the form", "duration_ms": 0})
    pause()
    draw({"type": "circle", "position": button, "radius": 0.08, "animation": {"type": "pulse", "duration_ms": 1000, "repeat": 3}, **n})
    pause()
    clear()
    draw({"type": "toast", "text": "Login test passed.", "status": "success", "duration_ms": 0})
    pause()
    end()
