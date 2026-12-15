"""Draws the Rechnungswerk program icon (PNG + multi-size ICO) without extra libraries."""
import struct, zlib, sys, os

def inside_round(x, y, x0, y0, x1, y1, r):
    if x < x0 or x > x1 or y < y0 or y > y1:
        return False
    cx = min(max(x, x0 + r), x1 - r)
    cy = min(max(y, y0 + r), y1 - r)
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r

def seg_dist(px, py, ax, ay, bx, by):
    dx, dy = bx - ax, by - ay
    t = max(0, min(1, ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)))
    qx, qy = ax + t * dx, ay + t * dy
    return ((px - qx) ** 2 + (py - qy) ** 2) ** 0.5

def color_at(x, y):
    """x, y in 0..1; returns (r,g,b,a) or None"""
    col = None
    if inside_round(x, y, 0.04, 0.04, 0.96, 0.96, 0.2):
        t = y
        col = (int(37 + (30 - 37) * t), int(99 + (64 - 99) * t), int(235 + (175 - 235) * t), 255)
        # paper with folded corner
        if 0.25 <= x <= 0.71 and 0.17 <= y <= 0.83 and not (x > 0.58 and y < 0.17 + (x - 0.58)):
            col = (255, 255, 255, 255)
            if x > 0.58 and y < 0.30 and y >= 0.17 + (x - 0.58) and x - 0.58 >= y - 0.17 - 0.0 and y <= 0.30 and x <= 0.71 and (x - 0.58) + (0.30 - y) <= 0.13 + 1e-9:
                col = (203, 213, 225, 255)
            for ly, lx1 in ((0.38, 0.62), (0.49, 0.62), (0.60, 0.50)):
                if abs(y - ly) <= 0.022 and 0.33 <= x <= lx1:
                    col = (148, 163, 184, 255)
        # green badge with check mark
        bx, by, br = 0.70, 0.71, 0.17
        d = ((x - bx) ** 2 + (y - by) ** 2) ** 0.5
        if d <= br + 0.025 and d > br:
            col = (255, 255, 255, 255)
        if d <= br:
            col = (22, 163, 74, 255)
            if min(seg_dist(x, y, 0.625, 0.715, 0.68, 0.77), seg_dist(x, y, 0.68, 0.77, 0.785, 0.65)) <= 0.03:
                col = (255, 255, 255, 255)
    return col

def render(size, ss=4):
    rows = []
    for py in range(size):
        row = bytearray()
        for px in range(size):
            acc = [0, 0, 0, 0]
            for sy in range(ss):
                for sx in range(ss):
                    c = color_at((px + (sx + 0.5) / ss) / size, (py + (sy + 0.5) / ss) / size)
                    if c:
                        acc[0] += c[0] * c[3]; acc[1] += c[1] * c[3]; acc[2] += c[2] * c[3]; acc[3] += c[3]
            n = ss * ss
            a = acc[3] / n
            if acc[3]:
                row += bytes([round(acc[0] / acc[3]), round(acc[1] / acc[3]), round(acc[2] / acc[3]), round(a)])
            else:
                row += bytes(4)
        rows.append(bytes(row))
    return rows

def png(rows, size):
    raw = b"".join(b"\0" + r for r in rows)
    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xffffffff)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")

out = sys.argv[1]
sizes = [256, 64, 48, 32, 16]
pngs = {s: png(render(s, 4 if s > 64 else 8), s) for s in sizes}
open(os.path.join(out, "rechnungswerk.png"), "wb").write(pngs[256])
if "--mac" in sys.argv:
    open(os.path.join(out, "rechnungswerk_1024.png"), "wb").write(png(render(1024, 2), 1024))
ico = struct.pack("<HHH", 0, 1, len(sizes))
off = 6 + 16 * len(sizes)
data = b""
for s in sizes:
    p = pngs[s]
    ico += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(p), off + len(data))
    data += p
open(os.path.join(out, "rechnungswerk.ico"), "wb").write(ico + data)
print("ok")
