# contact sheet: sheet.py OUT COLS files...
import sys, math
from PIL import Image, ImageDraw
fs = sys.argv[3:]; c = int(sys.argv[2]); ims = [Image.open(f).convert('RGB') for f in fs]; w = 1440 // c; h = [i.height * w // i.width for i in ims]; H = max(h) + 14
im = Image.new('RGB', (c * w, math.ceil(len(fs) / c) * H)); d = ImageDraw.Draw(im)
for i, (f, p) in enumerate(zip(fs, ims)): x, y = i % c * w, i // c * H; im.paste(p.resize((w, h[i]), Image.LANCZOS), (x, y + 13)); d.text((x + 4, y + 1), f.split('/')[-1], fill='white')
im.save(sys.argv[1], quality=88)
