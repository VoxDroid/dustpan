const UNITS = ["B", "KB", "MB", "GB", "TB", "PB"];

/** 1536 -> ["1.5", "KB"]. One decimal below 100, none from there on, like the engine writes them. */
export function sizeParts(bytes: number): [string, string] {
  if (bytes < 1024) return [String(Math.round(bytes)), "B"];
  let power = 1;
  while (power < UNITS.length - 1 && bytes >= 1024 ** (power + 1)) power++;
  const tenths = Math.floor(bytes / (1024 ** power / 10) + 0.5);
  const text = tenths >= 1000 ? String(Math.floor(bytes / 1024 ** power + 0.5)) : (tenths / 10).toFixed(1);
  return [text, UNITS[power]!];
}

export const size = (bytes: number) => sizeParts(bytes).join(" ");

export const count = (n: number) => Math.round(n).toLocaleString("en-US");

export const things = (n: number) => `${count(n)} things`;

/** Cuts a long path to size. */
export function shorten(path: string, width: number): string {
  return path.length <= width ? path : `${path.slice(0, width - 1)}…`;
}
