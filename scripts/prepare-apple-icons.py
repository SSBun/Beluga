#!/usr/bin/env python3
"""Prepare measured whale artwork in an isolated macOS icon candidate directory."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "assets/branding/originals/whale-tail-app.png"
SOURCE_SHA256 = "61149f8e6e134b29349de356a7887443bbac4ebc695127b71611c32827a485b6"
OUTPUT = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "target/apple-icon-sop/final"
if hashlib.sha256(SOURCE.read_bytes()).hexdigest() != SOURCE_SHA256:
    raise SystemExit("Artwork changed: measure its alpha and geometry before processing.")
OUTPUT.mkdir(parents=True, exist_ok=True)


def image(*args):
    subprocess.run(["magick", *map(str, args)], check=True)


image(SOURCE, "-alpha", "extract", "-alpha", "off", OUTPUT / "source-alpha.png")
image(SOURCE, "-alpha", "extract", "-threshold", "3%",
      "-define", "connected-components:mean-color=true",
      "-define", "connected-components:keep=1", "-connected-components", "8",
      "-threshold", "50%", "-morphology", "Dilate", "Disk:4", "-alpha", "off",
      OUTPUT / "panel-mask.png")
image(OUTPUT / "source-alpha.png", OUTPUT / "panel-mask.png",
      "-compose", "Multiply", "-composite", "-alpha", "off", OUTPUT / "panel-alpha.png")
image(SOURCE, OUTPUT / "panel-alpha.png", "-compose", "CopyOpacity", "-composite",
      "-compose", "Over", "-crop", "1144x1144+55+52", "+repage", OUTPUT / "complete-panel.png")
image(OUTPUT / "complete-panel.png", "-filter", "Lanczos", "-resize", "864x864",
      "-background", "none", "-gravity", "center", "-extent", "1024x1024",
      "PNG32:" + str(OUTPUT / "app-master.png"))
for color, name in [("#eeeeee", "app-light.png"), ("#202124", "app-dark.png")]:
    image(OUTPUT / "app-master.png", "-background", color, "-alpha", "remove", "-alpha", "off", OUTPUT / name)
for size in (16, 32, 64, 128, 256, 512, 1024):
    image(OUTPUT / "app-master.png", "-filter", "Lanczos", "-resize", f"{size}x{size}",
          "PNG32:" + str(OUTPUT / f"app-{size}.png"))
iconset = OUTPUT / "AppIcon.iconset"
iconset.mkdir(exist_ok=True)
for points in (16, 32, 128, 256, 512):
    for scale in (1, 2):
        suffix = "@2x" if scale == 2 else ""
        (iconset / f"icon_{points}x{points}{suffix}.png").write_bytes((OUTPUT / f"app-{points * scale}.png").read_bytes())
subprocess.run(["iconutil", "-c", "icns", str(iconset), "-o", str(OUTPUT / "icon.icns")], check=True)

# Native format: opaque, unmasked square background. Preserve the entire glass panel.
document = OUTPUT / "AppIcon.icon"
(document / "Assets").mkdir(parents=True, exist_ok=True)
image("-size", "1144x1144", "gradient:#b6cddc-#063e55", OUTPUT / "complete-panel.png",
      "-compose", "Over", "-composite", "-alpha", "off", "-filter", "Lanczos",
      "-resize", "1024x1024", document / "Assets/whale-background.png")
metadata = json.loads((ROOT / "src-tauri/icons/AppIcon.icon/icon.json").read_text())
metadata["groups"][0]["layers"] = [{"image-name": "whale-background.png", "name": "Complete whale artwork"}]
metadata["groups"][0]["translucency"]["enabled"] = False
(document / "icon.json").write_text(json.dumps(metadata, indent=2) + "\n")
compiled = OUTPUT / "compiled"
compiled.mkdir(exist_ok=True)
subprocess.run(["xcrun", "actool", str(document), "--compile", str(compiled),
                "--output-format", "human-readable-text", "--notices", "--warnings",
                "--output-partial-info-plist", str(compiled / "partial.plist"),
                "--app-icon", "AppIcon", "--target-device", "mac",
                "--minimum-deployment-target", "26.0", "--platform", "macosx"], check=True)
if not (compiled / "Assets.car").is_file() or not (compiled / "Assets.car").stat().st_size:
    raise SystemExit("Asset compilation did not produce Assets.car")
print(OUTPUT)
