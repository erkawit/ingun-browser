// Single place for release facts. This is the only file to edit when a release is ready.
// published: false hides every download link and the page says the app is in development.
// Set it to true once the files are on the GitHub release, and check each size against the released file.
{
const files = "https://github.com/erkawit/ingun-browser/releases/latest/download/";
window.RELEASE = {
  published: false,
  repo: "https://github.com/erkawit/ingun-browser",
  version: "0.1.0",
  windows: { url: files + "IngUn-Browser-Setup-x64.exe", portable: files + "IngUn-Browser-Portable-x64.exe", size: "2.8 MB", requires: "Windows 10 / 11 64-bit" },
  mac: { url: files + "IngUn-Browser-macOS-universal.dmg", size: "2.4 MB", requires: "macOS 12+, Apple silicon / Intel" },
  android: { url: files + "IngUn-Browser-Android.apk", size: "0.29 MB", requires: "Android 8+" }
};
}
// Private working set in MB on Windows, median of 3 runs. Source: desktop/tests/memory.py and the repository README.
// Replace the whole set together, from one test run, and update the date in the ram note (index.html and app.js).
window.RAM = {
  start: [["IngUn", 62], ["Chrome", 206], ["Firefox", 361], ["Edge", 378]],
  five: [["IngUn", 170, "rest"], ["IngUn", 356, "awake"], ["Edge", 392], ["Chrome", 411], ["Firefox", 1239]]
};
