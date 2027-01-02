"""Makes the documents' links work on the site as they do on GitHub.

A Markdown link out of `docs/` goes to the file on GitHub. A path in backquotes, as `docs/CONTROLS.md` or
`spec/rules/threat.md`, becomes a link when the file is there: to the page if the site has one, else to GitHub.
"""

import re
from pathlib import Path

from docutils import nodes
from sphinx import addnodes
from sphinx.transforms import SphinxTransform

REPO = Path(__file__).resolve().parents[2]
GITHUB = "https://github.com/TheResinger/openstar"
LINK = re.compile(r"\]\((?!https?:|#)([^)\s#]+)(#[^)\s]*)?\)")
INCLUDE = re.compile(r"^```\{include\} (\.\./\.\./\S+)\n```$", re.M)
PATH = re.compile(r"(?:docs|spec|crates|tools|config)/[\w./-]+|[A-Z]+\.md")


def github(path: Path) -> str:
    kind = "tree" if path.is_dir() else "blob"
    return f"{GITHUB}/{kind}/main/{path.relative_to(REPO).as_posix()}"


def page(env, path: Path) -> str | None:
    """The site's page for a file, if it has one."""
    try:
        name = path.relative_to(env.srcdir).with_suffix("").as_posix()
    except ValueError:
        return None
    return name if path.suffix == ".md" and name in env.found_docs else None


def rewrite_links(app, docname, source):
    here = Path(app.env.doc2path(docname)).parent

    def links(text: str, folder: Path) -> str:
        def out(m):
            path = (folder / m[1]).resolve()
            if not path.is_relative_to(REPO) or not path.exists():
                return m[0]
            name = page(app.env, path)
            return f"]({f'/{name}.md' if name else github(path)}{m[2] or ''})"

        return LINK.sub(out, text)

    def include(m):
        """A whole file from outside `docs/`, whose links start from its own folder."""
        path = (here / m[1]).resolve()
        app.env.note_dependency(path, docname=docname)
        return links(path.read_text(encoding="utf-8"), path.parent)

    source[0] = INCLUDE.sub(include, links(source[0], here))


class LinkPaths(SphinxTransform):
    default_priority = 500

    def apply(self, **kwargs):
        for node in list(self.document.findall(nodes.literal)):
            text = node.astext()
            inside = (nodes.reference, addnodes.pending_xref, nodes.title)
            if not PATH.fullmatch(text) or any(isinstance(p, inside) for p in ancestors(node)):
                continue
            path = (REPO / text).resolve()
            if not path.is_relative_to(REPO) or not path.exists():
                continue
            name = page(self.env, path)
            if name == self.env.docname:
                continue
            if name:
                link = addnodes.pending_xref(
                    "", refdomain="std", reftype="doc", reftarget="/" + name, refdoc=self.env.docname,
                    refexplicit=True, refwarn=True)
            else:
                link = nodes.reference("", "", refuri=github(path), internal=False)
            node.replace_self(link)
            link += node


def ancestors(node):
    while node.parent is not None:
        node = node.parent
        yield node


def setup(app):
    app.connect("source-read", rewrite_links)
    app.add_transform(LinkPaths)
    return {"version": "1", "parallel_read_safe": True, "parallel_write_safe": True}
