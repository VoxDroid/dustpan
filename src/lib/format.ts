const UNITS = ["B", "KB", "MB", "GB", "TB", "PB"];

/** 1536 -> ["1.5", "KB"]. One decimal below 100, none from there on, like the engine writes them. */
export function sizeParts(bytes: number): [string, string] {
  if (bytes < 1024) return [String(Math.round(bytes)), "B"];
  let power = 1;
  while (power < UNITS.length - 1 && bytes * 2 >= 1024 ** power * 2047) power++;
  const tenths = Math.floor(bytes / (1024 ** power / 10) + 0.5);
  const text = tenths >= 1000 ? String(Math.floor(bytes / 1024 ** power + 0.5)) : (tenths / 10).toFixed(1);
  return [text, UNITS[power]!];
}

export const size = (bytes: number) => sizeParts(bytes).join(" ");

export const count = (n: number) => Math.round(n).toLocaleString("en-US");

export const things = (n: number) => `${count(n)} thing${n === 1 ? "" : "s"}`;

const HOUR = 3_600_000;
const STEPS: [number, string][] = [
  [365 * 24 * HOUR, "year"],
  [30 * 24 * HOUR, "month"],
  [7 * 24 * HOUR, "week"],
  [24 * HOUR, "day"],
  [HOUR, "hour"],
];

/** "3 weeks", rounded down; "just now" under an hour. */
export function age(ms: number): string {
  for (const [length, word] of STEPS) {
    if (ms >= length) {
      const n = Math.floor(ms / length);
      return `${n} ${word}${n === 1 ? "" : "s"}`;
    }
  }
  return "just now";
}

export function ago(ms: number): string {
  const text = age(ms);
  return text === "just now" ? text : `${text} ago`;
}

/** Cuts the middle out of a long path; its end says the most. */
export function shorten(path: string, width: number): string {
  if (path.length <= width) return path;
  const head = Math.max(3, Math.floor((width - 1) / 3));
  return `${path.slice(0, head)}…${path.slice(path.length - (width - 1 - head))}`;
}

/** How long looking took: "less than a second", "4.2 seconds", "1 minute 40". */
export function took(seconds: number): string {
  if (seconds < 1) return "less than a second";
  if (seconds < 59.95) return `${seconds.toFixed(1)} seconds`;
  const whole = Math.round(seconds);
  const minutes = Math.floor(whole / 60);
  const rest = whole % 60 ? ` ${whole % 60}` : "";
  return `${minutes} minute${minutes === 1 ? "" : "s"}${rest}`;
}
