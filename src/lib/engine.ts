import type { CleanEvent, Engine, Folder, Overview, Review, ScanEvent } from "./contract";

/** The real engine inside the app; the made-up one when the page is opened in a browser. */
export async function connect(): Promise<Engine> {
  if (!("__TAURI_INTERNALS__" in window)) {
    if (import.meta.env.DEV) return (await import("../dev/mock")).mockEngine();
    throw new Error("Dustpan has to run in its own window.");
  }
  const { invoke, Channel } = await import("@tauri-apps/api/core");
  const { listen: onEvent } = await import("@tauri-apps/api/event");
  const listen = <T>(on: (event: T) => void) => {
    const channel = new Channel<T>();
    channel.onmessage = on;
    return channel;
  };
  // The jobs have numbers, so that a stop finds its own even when it gets there first.
  let job = 0;
  return {
    overview: () => invoke<Overview>("overview"),
    scan: (roots, on) => invoke("scan", { job: ++job, roots, events: listen<ScanEvent>(on) }),
    explore: (root, on) => invoke<Folder>("explore", { job: ++job, root, events: listen(on) }),
    folder: (path) => invoke<Folder>("folder", { path }),
    review: (ids, permanent) => invoke<Review>("review", { job: ++job, ids, permanent }),
    clean: (token, ids, permanent, on) =>
      invoke("clean", { job: ++job, token, ids, permanent, events: listen<CleanEvent>(on) }),
    names: (id) => invoke("names", { id }),
    onClosing: (tell) => void onEvent<boolean>("closing", (event) => tell(event.payload)),
    stop: () => invoke("stop", { job }),
    reveal: (id) => invoke("reveal", { id }),
    openBin: () => invoke("open_bin"),
    openSource: (url) => invoke("open_source", { url }),
    chooseFolder: () => invoke<string | null>("choose_folder"),
  };
}
