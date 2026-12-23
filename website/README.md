# IngUn Browser website

Static page, no build step. Vercel serves this folder (Root Directory: `website`).

- `index.html`: Thai text and structure. English text is in the `EN` object in `app.js`.
- `release.js`: download links, sizes and requirements. Edit only this file for a release.
- `style.css`: colours are at the top, each with a light and a dark value.

Preview: `python3 -m http.server -d website`
