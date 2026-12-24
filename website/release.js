// Single place for release facts. This is the only file to edit when a release is ready.
// published: false hides every download link and the page says the app is in development.
// An empty url marks that platform as coming later. The Android file will be IngUn-Browser-Android.apk.
// Set published to true once the files are on the GitHub release, and check each size against the released file.
{
const files = "https://github.com/erkawit/ingun-browser/releases/latest/download/";
window.RELEASE = {
  published: false,
  repo: "https://github.com/erkawit/ingun-browser",
  version: "0.3.2",
  windows: { url: files + "IngUn-Browser-Setup-x64.exe", portable: files + "IngUn-Browser-Portable-x64.exe", size: "8.0 MB", requires: "Windows 10 / 11 64-bit" },
  mac: { url: files + "IngUn-Browser-macOS-universal.dmg", size: "5.5 MB", requires: "macOS 12+, Apple silicon / Intel" },
  android: { url: "", size: "", requires: "Android 8+" }
};
}
// Private working set in MB on Windows, median of 3 runs. Source: desktop/tests/memory.py and the repository README.
// Replace the whole set together, from one test run, and update the date in the ram note (index.html and app.js).
window.RAM = {
  start: [["IngUn", 62], ["Chrome", 209], ["Firefox", 350], ["Edge", 365]],
  pdf: [["IngUn", 69], ["Edge", 204], ["Chrome", 214], ["Firefox", 420]],
  five: [["IngUn", 117, "rest"], ["Edge", 371], ["IngUn", 385, "awake"], ["Chrome", 396], ["Firefox", 1284]]
};
