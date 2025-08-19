import type { Engine, ScanEvent } from "./contract";

export async function connect(): Promise<Engine> {
  const { invoke, Channel } = await import("@tauri-apps/api/core");
  const listen = <T>(on: (event: T) => void) => {
    const channel = new Channel<T>();
    channel.onmessage = on;
    return channel;
  };
  return {
    scan: (on) => invoke("scan", { events: listen<ScanEvent>(on) }),
  };
}
