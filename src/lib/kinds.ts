import type { Ground } from "./contract";

/** Which rock a kind of find is drawn as. Pigments are in app.css, patterns in strata/pattern.ts. */
export type Rock =
  | "schist"
  | "brick"
  | "shale"
  | "pebble"
  | "sand"
  | "granite"
  | "slate"
  | "basalt"
  | "lamina"
  | "silt"
  | "breccia"
  | "block"
  | "marl"
  | "gneiss"
  | "soil"
  | "plain"
  | Ground;

const ROCKS: Record<string, Rock> = {
  "rust-target": "schist",
  "cargo-elsewhere": "schist",
  "node-modules": "brick",
  "python-venv": "shale",
  "npm-cache": "pebble",
  "cargo-registry-cache": "pebble",
  "cargo-registry-src": "pebble",
  "old-temp": "sand",
  "unity-library": "granite",
  "unreal-intermediate": "gneiss",
  "cmake-build": "slate",
  "dotnet-obj": "basalt",
  "maven-target": "marl",
  "next-build": "lamina",
  "python-bytecode": "silt",
  "python-tools": "silt",
  "crash-dumps": "breccia",
  "old-installer": "block",
};

export const rockOf = (rule: string | null): Rock => (rule ? (ROCKS[rule] ?? "soil") : "soil");
