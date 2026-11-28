from PIL import Image
import os

src = "lite_editor.png"
out = "lite_editor.ico"

img = Image.open(src).convert("RGBA")

# Recorta al cuadrado centrado
w, h = img.size
side = min(w, h)
left = (w - side) // 2
top = (h - side) // 2
img = img.crop((left, top, left + side, top + side))

img.save(
    out,
    format="ICO",
    sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    append_images=[]
)

print(f"Icono generado: {out}")
print(f"Tamaño: {os.path.getsize(out) / 1024:.1f} KB")