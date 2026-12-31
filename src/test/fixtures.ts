import { vi } from "vitest";
import type { Checked, Engine, Find, Folder } from "../lib/contract";

export const find = (id: number, name: string, size: number, more: Partial<Find> = {}): Find => ({
  id, name, size, rule: "rust-target", title: "Rust build", path: `C:\\Users\\sam\\code\\${name}\\target`,
  place: `code\\${name}\\target`, files: 3, changed: 0, level: "safe", evidence: [], rebuild: "cargo build",
  source: "https://example.org", parts: 1, biggest: [], ...more,
}); // prettier-ignore

export const checked = (id: number, more: Partial<Checked> = {}): Checked => ({
  id,
  why: "",
  goes: "recycle",
  count: 1,
  size: 100,
  ...more,
});

export const folder = (path: string, more: Partial<Folder> = {}): Folder => ({
  path,
  size: 0,
  parts: [],
  rest: { count: 0, size: 0 },
  locked: 0,
  ...more,
});

export const drives = [{ root: "C:\\", label: "System", total: 1000, free: 400 }];

export function engine(over: Partial<Engine> = {}): Engine {
  return {
    overview: async () => ({ version: "3", demo: false, admin: false, home: "C:\\Users\\sam", drives }),
    scan: async () => undefined,
    explore: async () => folder("C:\\"),
    folder: async (path) => folder(path),
    review: async (ids) => ({ token: "t", items: ids.map((id) => checked(id)) }),
    clean: async () => undefined,
    stop: vi.fn(async () => undefined),
    names: async () => [],
    onClosing: () => undefined,
    reveal: vi.fn(async () => undefined),
    openBin: vi.fn(async () => undefined),
    openSource: vi.fn(async () => undefined),
    chooseFolder: async () => null,
    ...over,
  };
}
