// Runs before first paint so a saved theme does not flash.
try { const t = localStorage.theme; if (t === "light" || t === "dark") document.documentElement.dataset.theme = t; } catch {}
