#!/usr/bin/env python3
"""Openstar handshake capture runner.

Drives Frida + capture_ws.js against the real WildStar client and tees every
hexdump to a log file. Self-contained: no need for the `frida` CLI on PATH.

Usage (from any shell; the game may need you to run this elevated):

  # Attach to an already-running client (recommended; get to the login first):
  python capture.py

  # Or let Frida spawn it (catches earliest bytes; may bypass launcher config):
  python capture.py --spawn "D:\\WildStar\\Client64\\WildStar64.exe"

Reproduce the login / enter-world, then press Ctrl+C. Send openstar_capture.txt
back for decoding.
"""
import argparse
import os
import sys
import time

import frida

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "capture_ws.js")
DEFAULT_OUT = os.path.join(os.getcwd(), "openstar_capture.txt")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--attach", default="WildStar64.exe", help="process name to attach to")
    ap.add_argument("--spawn", help="path to WildStar64.exe to launch under Frida")
    ap.add_argument("--out", default=DEFAULT_OUT, help="capture log file")
    args = ap.parse_args()

    with open(SCRIPT, "r", encoding="utf-8") as f:
        js = f.read()

    device = frida.get_local_device()
    log = open(args.out, "w", encoding="utf-8")

    def on_message(message, data):
        if message.get("type") == "send":
            line = str(message.get("payload"))
        elif message.get("type") == "error":
            line = "[frida error] " + message.get("stack", str(message))
        else:
            line = str(message)
        print(line)
        log.write(line + "\n")
        log.flush()

    pid = None
    if args.spawn:
        print(f"[*] spawning {args.spawn}")
        pid = device.spawn([args.spawn])
        session = device.attach(pid)
    else:
        print(f"[*] attaching to {args.attach}")
        session = device.attach(args.attach)

    script = session.create_script(js)
    script.on("message", on_message)

    def on_log(level, text):
        print(text)
        log.write(text + "\n")
        log.flush()

    script.set_log_handler(on_log)
    script.load()

    if pid is not None:
        device.resume(pid)

    print(f"[*] capturing -> {args.out}  (Ctrl+C to stop)")
    try:
        while True:
            time.sleep(0.5)
    except KeyboardInterrupt:
        print("\n[*] stopping")
    finally:
        try:
            session.detach()
        except Exception:
            pass
        log.close()


if __name__ == "__main__":
    main()
