"""List the native API that WildStar UI addons use.

Usage:
    python -I tools/lua_api/scan_addon_usage.py <UI dir or subdir> <out.json>

Scans every .lua under the directory (e.g. wildstar-dumps/UI/PreGame) and
collects, per file:
  * `Lib.Func(` / `Lib.Const` references where Lib starts with an upper-case
    letter (library/global table access, e.g. PreGameLib.SetMusic),
  * `:Method(` calls (userdata methods: Window, ScreenModelActor, ...),
  * bare global calls `Name(` for an upper-case Name not defined locally,
  * events registered with Apollo.RegisterEventHandler / RegisterTimerHandler
    / ApolloTimer.Create / Event_FireGenericEvent, and `require "X"`.
Locally defined tables (e.g. `local Login = {}`) are filtered out.

This is a regex scan, not a parser: method calls cannot be attributed to a
class, and dynamically built names are missed.
"""

import json
import os
import re
import sys

RE_REQUIRE = re.compile(r'require\s*\(?\s*"([^"]+)"')
RE_LIBCALL = re.compile(r'(?<![\w.:])([A-Z][A-Za-z0-9_]*)\.([A-Za-z_][A-Za-z0-9_]*)')
RE_METHOD = re.compile(r':([A-Za-z_][A-Za-z0-9_]*)\s*\(')
RE_GLOBALCALL = re.compile(r'(?<![\w.:])([A-Z][A-Za-z0-9_]*)\s*\(')
RE_EVENT = re.compile(r'Apollo\.RegisterEventHandler\(\s*"([^"]+)"')
RE_TIMER = re.compile(r'Apollo\.RegisterTimerHandler\(\s*"([^"]+)"')
RE_FIRE = re.compile(r'Event_FireGenericEvent\(\s*"([^"]+)"')
RE_LOCALTABLE = re.compile(r'(?:local\s+)?([A-Z][A-Za-z0-9_]*)\s*=\s*\{')
RE_FUNCDEF = re.compile(r'function\s+([A-Z][A-Za-z0-9_]*)[.:(]')
RE_COMMENT = re.compile(r'--\[\[.*?\]\]|--[^\n]*', re.S)
RE_STRING = re.compile(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'')

LUA_STD = {"string", "table", "math", "os", "debug", "coroutine", "bit32", "io"}


def scan_file(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        src = f.read()
    events = sorted(set(RE_EVENT.findall(src)))
    timers = sorted(set(RE_TIMER.findall(src)))
    fired = sorted(set(RE_FIRE.findall(src)))
    requires = sorted(set(RE_REQUIRE.findall(src)))
    code = RE_COMMENT.sub("", src)
    code = RE_STRING.sub('""', code)
    local = set(RE_LOCALTABLE.findall(code)) | set(RE_FUNCDEF.findall(code))
    libcalls = sorted({"%s.%s" % m for m in RE_LIBCALL.findall(code) if m[0] not in local})
    methods = sorted(set(RE_METHOD.findall(code)))
    globals_ = sorted({g for g in RE_GLOBALCALL.findall(code) if g not in local})
    return {"requires": requires, "events": events, "timers": timers, "fires": fired,
            "lib_refs": libcalls, "methods": methods, "global_calls": globals_}


def main():
    root, out = sys.argv[1], sys.argv[2]
    res = {}
    for dp, _dn, fns in os.walk(root):
        for fn in fns:
            if fn.lower().endswith(".lua"):
                p = os.path.join(dp, fn)
                res[os.path.relpath(p, root).replace("\\", "/")] = scan_file(p)
    union = {}
    for k in ("requires", "events", "timers", "fires", "lib_refs", "methods", "global_calls"):
        union[k] = sorted({x for v in res.values() for x in v[k]})
    with open(out, "w", encoding="utf-8") as f:
        json.dump({"files": res, "union": union}, f, indent=1)
    print({k: len(v) for k, v in union.items()})


if __name__ == "__main__":
    main()
