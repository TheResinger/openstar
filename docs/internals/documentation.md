# This site

The site is built by Read the Docs from `docs/` with Sphinx and MyST, as `.readthedocs.yaml` says. To build it here:

```sh
python -m venv target/docs-venv
target/docs-venv/Scripts/python -m pip install -r docs/requirements.txt     # bin/python on Linux
target/docs-venv/Scripts/python -m sphinx -W --keep-going docs target/docs
```

Then open `target/docs/index.html`. `-W` makes a warning, such as a dead link, an error, as it is on Read the Docs.

- `docs/client/` is for players and `docs/lua/` for addon authors. The other documents are for work on the client, and read on
  GitHub as well.
- `docs/lua/reference/` is written at each build by `docs/_ext/lua_reference.py` from `docs/lua_api_catalogue.md`,
  `docs/LUA_NATIVES_TODO.md` and `docs/LUA_EVENTS_TODO.md`. It is not committed: regenerate those lists instead.
- The controller's page takes its table of buttons from `docs/CONTROLLER.md` and its settings from
  `crates/client/src/controller.toml`. A change there reaches the site by itself.
- `docs/_ext/repo_links.py` sends links out of `docs/` to GitHub, and makes a link of a path in backquotes.
- A new page must be in a `toctree`, as in `docs/index.md`.

## The front page

`site/` holds the project's front page, plain HTML and CSS with no build step: open `site/index.html` to see it.
`.github/workflows/site.yml` publishes it to GitHub Pages when a change to it reaches `main`. Its list of what works, its known
gaps and its counts are taken from `README.md` by hand, so update them together. It holds no game assets or captures: its
picture is drawn for it, and `site/preview.png`, the picture of a shared link, is a capture of the page itself at 1440x756,
scaled to 1200x630.
