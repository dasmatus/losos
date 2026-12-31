# The recording hooks of the demos' scripts (demo.nix, netboot.nix): each step
# is announced here, and with LOSOS_RECORD_DIR set the script waits until
# record.ts has photographed it.
import json
import os
import time

rec = os.environ.get("LOSOS_RECORD_DIR")
wait = int(os.environ.get("LOSOS_RECORD_WAIT", "180"))
seq = 0

def note(path, text):
    if rec:
        with open(os.path.join(rec, path), "w") as f:
            f.write(text)

def event(step, caption, **extra):
    global seq
    seq += 1
    print(f"\n=== {step}: {caption}\n")
    if not rec:
        return
    with open(os.path.join(rec, "timeline.jsonl"), "a") as f:
        f.write(json.dumps({"n": seq, "step": step, "caption": caption, "t": time.time(), **extra}) + "\n")
    ack = os.path.join(rec, f"ack-{seq}")
    waited = 0
    while not os.path.exists(ack):
        if 0 < wait <= waited:
            print(f"recorder did not acknowledge step {seq}; carrying on")
            return
        time.sleep(1)
        waited += 1


