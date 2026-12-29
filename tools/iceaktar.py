"""Exe'nin içe aktarma tablosunu denetler: Windows'un doldurmayacağı (sahipsiz) adres varsa hata verir.
Böyle bir adres, ilgili işlev çağrıldığında programı çökertir."""
import struct, sys

def check(path):
    d = open(path, 'rb').read()
    pe = struct.unpack_from('<I', d, 60)[0]; count = struct.unpack_from('<H', d, pe + 6)[0]; size = struct.unpack_from('<H', d, pe + 20)[0]; opt = pe + 24
    secs = [struct.unpack_from('<8sIIII', d, opt + size + 40 * i) for i in range(count)]
    def off(rva):
        for s in secs:
            if s[2] <= rva < s[2] + max(s[1], s[3]): return rva - s[2] + s[4]
        return None
    text = lambda rva: d[off(rva):].split(b'\0', 1)[0].decode()
    q = lambda rva: struct.unpack_from('<Q', d, off(rva))[0]
    imports, iat, iat_size = struct.unpack_from('<I', d, opt + 120)[0], *struct.unpack_from('<II', d, opt + 112 + 96)
    owned, bad, names = set(), [], 0
    while True:
        lookup, _, _, name, table = struct.unpack_from('<IIIII', d, off(imports)); imports += 20
        if not name: break
        i = 0
        while q((lookup or table) + 8 * i):
            if q((lookup or table) + 8 * i) != q(table + 8 * i): bad.append(f'{text(name)}: {i}. girdi tutarsız')
            owned.add(table + 8 * i); i += 1; names += 1
    for rva in range(iat, iat + iat_size, 8):
        v = q(rva)
        if v and rva not in owned: bad.append('sahipsiz: ' + (text(v + 2) if v < 1 << 31 and off(v) else hex(v)))
    return names, bad

if __name__ == '__main__':
    names, bad = check(sys.argv[1])
    print(f'{names} Windows işlevi, {len(bad)} sorun')
    for b in bad: print(' ', b)
    sys.exit(bool(bad))
