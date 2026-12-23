# IngUn Browser website

Static page, no build step. Vercel serves this folder (Root Directory: `website`).

- `index.html`: Thai text and structure. English text is in the `EN` object in `app.js`.
- `release.js`: download links, sizes, requirements and the measured RAM figures. For a release, set `published: true` here.
- `style.css`: colours are at the top, each with a light and a dark value.

Preview: `python3 -m http.server -d website`
