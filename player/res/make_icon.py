"""icon.ico with a big empty PNG slot, so that the Executable Maker can put another picture into the finished exe."""
import struct, subprocess, sys, io
from PIL import Image
big = Image.open(sys.argv[1]).convert('RGBA')
SLOT = 160000
def dib(n):
    i = big.resize((n, n), Image.LANCZOS); px = i.load(); out = struct.pack('<IiiHHIIiiII', 40, n, n * 2, 1, 32, 0, n * n * 4, 0, 0, 0, 0)
    for y in range(n - 1, -1, -1):
        for x in range(n): r, g, b, a = px[x, y]; out += bytes((b, g, r, a))
    return out + bytes(((n + 31) // 32 * 4) * n)
b = io.BytesIO(); big.resize((256, 256), Image.LANCZOS).save(b, 'PNG'); p = b.getvalue(); assert len(p) < SLOT
parts = [(256, p + bytes(SLOT - len(p)))] + [(n, dib(n)) for n in (48, 32, 16)]
at = 6 + 16 * len(parts); head = struct.pack('<HHH', 0, 1, len(parts)); body = b''
for n, d in parts: head += struct.pack('<BBBBHHII', n % 256, n % 256, 0, 0, 1, 32, len(d), at + len(body)); body += d
open(sys.argv[2], 'wb').write(head + body)
