from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "icon.png"
ICON_DIR = ROOT / "src-tauri" / "icons"
ICON_DIR.mkdir(parents=True, exist_ok=True)

PNG_TARGETS = {
    "32x32.png": 32,
    "128x128.png": 128,
    "128x128@2x.png": 256,
    "icon.png": 512,
}
ICO_SIZES = [16, 20, 24, 28, 32, 40, 48, 64, 128, 256]


def resize_nearest(img: Image.Image, size: int) -> Image.Image:
    return img.resize((size, size), Image.Resampling.NEAREST)


def main() -> None:
    if not SOURCE.exists():
        raise SystemExit(f"logo nao encontrada: {SOURCE}")
    master = Image.open(SOURCE).convert("RGBA")
    print(f"fonte: {SOURCE.name} {master.size[0]}x{master.size[1]} {master.mode}")

    for name, size in PNG_TARGETS.items():
        resize_nearest(master, size).save(ICON_DIR / name)
        print(f"icons/{name} ({size}x{size})")

    base = resize_nearest(master, 256)
    frames = [resize_nearest(master, s) for s in ICO_SIZES if s != 256]
    base.save(
        ICON_DIR / "icon.ico",
        format="ICO",
        sizes=[(s, s) for s in ICO_SIZES],
        append_images=frames,
    )
    print("icons/icon.ico (multissize: " + ",".join(str(s) for s in ICO_SIZES) + ")")


if __name__ == "__main__":
    main()
