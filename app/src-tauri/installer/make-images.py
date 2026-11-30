"""Renders the installer artwork (NSIS + WiX bitmaps) from HTML with headless Edge/Chrome.

Run from anywhere:  python app/src-tauri/installer/make-images.py
Needs Pillow and Microsoft Edge or Google Chrome. Output: the *.bmp files next to this script.
"""
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
UI = HERE.parent.parent / "ui"
SCALE = 2  # render at 2x, then downsample for clean anti-aliasing

INK = "#111111"
PAPER = "#fafafa"
WHITE = "#ffffff"

flower_svg = (UI / "brand" / "patch-flower.svg").read_text(encoding="utf-8")
font_url = (UI / "fonts" / "patch-fell-regular.woff2").as_uri()
font_sc_url = (UI / "fonts" / "patch-fell-sc.woff2").as_uri()


def flower(color: str, height: int) -> str:
    svg = flower_svg.replace("<svg ", f'<svg style="height:{height}px;width:auto;display:block;fill:{color}" ', 1)
    return svg


BASE_CSS = f"""
@font-face {{ font-family: "Patch Fell"; src: url("{font_url}") format("woff2"); }}
@font-face {{ font-family: "Patch Fell SC"; src: url("{font_sc_url}") format("woff2"); }}
* {{ margin: 0; padding: 0; box-sizing: border-box; }}
html, body {{ overflow: hidden; }}
body {{ -webkit-font-smoothing: antialiased; }}
.word {{ font-family: "Patch Fell", Georgia, serif; font-weight: 400; letter-spacing: -0.01em; line-height: 1; }}
.sc {{ font-family: "Patch Fell SC", Georgia, serif; letter-spacing: 0.08em; line-height: 1; }}
"""


def side_panel(w: int, h: int) -> str:
    """Dark welcome/finish panel: flower, wordmark, tagline, maker."""
    return f"""
<div style="width:{w}px;height:{h}px;background:{INK};color:{PAPER};display:flex;flex-direction:column;
            align-items:center;justify-content:space-between;padding:58px 16px 22px;">
  <div style="display:flex;flex-direction:column;align-items:center;gap:20px;">
    {flower(PAPER, 72)}
    <div class="word" style="font-size:30px;">Burnrate</div>
    <div style="width:28px;height:1px;background:#4a4a4a;"></div>
    <div class="word" style="font-size:14px;line-height:1.35;text-align:center;color:#bdbdbd;font-style:normal;">
      Your AI agent quotas,<br>at a glance.
    </div>
  </div>
  <div class="sc" style="font-size:11px;color:#8c8c8c;">patchtr.com</div>
</div>"""


def lockup(color: str, flower_h: int, font: int) -> str:
    return f"""
<div style="display:flex;align-items:center;gap:8px;color:{color};">
  {flower(color, flower_h)}
  <div class="word" style="font-size:{font}px;">Burnrate</div>
</div>"""


IMAGES = {
    # NSIS welcome/finish sidebar (164x314)
    "nsis-sidebar.bmp": (164, 314, side_panel(164, 314)),
    # NSIS header, shown at the top left of inner pages on a white strip (150x57)
    "nsis-header.bmp": (150, 57, f"""
<div style="width:150px;height:57px;background:{WHITE};display:flex;align-items:center;justify-content:center;">
  {lockup(INK, 26, 21)}
</div>"""),
    # WiX top banner; WiX draws the page title over the left part (493x58)
    "wix-banner.bmp": (493, 58, f"""
<div style="width:493px;height:58px;background:{WHITE};display:flex;align-items:center;justify-content:flex-end;padding-right:16px;">
  {lockup(INK, 26, 21)}
</div>"""),
    # WiX welcome/finish background; WiX draws text on the right part (493x312)
    "wix-dialog.bmp": (493, 312, f"""
<div style="width:493px;height:312px;background:{WHITE};display:flex;">
  {side_panel(164, 312)}
</div>"""),
}


def browser() -> str:
    for p in (
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    ):
        if os.path.exists(p):
            return p
    found = shutil.which("msedge") or shutil.which("chrome") or shutil.which("google-chrome")
    if not found:
        raise SystemExit("Edge or Chrome is required")
    return found


def render(name: str, w: int, h: int, body: str, tmp: Path) -> None:
    html = tmp / f"{name}.html"
    png = tmp / f"{name}.png"
    html.write_text(f"<!doctype html><meta charset=utf-8><style>{BASE_CSS}</style><body>{body}</body>", encoding="utf-8")
    subprocess.run(
        [browser(), "--headless=new", "--disable-gpu", "--hide-scrollbars", "--allow-file-access-from-files",
         f"--user-data-dir={tmp / 'profile'}", f"--force-device-scale-factor={SCALE}",
         f"--window-size={w},{h}", "--virtual-time-budget=3000", f"--screenshot={png}", html.as_uri()],
        check=True, capture_output=True,
    )
    img = Image.open(png).convert("RGB").crop((0, 0, w * SCALE, h * SCALE))
    img = img.resize((w, h), Image.LANCZOS)
    img.save(HERE / name, format="BMP")  # 24-bit, what NSIS and WiX expect
    img.resize((w * 2, h * 2), Image.NEAREST).save(tmp / f"{name}.preview.png")
    print(f"{name}: {w}x{h}")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as t:
        tmp = Path(t)
        for name, (w, h, body) in IMAGES.items():
            render(name, w, h, body, tmp)
        keep = os.environ.get("PREVIEW_DIR")
        if keep:
            for p in tmp.glob("*.preview.png"):
                shutil.copy(p, keep)
