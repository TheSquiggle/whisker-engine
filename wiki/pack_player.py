"""Packs the finished programs into assets/player.js for the Executable Maker. args: OUT_DIR windows.exe [linux]"""
import base64, json, struct, sys, zlib, os
H = os.path.dirname(os.path.abspath(__file__)); out, win = sys.argv[1:3]
def pack(b): c = zlib.compressobj(9, zlib.DEFLATED, -15); return base64.b64encode(c.compress(b) + c.flush()).decode()
ico = open(f'{H}/../../exe/res/icon.ico' if os.path.exists(f'{H}/../../exe/res/icon.ico') else f'{H}/../player/res/icon.ico', 'rb').read()
exe = open(win, 'rb').read(); n = struct.unpack('<H', ico[4:6])[0]; small = []; png = None; art = None
for i in range(n):
    w, _, _, _, _, _, size, at = struct.unpack('<BBBBHHII', ico[6 + 16 * i:22 + 16 * i]); d = ico[at:at + size]; p = exe.find(d); assert p > 0, 'icon not found in the program'
    if w == 0: png = [p, size]; art = d[:d.rindex(b'IEND') + 8]
    else: small.append([w, p])
P = dict(windows=dict(data=pack(exe), png=png, small=small), icon=base64.b64encode(art).decode())
if len(sys.argv) > 3: P['linux'] = dict(data=pack(open(sys.argv[3], 'rb').read()))
open(out + '/assets/player.js', 'w').write('/* The native player. Made from the folder "player" of the build tools. */\nwindow.PLAYERS = ' + json.dumps(P) + ';\n'); print('player.js', os.path.getsize(out + '/assets/player.js') // 1000, 'KB', png, small)
