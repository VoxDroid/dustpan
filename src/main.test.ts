import { afterEach, describe, expect, it, vi } from "vitest";

const mount = vi.hoisted(() => vi.fn());
vi.mock("svelte", () => ({ mount }));
vi.mock("./App.svelte", () => ({ default: {} }));
vi.mock("./lib/engine", () => ({ connect: async () => "engine" }));

afterEach(() => {
  document.body.innerHTML = "";
  vi.resetModules();
});

describe("starting", () => {
  it("puts the window into the page", async () => {
    document.body.innerHTML = '<div id="app"></div>';
    await import("./main");
    expect(mount).toHaveBeenCalledWith(expect.anything(), {
      target: document.getElementById("app"),
      props: { engine: "engine" },
    });
  });

  it("says when the page has no place for it", async () => {
    await expect(import("./main")).rejects.toThrow("no #app");
  });
});
