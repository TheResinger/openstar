"""Sphinx configuration of the documentation site (docs/internals/documentation.md)."""

import sys
import tomllib
from pathlib import Path

DOCS = Path(__file__).resolve().parent
sys.path.insert(0, str(DOCS / "_ext"))

project = "Openstar"
author = "the Openstar contributors"
copyright = author
release = tomllib.loads((DOCS.parent / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
version = release

extensions = ["myst_parser", "repo_links", "lua_reference"]
source_suffix = {".md": "markdown"}
# The two long lists that lua_reference cuts into pages; links to them go to the repository.
exclude_patterns = ["_build", "_ext", "examples", "lua_api_catalogue.md", "LUA_NATIVES_TODO.md"]

myst_enable_extensions = ["colon_fence"]
myst_heading_anchors = 4
# The older documents were written for GitHub, and some skip a heading level.
suppress_warnings = ["myst.header"]
# Much of the code shown is pseudocode or a file format.
highlight_language = "none"

html_theme = "sphinx_rtd_theme"
html_title = f"Openstar {release}"
html_theme_options = {"navigation_depth": 3, "titles_only": False}
html_static_path = ["_static"]
html_css_files = ["openstar.css"]
html_context = {
    "display_github": True,
    "github_user": "TheResinger",
    "github_repo": "openstar",
    "github_version": "main",
    "conf_py_path": "/docs/",
}
