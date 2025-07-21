import type { Engine, Find } from "./contract";

export async function connect(): Promise<Engine> {
  const { invoke } = await import("@tauri-apps/api/core");
  return {
    scan: () => invoke<Find[]>("scan"),
  };
}
