import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { pass, stubDom } from "../../test/dom";
import Section, { type SectionRow } from "./Section.svelte";
import Swatch from "./Swatch.svelte";

let dom: ReturnType<typeof stubDom>;

beforeEach(() => {
  vi.useFakeTimers();
  dom = stubDom();
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

const row = createRawSnippet((item: () => SectionRow) => ({ render: () => `<p>${item().key}</p>` }));
const layered = (key: string, size: number, band = 0): SectionRow => ({
  key,
  height: 50,
  layer: { size, rock: "brick", band },
});
const rows = [{ key: "head", height: 70 }, layered("a", 600), layered("b", 300), layered("c", 100, 1)];
const canvases = () => [...document.querySelectorAll("canvas")];
const list = () => screen.getByRole("listbox");
const made = (name: string) => dom.calls.filter((c) => c.name === name);
const props = { rows, row, label: "Layers", theme: "light" };

describe("the column of layers", () => {
  it("chooses the layer that is pointed at", async () => {
    const onchoose = vi.fn();
    render(Section, { ...props, onchoose });
    await pass(3000);
    const stone = canvases()[1]!;
    await fireEvent.mouseMove(stone, { clientX: 100, clientY: 20 });
    await pass(1000);
    expect(stone.classList.contains("pointer")).toBe(true);
    await fireEvent.click(stone, { clientX: 100, clientY: 20 });
    expect(onchoose).toHaveBeenCalledWith("a");
    expect(document.activeElement).toBe(list());
    expect(dom.scrolled).toContainEqual(expect.objectContaining({ behavior: "smooth" }));
    await fireEvent.mouseLeave(stone);
    expect(stone.classList.contains("pointer")).toBe(false);
  });

  it("chooses nothing beside the column, or below the last layer", async () => {
    const onchoose = vi.fn();
    render(Section, { ...props, onchoose });
    await pass(1000);
    const stone = canvases()[1]!;
    await fireEvent.click(stone, { clientX: 5, clientY: 20 });
    await fireEvent.click(stone, { clientX: 500, clientY: 20 });
    await fireEvent.click(stone, { clientX: 100, clientY: 5000 });
    expect(onchoose).not.toHaveBeenCalled();
  });

  it("passes the wheel on to the list, and lights the row that the mouse is on", async () => {
    render(Section, props);
    await pass(1000);
    await fireEvent.wheel(canvases()[1]!, { deltaY: 40 });
    expect(dom.scrolled).toContainEqual({ top: 40 });
    for (const item of document.querySelectorAll(".row")) {
      await fireEvent.mouseEnter(item);
      await pass(100);
      await fireEvent.mouseLeave(item);
    }
    await fireEvent.scroll(list());
    expect(list().getAttribute("aria-activedescendant")).toBeNull();
  });

  it("scrolls a row into view", async () => {
    dom.room.height = 100;
    const many = Array.from({ length: 30 }, (_, i) => layered(`r${i}`, 30 - i));
    const view = render(Section, { ...props, rows: many });
    await pass(1000);
    const section = view.component as unknown as { reveal(key: string): void; focus(): void };
    section.reveal("nothing");
    section.reveal("r20");
    expect(list().scrollTop).toBeGreaterThan(0);
    await fireEvent.scroll(list());
    await pass();
    section.reveal("r1");
    expect(list().scrollTop).toBe(0);
    await fireEvent.scroll(list());
    await pass();
    section.reveal("r20");
    await fireEvent.scroll(list());
    await pass();
    section.reveal("r10");
    expect(list().scrollTop).toBe(492);
    section.focus();
    expect(document.activeElement).toBe(list());
  });

  it("lets what has gone crumble to the ground", async () => {
    const view = render(Section, props);
    await pass(3000);
    dom.calls.length = 0;
    await view.rerender({ gone: (key: string) => key === "a" });
    await pass(100);
    expect(made("fillRect").some((c) => c.args[2] === 2.4)).toBe(true);
    await pass(5000);
    dom.calls.length = 0;
    await view.rerender({ cursor: "b" });
    await pass(1000);
    expect(made("fillRect").some((c) => c.args[2] === 2.4)).toBe(false);
  });

  it("only takes it away when motion is not wanted", async () => {
    dom.media.matches = true;
    const view = render(Section, props);
    await pass(100);
    dom.calls.length = 0;
    await view.rerender({ gone: (key: string) => key === "a", taken: (key: string) => key === "b" });
    await pass(100);
    expect(made("fillRect").some((c) => c.args[2] === 2.4)).toBe(false);
  });

  it("copes with more layers than there are pixels", async () => {
    dom.room.width = 600;
    const many = [layered("big", 1_000_000), ...Array.from({ length: 2000 }, (_, i) => layered(`t${i}`, 1))];
    const view = render(Section, {
      ...props,
      rows: many,
      cursor: "t0",
      marks: [
        { at: 0, text: "0" },
        { at: 1, text: "close" },
        { at: 1_000_500, text: "deep" },
      ],
    });
    await pass(1000);
    await view.rerender({ taken: (key: string) => key === "t1", gone: (key: string) => key === "t2" });
    await pass(1000);
    await fireEvent.mouseEnter(document.querySelectorAll(".row")[1]!);
    await pass(100);
    const written = made("fillText").map((c) => c.args[0]);
    expect(written).toContain("0");
    expect(written).not.toContain("close");
    expect(made("fillRect").length).toBeLessThan(5000);
  });

  it("draws no ruler for layers without size", async () => {
    render(Section, { ...props, rows: [layered("z", 0, 1)], marks: [{ at: 0, text: "0" }] });
    await pass(100);
    expect(made("fillText")).toHaveLength(0);
  });

  it("draws nothing before it has a size", async () => {
    dom.room.width = 0;
    dom.room.height = 0;
    render(Section, props);
    await pass(100);
    expect(made("strokeRect")).toHaveLength(0);
  });
});

describe("a swatch", () => {
  it("copes with pieces of no size, and can go without a frame", async () => {
    render(Swatch, {
      pieces: [
        { key: "a", rock: "sand", size: 0 },
        { key: "b", rock: "soil", size: 0 },
      ],
      width: 50,
      height: 10,
      theme: "light",
      framed: false,
    });
    await pass();
    expect(made("strokeRect")).toHaveLength(0);
  });
});
