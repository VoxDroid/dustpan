import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { connect } from "./engine";

const tauri = vi.hoisted(() => ({
  invoke: vi.fn(async (..._: unknown[]) => undefined as unknown),
  listen: vi.fn(async (_name: string, on: (event: { payload: boolean }) => void) => {
    on({ payload: true });
    return () => {};
  }),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: tauri.invoke,
  Channel: class {
    onmessage: (event: unknown) => void = () => {};
  },
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: tauri.listen }));

afterEach(() => {
  vi.unstubAllEnvs();
  delete (window as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__;
});

describe("in a browser", () => {
  it("gets the made-up engine while developing", async () => {
    const engine = await connect();
    expect((await engine.overview()).demo).toBe(true);
    await engine.reveal(1);
    await engine.openBin();
    expect(await engine.names(0)).toBeInstanceOf(Array);
    const open = vi.spyOn(window, "open").mockImplementation(() => null);
    await engine.openSource("https://example.org");
    expect(open).toHaveBeenCalledWith("https://example.org");
    open.mockRestore();
    expect(() => engine.onClosing(() => {})).not.toThrow();
  });

  it("refuses when it was built to be an app", async () => {
    vi.stubEnv("DEV", false);
    await expect(connect()).rejects.toThrow("has to run in its own window");
  });
});

describe("in the app", () => {
  beforeEach(() => {
    (window as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__ = {};
    tauri.invoke.mockClear();
  });

  it("asks the engine, and numbers each job", async () => {
    const engine = await connect();
    const on = vi.fn();
    await engine.overview();
    await engine.scan(["C:\\a"], on);
    await engine.explore("C:\\", on);
    await engine.folder("C:\\a");
    await engine.review([1], false);
    await engine.clean("t", [1], true, on);
    await engine.names(1);
    await engine.stop();
    await engine.reveal(2);
    await engine.openBin();
    await engine.openSource("u");
    await engine.chooseFolder();
    const calls = tauri.invoke.mock.calls;
    expect(calls.map((c) => c[0])).toEqual([
      "overview", "scan", "explore", "folder", "review", "clean", "names", "stop", "reveal",
      "open_bin", "open_source", "choose_folder",
    ]); // prettier-ignore
    expect(calls[1]![1]).toMatchObject({ job: 1, roots: ["C:\\a"], events: { onmessage: on } });
    expect(calls[5]![1]).toMatchObject({ job: 4, token: "t", ids: [1], permanent: true });
    expect(calls[7]![1]).toEqual({ job: 4 });
  });

  it("tells when the window is being closed", async () => {
    const engine = await connect();
    const tell = vi.fn();
    engine.onClosing(tell);
    await Promise.resolve();
    expect(tauri.listen).toHaveBeenCalledWith("closing", expect.any(Function));
    expect(tell).toHaveBeenCalledWith(true);
  });
});
