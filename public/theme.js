// Before the first paint, so that a dark window never flashes white.
const theme = localStorage.getItem("theme") ?? "system";
const dark = theme === "dark" || (theme === "system" && matchMedia("(prefers-color-scheme: dark)").matches);
document.documentElement.dataset.theme = dark ? "dark" : "light";
