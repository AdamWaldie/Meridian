# Website

A landing page and a changelog, plain HTML, CSS, and JavaScript with no build step, in the app's own
colors: `index.html`, `styles.css`, and `main.js` (the download button for the visitor's platform, and
the star count).

The changelog (`changelog.html`, `changelog.css`, `changelog.js`) draws the GitHub releases' notes
from `shared/releases.js`. The Pages workflow rewrites that file on every deploy, so a release needs
no edit here; after editing a published release's notes, run the Site workflow again. To give a
release a headline, add it to `ABOUT` in `changelog.js`. Every release folds; the latest starts open.

## Shared

- `shared/facts.js`: the numbers and links every page shows (version, size, idle CPU and memory,
  download and repository links). Pages have the same text written in; the script fills elements
  marked `data-fact` and `data-fact-href`. The Pages workflow sets the version from the latest
  release.
- `shared/shots/linux-*.webp`: the screenshots on the page, from the Linux app at twice its size
  (`GDK_SCALE=2`) with the sample data.
- `shared/icons/`: the ten app icons as light and dark tiles, drawn by the Windows icon test (`MERIDIAN_DRAW_ICONS=1 dotnet test --filter AppIconTests` in `windows/`).

## Preview

```bash
python3 -m http.server 4173 --directory site
```

Then open http://localhost:4173/.

Downloads point at `releases/latest/download/`, where the release workflow attaches the same file
names to every release, so the links never change.
