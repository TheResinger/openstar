"""Writes the Lua reference, `docs/lua/reference/`, from the generated lists before each build.

`LUA_NATIVES_TODO.md` gives the functions of each library and class and whether Openstar has them,
`lua_api_catalogue.md` the enums, the event arguments and the format codes, `LUA_EVENTS_TODO.md` what is fired.
The pages are not committed.
"""

import re
import shutil
from collections import defaultdict
from pathlib import Path

# The theme's link to the page's source goes to where its content is from.
SOURCE = "https://github.com/TheResinger/openstar/blob/main/docs/"


def note(source: str) -> str:
    return f"---\ngithub_url: {SOURCE}{source}\n---\n\n<!-- Written by docs/_ext/lua_reference.py at each build. -->\n\n"


NATIVES = note("LUA_NATIVES_TODO.md")
CATALOGUE = note("lua_api_catalogue.md")

ROW = re.compile(r"^\| \[(x| )\] \| `([^`]+)` \| `[^`]*` \| *(\d*) *\| *(.*?) *\|$")
HEAD = re.compile(r"^### (\S+)  \(\d+/\d+ built\)$")
ENUM = re.compile(r"^- \*\*([^*]+)\*\*(.*?) — (.*?) ?\((?:FUN_|0x)[^()]*\)$")
EVENT = re.compile(r"^\| (\w+) \| (.*?) \| .*\|$")
FIRED = re.compile(r"^\| `(\w+)` \| (.*?) \| \d+ \|")
CODE = re.compile(r"^\| `(.)` \| (.*?) \|")
# Codes the catalogue leaves open and docs/LUA_API.md section 4 names.
KNOWN = {"U": "Game.Unit", "W": "window"}


def sections(text: str) -> dict[str, list[str]]:
    """The lines under each `## ` heading."""
    out, now = {}, []
    for line in text.splitlines():
        if line.startswith("## "):
            now = out.setdefault(line[3:].strip(), [])
        else:
            now.append(line)
    return out


def natives(lines: list[str]) -> dict[str, list[tuple]]:
    out, now = {}, None
    for line in lines:
        if m := HEAD.match(line):
            now = out.setdefault(m[1], [])
        elif (m := ROW.match(line)) and now is not None:
            now.append((m[1] == "x", m[2], m[3], m[4]))
    return out


def enum_lines(found: list[tuple[str, str]]) -> str:
    out = []
    for name, values in sorted(found):
        out.append(f"### {name}\n")
        if values:
            out.append("| Name | Value |\n|---|---|")
            out += ["| `{}` | {} |".format(*v.rsplit("=", 1)) for v in values.split(", ") if "=" in v]
            out.append("")
        else:
            out.append("The values were not recovered from the client.\n")
    return "\n".join(out)


def function_page(name: str, title: str, call: str, rows: list[tuple], enums: list) -> str:
    built = sum(r[0] for r in rows)
    out = [NATIVES + f"# {title}\n", f"Openstar has {built} of {len(rows)}.\n",
           "| Name | In Openstar | Stock addons that use the name |\n|---|---|---|"]
    for has, fn, _, addons in sorted(rows, key=lambda r: r[1].lower()):
        out.append(f"| `{call}{fn}` | {'yes' if has else '**no**'} | {addons} |")
    if enums:
        out.append("\n## Enums\n\n" + enum_lines(enums))
    return "\n".join(out) + "\n"


def arguments(formats: str, codes: dict[str, str]) -> str:
    """`ibS` as "integer, boolean, string"; several formats one after another."""
    def one(fmt):
        given, _, back = fmt.partition(">")
        text = ", ".join(codes.get(c, f"? (`{c}`)") for c in given) or "none"
        return text + (" → " + ", ".join(codes.get(c, f"? (`{c}`)") for c in back) if back else "")
    found = re.findall(r"`([^`]*)`", formats)
    if "(none)" in formats:
        found.insert(0, "")
    return " *or* ".join(dict.fromkeys(one(f) for f in found)) or formats


