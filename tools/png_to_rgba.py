"""Konversi sprite PNG menjadi raw RGBA yang dibaca engine.

Ukuran tiap sprite divalidasi agar tidak ada sprite gepeng saat runtime.
"""

import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
PNG_DIR = ROOT / "assets" / "png"
RGBA_DIR = ROOT / "assets" / "sprites"

EXPECTED_SIZES = {
    "kawuk_": (24, 24),
    "tahanan_": (16, 16),
    "perahu_": (24, 16),
    "penjaga_": (16, 16),
    "slime_embun_": (16, 16),
    "slime_angin_": (16, 16),
    "sipir_": (16, 16),
    "napi_senior_": (16, 16),
    "napi_saksi_": (16, 16),
    "obor_": (16, 16),
}


def expected_size(name: str) -> tuple[int, int] | None:
    for prefix, size in EXPECTED_SIZES.items():
        if name.startswith(prefix):
            return size
    return None


def main() -> int:
    RGBA_DIR.mkdir(parents=True, exist_ok=True)
    converted = 0
    for png in sorted(PNG_DIR.glob("*.png")):
        size = expected_size(png.stem)
        if size is None:
            print(f"LEWATI {png.name}: ukuran belum didefinisikan", file=sys.stderr)
            continue
        image = Image.open(png).convert("RGBA")
        if image.size != size:
            print(
                f"GAGAL {png.name}: ukuran {image.size}, seharusnya {size}",
                file=sys.stderr,
            )
            return 1
        target = RGBA_DIR / f"{png.stem}.rgba"
        target.write_bytes(image.tobytes())
        converted += 1
    print(f"{converted} sprite dikonversi ke {RGBA_DIR}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
