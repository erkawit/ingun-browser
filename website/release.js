// Single place for release facts. This is the only file to edit when a release is ready.
// published: false hides every download link and the page says the app is in development.
// An empty url marks that platform as coming later.
// Set published to true once the files are on the GitHub release, and check each size against the released file.
{
const files = "https://github.com/erkawit/ingun-browser/releases/latest/download/";
window.RELEASE = {
  published: true,
  repo: "https://github.com/erkawit/ingun-browser",
  version: "0.6.1",
  windows: { url: files + "IngUn-Browser-Setup-x64.exe", portable: files + "IngUn-Browser-Portable-x64.exe", size: "9.0 MB", requires: "Windows 10 / 11 64-bit" },
  mac: { url: files + "IngUn-Browser-macOS-universal.dmg", size: "7.5 MB", requires: "macOS 12+, Apple silicon / Intel" },
  // The files come with the first release after 0.6.1. Then fill in these addresses, and the sizes:
  // linux: { url: files + "IngUn-Browser-Linux-x64.deb", rpm: files + "IngUn-Browser-Linux-x64.rpm", tar: files + "IngUn-Browser-Linux-x64.tar.gz",
  //   arm: { deb: files + "IngUn-Browser-Linux-arm64.deb", rpm: files + "IngUn-Browser-Linux-arm64.rpm", tar: files + "IngUn-Browser-Linux-arm64.tar.gz" }, size: "… MB", … }
  linux: { url: "", size: "", requires: "Ubuntu 22.04+, Debian 12+, Fedora, openSUSE, Arch" },
  android: { url: files + "IngUn-Browser-Android.apk", size: "1.8 MB", requires: "Android 8+" }
};
}
// Private working set in MB on Windows, median of 3 runs. Source: desktop/tests/memory.py and the repository README.
// Replace the whole set together, from one test run, and update the date in the ram note (index.html and app.js).
window.RAM = {
  start: [["IngUn", 62], ["Chrome", 209], ["Firefox", 350], ["Edge", 365]],
  pdf: [["IngUn", 69], ["Edge", 204], ["Chrome", 214], ["Firefox", 420]],
  five: [["IngUn", 117, "rest"], ["Edge", 371], ["IngUn", 385, "awake"], ["Chrome", 396], ["Firefox", 1284]]
};
