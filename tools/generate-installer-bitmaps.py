from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "icon.png"
ICON_DIR = ROOT / "src-tauri" / "icons"
BG = (0x11, 0x19, 0x23)

master = Image.open(SOURCE).convert("RGB")

sidebar = Image.new("RGB", (164, 314), BG)
logo128 = master.resize((128, 128), Image.Resampling.NEAREST)
sidebar.paste(logo128, ((164 - 128) // 2, 36))
sidebar.save(ICON_DIR / "installer-sidebar.bmp", format="BMP")
print("icons/installer-sidebar.bmp (164x314)")

header = Image.new("RGB", (150, 57), BG)
logo57 = master.resize((57, 57), Image.Resampling.NEAREST)
header.paste(logo57, (150 - 57, 0))
header.save(ICON_DIR / "installer-header.bmp", format="BMP")
print("icons/installer-header.bmp (150x57)")
