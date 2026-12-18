# Presenter-only hooks. An ordinary flake check has no DEMO directory:
# it opens no host ports, writes no credentials and never waits here.
DEMO = os.environ.get("LOSOS_EDGELESS_DEMO_DIR")
PAUSE = os.environ.get("LOSOS_EDGELESS_DEMO_PAUSE") == "1"
PORTS = {"teambox": 18081, "labbox": 18082}
sequence = 0

def note(path, text):
    if DEMO:
        fd = os.open(os.path.join(DEMO, path), os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
        with os.fdopen(fd, "w") as f:
            f.write(text)

def event(step, caption):
    global sequence
    sequence += 1
    print(f"\n=== {step}: {caption}\n")
    if not DEMO:
        return
    fd = os.open(
        os.path.join(DEMO, "timeline.jsonl"),
        os.O_WRONLY | os.O_CREAT | os.O_APPEND,
        0o600,
    )
    with os.fdopen(fd, "a") as f:
        f.write(json.dumps({"n": sequence, "step": step, "caption": caption, "t": time.time()}) + "\n")
    if PAUSE:
        while not os.path.exists(os.path.join(DEMO, f"ack-{sequence}")):
            time.sleep(1)