def write(app):
    docs = Path(app.srcdir)
    out = docs / "lua" / "reference"
    shutil.rmtree(out, ignore_errors=True)
    todo = sections((docs / "LUA_NATIVES_TODO.md").read_text(encoding="utf-8"))
    catalogue = sections((docs / "lua_api_catalogue.md").read_text(encoding="utf-8"))
    groups = {
        "libraries": ("Libraries", natives(todo["By library"])),
        "windows": ("Window classes", {}),
        "objects": ("Game objects", {}),
    }
    for name, rows in natives(todo["By object class"]).items():
        groups["windows" if name.startswith("Apollo.") else "objects"][1][name] = rows
    in_game = natives(todo["In-game globals"])["_G"]

    enums = defaultdict(list)
    for line in catalogue["Enums"]:
        if m := ENUM.match(line):
            enums[m[1].split(".")[0]].append((m[1], m[3].strip()))

    def put(path, text):
        path = out / path
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8", newline="\n")

    shown = set()
    for key, (title, found) in groups.items():
        # A build that quietly lost a list would publish an empty reference.
        if not found or not all(found.values()):
            raise ValueError(f"lua_reference: nothing read for {title}: has the format of LUA_NATIVES_TODO.md changed?")
        names = sorted(found, key=str.lower)
        for name in names:
            shown.add(name)
            own = enums.get(name, []) if key == "libraries" else []
            call = f"{name}." if key == "libraries" else ":"
            put(f"{key}/{name}.md", function_page(name, name, call, found[name], own))
        put(f"{key}/index.md", NATIVES + f"# {title}\n\n```{{toctree}}\n:maxdepth: 1\n\n" + "\n".join(names) + "\n```\n")

    put("globals.md", function_page("_G", "Global functions", "", in_game, []))
    rest = [e for lib, found in enums.items() if lib not in groups["libraries"][1] for e in found]
    put("enums.md", CATALOGUE + "# Other enums\n\nEnums of what is not a library with a page of its own.\n\n" + enum_lines(rest))

    codes = {}
    for line in catalogue["Event argument format codes"]:
        if m := CODE.match(line):
            codes[m[1]] = KNOWN.get(m[1], "string" if m[2].startswith("string") else m[2])
    codes = {c: t if t != "?" else f"? (`{c}`)" for c, t in codes.items()}
    fired = {}
    for line in (docs / "LUA_EVENTS_TODO.md").read_text(encoding="utf-8").splitlines():
        if m := FIRED.match(line):
            fired[m[1]] = m[2]
    rows = []
    for line in catalogue["Events fired from C++"]:
        if (m := EVENT.match(line)) and m[1] != "Event":
            state = {"Openstar": "yes", "no": "**no**"}.get(fired.get(m[1]), "")
            rows.append(f"| `{m[1]}` | {arguments(m[2], codes)} | {state} |")
    if not rows or not codes:
        raise ValueError("lua_reference: no events read: has the format of lua_api_catalogue.md changed?")
    put("events.md", CATALOGUE + f"""# Events

The {len(rows)} events the original client fires from its own code, with the types of their arguments in order. What follows
an arrow is what the handler returns. "Fired" says whether Openstar fires it; it is empty for an event no stock addon waits
for, which was not checked. Addons fire many more among themselves.

| Event | Arguments | Fired |
|---|---|---|
""" + "\n".join(rows) + "\n")

    put("index.md", note("_ext/lua_reference.py") + """# Reference

The names the client gives its addons, taken from the binary, and which of them Openstar has. The binary holds no parameter
names, so a call's arguments are best learned from the stock addons that use it: each page names them.

"In Openstar: yes" means it is built, though it may still fail in a state that is not modelled yet. A library function that
is not built raises an error with its name; a window's method that is not built only logs.

`OpenstarControllerLib`, which the original client does not have, is described in
[its own page](../../CONTROLLER_ADDON.md).

```{toctree}
:maxdepth: 1

globals
libraries/index
windows/index
objects/index
events
enums
```
""")


def setup(app):
    app.connect("builder-inited", write)
    return {"version": "1", "parallel_read_safe": True, "parallel_write_safe": True}
