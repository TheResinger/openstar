"""Minimal PE32+ reader used by the Lua API extraction scripts.

No third-party dependencies. Maps virtual addresses to file bytes for the
sections of a 64-bit PE image (e.g. Client64/WildStar64.exe).
"""

import struct


class PE:
    def __init__(self, path):
        with open(path, "rb") as f:
            self.data = f.read()
        d = self.data
        pe_off = struct.unpack_from("<I", d, 0x3C)[0]
        assert d[pe_off:pe_off + 4] == b"PE\0\0", "not a PE file"
        coff = pe_off + 4
        nsec = struct.unpack_from("<H", d, coff + 2)[0]
        opt_size = struct.unpack_from("<H", d, coff + 16)[0]
        opt = coff + 20
        assert struct.unpack_from("<H", d, opt)[0] == 0x20B, "not PE32+"
        self.image_base = struct.unpack_from("<Q", d, opt + 24)[0]
        self.sections = []
        sec = opt + opt_size
        for i in range(nsec):
            name = d[sec:sec + 8].rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rawsize, rawptr = struct.unpack_from("<IIII", d, sec + 8)
            chars = struct.unpack_from("<I", d, sec + 36)[0]
            self.sections.append(dict(name=name, va=self.image_base + va, vsize=vsize,
                                      raw=rawptr, rawsize=rawsize, chars=chars))
            sec += 40

    def section(self, name):
        for s in self.sections:
            if s["name"] == name:
                return s
        return None

    def sec_of(self, va):
        for s in self.sections:
            if s["va"] <= va < s["va"] + max(s["vsize"], s["rawsize"]):
                return s
        return None

    def is_exec(self, va):
        s = self.sec_of(va)
        return s is not None and bool(s["chars"] & 0x20000000)

    def off(self, va):
        s = self.sec_of(va)
        if s is None:
            return None
        rel = va - s["va"]
        if rel >= s["rawsize"]:
            return None
        return s["raw"] + rel

    def read(self, va, n):
        o = self.off(va)
        if o is None:
            return None
        return self.data[o:o + n]

    def u64(self, va):
        b = self.read(va, 8)
        return None if b is None or len(b) < 8 else struct.unpack("<Q", b)[0]

    def cstr(self, va, maxlen=256):
        o = self.off(va)
        if o is None:
            return None
        end = self.data.find(b"\0", o, o + maxlen)
        if end < 0:
            return None
        raw = self.data[o:end]
        if not raw or any(c < 0x20 or c > 0x7E for c in raw):
            return None
        return raw.decode("ascii")

    def wstr(self, va, maxlen=512):
        o = self.off(va)
        if o is None:
            return None
        out = []
        for i in range(0, maxlen, 2):
            c = struct.unpack_from("<H", self.data, o + i)[0]
            if c == 0:
                break
            if c < 0x20 or c > 0x7E:
                return None
            out.append(chr(c))
        else:
            return None
        return "".join(out) if out else None


def load_pdata(p):
    """Return sorted list of (begin_va, end_va) from the .pdata exception table."""
    s = p.section(".pdata")
    out = []
    d = p.data[s["raw"]:s["raw"] + s["vsize"]]
    for i in range(0, len(d) - 11, 12):
        b, e, _u = struct.unpack_from("<III", d, i)
        if b == 0:
            continue
        out.append((p.image_base + b, p.image_base + e))
    out.sort()
    return out


def containing(pdata_starts, pdata, va):
    import bisect
    k = bisect.bisect_right(pdata_starts, va) - 1
    if k >= 0 and pdata[k][0] <= va < pdata[k][1]:
        return pdata[k][0]
    return None
