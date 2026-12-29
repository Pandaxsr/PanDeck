"""Derlenmiş exe'ye simge, sürüm bilgisi ve manifest ekler. Kullanım: python kaynak.py PanDeck.exe 2.0.0
--simge ile yalnızca web/tray.png ve web/icon.png üretilir."""
import ctypes, struct, sys, zlib
from ctypes import wintypes as w

def png(n, full=False):
    # 2x2 tuş, biri yanıyor. full: iOS için köşeleri dolu zemin (köşeleri iOS yuvarlar)
    def cover(x, y, a, b, size, r):  # yuvarlatılmış karenin bu pikseldeki payı
        h = size / 2
        dx, dy = abs(x + .5 - a - h) - h + r, abs(y + .5 - b - h) - h + r
        d = (max(dx, 0) ** 2 + max(dy, 0) ** 2) ** .5 + min(max(dx, dy), 0) - r
        return min(1, max(0, .5 - d))
    m, gap = n * (.2 if full else .15), n * .065
    k = (n - 2 * m - gap) / 2
    keys = [(m, m, (62, 166, 196)), (m + k + gap, m, (128, 104, 214)), (m, m + k + gap, (74, 110, 200)), (m + k + gap, m + k + gap, (243, 244, 247))]
    rows = b''
    for y in range(n):
        rows += b'\0'
        for x in range(n):
            c, alpha = (26, 29, 36), 1 if full else cover(x, y, 0, 0, n, n * .22)
            for a, b, col in keys:
                t = cover(x, y, a, b, k, k * .28)
                c = tuple(round(p + (q - p) * t) for p, q in zip(c, col))
            rows += bytes((*c, round(alpha * 255)))
    c = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
    return b'\x89PNG\r\n\x1a\n' + c(b'IHDR', struct.pack('>IIBBBBB', n, n, 8, 6, 0, 0, 0)) + c(b'IDAT', zlib.compress(rows, 9)) + c(b'IEND', b'')

def node(key, value=b'', kids=(), text=False):
    pad = lambda b: b + b'\0' * (-len(b) % 4)
    raw = value.encode('utf-16le') + b'\0\0' if text else value
    body = pad(struct.pack('<HHH', 0, len(raw) // 2 if text else len(raw), int(text or not value)) + key.encode('utf-16le') + b'\0\0') + raw
    for kid in kids: body = pad(body) + kid
    return struct.pack('<H', len(body)) + body[2:]

def version(v):
    a, b, c = (int(x) for x in v.split('.'))
    fixed = struct.pack('<13I', 0xFEEF04BD, 0x10000, a << 16 | b, c << 16, a << 16 | b, c << 16, 0x3F, 0, 0x40004, 1, 0, 0, 0)
    info = {'FileDescription': 'PanDeck', 'ProductName': 'PanDeck', 'FileVersion': v, 'ProductVersion': v, 'OriginalFilename': 'PanDeck.exe', 'InternalName': 'PanDeck'}
    return node('VS_VERSION_INFO', fixed, [
        node('StringFileInfo', kids=[node('041F04B0', kids=[node(k, x, text=True) for k, x in info.items()])]),
        node('VarFileInfo', kids=[node('Translation', struct.pack('<HH', 0x41F, 1200))])])

MANIFEST = b'''<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo>
<dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency>
<application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings><longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware></windowsSettings></application>
</assembly>'''

if sys.argv[1] == '--simge':
    open('web/tray.png', 'wb').write(png(32)); open('web/icon.png', 'wb').write(png(180, True)); sys.exit()
k = ctypes.WinDLL('kernel32', use_last_error=True)
k.BeginUpdateResourceW.restype = w.HANDLE
k.BeginUpdateResourceW.argtypes = [w.LPCWSTR, w.BOOL]
k.UpdateResourceW.argtypes = [w.HANDLE, ctypes.c_void_p, ctypes.c_void_p, w.WORD, ctypes.c_char_p, w.DWORD]
k.EndUpdateResourceW.argtypes = [w.HANDLE, w.BOOL]
h = k.BeginUpdateResourceW(sys.argv[1], False)
def put(kind, name, data):
    if not k.UpdateResourceW(h, kind, name, 0, data, len(data)): raise ctypes.WinError(ctypes.get_last_error())
if not h: raise ctypes.WinError(ctypes.get_last_error())
sizes = [16, 20, 24, 32, 48, 64, 256]
group = struct.pack('<HHH', 0, 1, len(sizes))
for i, n in enumerate(sizes, 1):
    data = png(n); put(3, i, data)
    group += struct.pack('<BBBBHHIH', n % 256, n % 256, 0, 0, 1, 32, len(data), i)
put(14, 1, group); put(16, 1, version(sys.argv[2])); put(24, 1, MANIFEST)
if not k.EndUpdateResourceW(h, False): raise ctypes.WinError(ctypes.get_last_error())
print('kaynaklar eklendi')
