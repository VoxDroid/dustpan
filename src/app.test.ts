import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App from "./App.svelte";
import { mockEngine } from "./dev/mock";
import { pass, stubDom } from "./test/dom";

let dom: ReturnType<typeof stubDom>;

beforeEach(() => {
  vi.useFakeTimers();
  localStorage.clear();
  dom = stubDom();
  // Tall enough that no row of a list is left undrawn.
  dom.room.height = 6000;
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
  delete document.documentElement.dataset.theme;
});

async function opened() {
  const engine = mockEngine();
  const view = render(App, { engine });
  await pass();
  return { engine, ...view };
}

async function scanned() {
  const app = await opened();
  await fireEvent.click(screen.getByRole("button", { name: /Look through/ }));
  await pass(20_000);
  return app;
}

const button = (name: RegExp | string) => screen.getByRole("button", { name });
const click = async (element: Element, ms = 100) => {
  await fireEvent.click(element);
  await pass(ms);
};
const press = async (key: string, more: KeyboardEventInit = {}, on: Element | Window = window) => {
  await fireEvent.keyDown(on, { key, ...more });
  await pass();
};
const options = () => screen.getAllByRole("option");
const list = () => screen.getByRole("listbox", { name: "What can go" });
const text = () => document.body.textContent ?? "";

describe("the start", () => {
  it("shows the drives and says where it would look", async () => {
    await opened();
    expect(text()).toContain("See what has settled");
    expect(text()).toContain("Made-up computer");
    const drive = button(/See what fills C:/);
    for (const event of ["mouseEnter", "mouseLeave", "focus", "blur"] as const) {
      await fireEvent[event](drive);
      await pass();
    }
    expect(dom.calls.some((c) => c.name === "strokeRect")).toBe(true);
  });

  it("looks through a chosen folder", async () => {
    await opened();
    await click(button("Choose a folder"), 20_000);
    expect(text()).toContain("can go");
    expect(text()).toContain("\\code, looked through in");
  });

  it("goes to the drive that is clicked", async () => {
    await opened();
    await click(button(/See what fills C:/), 2000);
    expect(screen.getByRole("tree", { name: "What fills the drive" })).toBeTruthy();
  });

  it("says why a folder cannot be looked in", async () => {
    const engine = mockEngine();
    engine.chooseFolder = async () => "C:\\Windows";
    render(App, { engine });
    await pass();
    await click(button("Choose a folder"));
    expect(screen.getByRole("alert").textContent).toContain("belongs to Windows");
  });

  it("shows bare rock when a look finds nothing", async () => {
    const engine = mockEngine();
    engine.scan = async (_roots, on) =>
      on({ type: "done", finds: [], left: [], caches: [], seconds: 1, stopped: false });
    render(App, { engine });
    await pass();
    await click(button(/Look through/));
    expect(screen.getByRole("heading", { name: "Bare rock" })).toBeTruthy();
    expect(button("Look again")).toBeTruthy();
  });
});

describe("the theme and the keys", () => {
  it("switches, and follows the system until somebody has chosen", async () => {
    await opened();
    dom.media.matches = true;
    dom.media.listeners.forEach((listener) => listener());
    await pass();
    expect(document.documentElement.dataset.theme).toBe("dark");
    dom.media.matches = false;
    dom.media.listeners.forEach((listener) => listener());
    await pass();
    expect(document.documentElement.dataset.theme).toBe("light");
    await click(button("Switch to dark"));
    expect(localStorage.getItem("theme")).toBe("dark");
    dom.media.listeners.forEach((listener) => listener());
    expect(document.documentElement.dataset.theme).toBe("dark");
    await click(button("Switch to light"));
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it("stops following the system when the window goes", async () => {
    const app = await opened();
    app.unmount();
    expect(dom.media.listeners.size).toBe(0);
  });

  it("shows the keys, and holds the other keys back meanwhile", async () => {
    await opened();
    await press("F1");
    const dialog = () => document.querySelector("dialog");
    expect(dialog()?.open).toBe(true);
    await press("F5");
    expect(text()).toContain("See what has settled");
    await click(dialog()!.querySelector("h2")!);
    expect(dialog()).toBeTruthy();
    await click(dialog()!);
    expect(dialog()).toBeNull();
    await click(button("Keys"));
    await click(button("Close"));
    expect(dialog()).toBeNull();
  });

  it("swallows the right click", async () => {
    await opened();
    expect(await fireEvent.contextMenu(window)).toBe(false);
  });
});

describe("the log", () => {
  it("counts while looking, and can be stopped", async () => {
    await opened();
    await press("F5");
    expect(text()).toContain("so far");
    expect(text()).toContain("files seen");
    await pass(300);
    expect(screen.getAllByRole("button", { name: /^Pick / })[0]).toHaveProperty("disabled", true);
    await press("Escape");
    await pass(20_000);
    expect(text()).toContain("You stopped it");
    await click(button("Look again"), 20_000);
    expect(text()).not.toContain("You stopped it");
  });

  it("can be stopped with the button", async () => {
    await opened();
    await press("F5");
    await click(button("Stop"), 20_000);
    expect(text()).toContain("You stopped it");
  });

  it("says that the first layers are coming", async () => {
    const engine = mockEngine();
    engine.scan = () => new Promise(() => {});
    render(App, { engine });
    await pass();
    await press("F5");
    expect(text()).toContain("The first layers show up");
  });

  it("is moved through and picked from with the keyboard", async () => {
    await scanned();
    await press("ArrowDown", {}, list());
    const first = list().getAttribute("aria-activedescendant");
    expect(first).toBeTruthy();
    for (const key of ["ArrowDown", "PageDown", "End", "PageUp", "Home", "ArrowUp"])
      await press(key, {}, list());
    expect(list().getAttribute("aria-activedescendant")).toBe(first);
    await press(" ", {}, list());
    expect(text()).toContain("in the pan");
    await press(" ", {}, list());
    expect(text()).not.toContain("in the pan");
    await press("x", {}, list());
    await press("Enter", {}, list());
    expect(text()).not.toContain("Before it goes");
    await press(" ", {}, list());
    await press("Enter", {}, list());
    expect(text()).toContain("Before it goes");
    await press("Escape");
    expect(text()).toContain("can go");
    await press("Escape");
    expect(list().getAttribute("aria-activedescendant")).toBeNull();
    await press("q");
  });

  it("is narrowed by words, and by kind", async () => {
    await scanned();
    const all = options().length;
    const box = screen.getByRole("searchbox", { name: "Find by name or path" });
    await press("f", { ctrlKey: true });
    expect(document.activeElement).toBe(box);
    await fireEvent.input(box, { target: { value: "nothing is called this" } });
    await pass();
    expect(text()).toContain("Nothing is called that");
    await click(button("Show them all"));
    expect(options()).toHaveLength(all);

    await fireEvent.input(box, { target: { value: "kettle" } });
    await pass();
    expect(options().length).toBeLessThan(all);
    await press("x", {}, box);
    await press("ArrowDown", {}, box);
    expect(document.activeElement).toBe(list());
    expect(list().getAttribute("aria-activedescendant")).toContain("kettle");
    await press("Enter", {}, box);
    await press("Escape");
    expect(options()).toHaveLength(all);

    await press("Escape");
    const kinds = () => [...document.querySelectorAll<HTMLButtonElement>("aside li button")];
    await click(kinds()[0]!);
    expect(options().length).toBeLessThan(all);
    await click(kinds()[1]!);
    await click(kinds()[0]!);
    expect(kinds()[1]!.getAttribute("aria-pressed")).toBe("true");
    await click(button("Show every kind"));
    expect(options()).toHaveLength(all);
  });

  it("can be put in order of age and kind", async () => {
    await scanned();
    dom.calls.length = 0;
    await click(screen.getByRole("radio", { name: "age" }));
    const written = () => dom.calls.filter((c) => c.name === "fillText").map((c) => String(c.args[0]));
    expect(written().some((t) => /day|week|month|year|hour|just now/.test(t))).toBe(true);
    await click(screen.getByRole("radio", { name: "kind" }));
    await click(screen.getByRole("radio", { name: "size" }));
    expect(written().some((t) => /GB$/.test(t))).toBe(true);
  });

  it("picks with the mouse, one or a whole group, into the pan", async () => {
    await scanned();
    await click(options()[0]!);
    expect(document.querySelector("article h2")?.textContent).toBeTruthy();
    await fireEvent.dblClick(options()[0]!);
    await pass();
    expect(options()[0]!.getAttribute("aria-selected")).toBe("true");
    await press("x", {}, options()[0]!);
    await click(button(/^Let go of kettle/));
    expect(options()[0]!.getAttribute("aria-selected")).toBe("false");
    await click(screen.getAllByRole("button", { name: "Pick all" })[0]!);
    expect(text()).toContain("in the pan");
    await click(button("Let go of all"));
    expect(text()).not.toContain("in the pan");
    await click(screen.getAllByRole("button", { name: "Pick all" })[0]!);
    await click(button("Empty the pan"));
    expect(text()).not.toContain("in the pan");
  });

  it("copies the command of a cache", async () => {
    await scanned();
    await press("ArrowDown", {}, list());
    await press("End", {}, list());
    const command = document.querySelector<HTMLButtonElement>("button.command")!;
    const before = command.textContent!.trim();
    await click(command);
    expect(dom.clipboard.writeText).toHaveBeenCalledWith(before);
    expect(command.textContent).toContain("Copied");
    await pass(2000);
    expect(command.textContent).toContain(before);
    expect(text()).toContain("Stays");
  });
});

describe("cleaning", () => {
  async function reviewing() {
    const app = await scanned();
    for (const group of screen.getAllByRole("button", { name: "Pick all" })) await click(group);
    await click(button("Review before it goes"), 1000);
    return app;
  }

  it("says where each thing goes before anything is moved", async () => {
    await reviewing();
    expect(text()).toContain("Nothing has been moved yet");
    expect(text()).toContain("As you saw it");
    expect(text()).toContain("it changed after you saw it");
    expect(text()).toContain("that stays");
    expect(button(/^Move .* to the bin/)).toHaveProperty("disabled", false);

    const [bin, forGood] = screen.getAllByRole("radio") as HTMLInputElement[];
    await click(forGood!, 1000);
    expect(text()).toContain("Goes for good");
    expect(text()).toContain("Goes to the bin");
    expect(text()).toContain("What needs a look still goes to the bin");
    const act = button(/^Delete .*, recycle/);
    expect(act).toHaveProperty("disabled", true);
    await fireEvent.input(screen.getByRole("textbox"), { target: { value: " Delete " } });
    await pass();
    expect(act).toHaveProperty("disabled", false);
    await click(bin!, 1000);
    expect(text()).toContain("As you saw it");
  });

  it("goes back to the list", async () => {
    await reviewing();
    await click(button("Back to the list"));
    expect(text()).toContain("can go");
  });

  it("shows each thing going, then what is left", async () => {
    const { engine } = await reviewing();
    const open = vi.spyOn(engine, "openBin");
    await click(button(/^Move .* to the bin/), 100);
    expect(text()).toContain("checked once more");
    expect(text()).toContain("Going");
    await pass(120_000);
    expect(text()).toContain("In the Recycle Bin");
    expect(text()).toContain("in use: python.exe");
    expect(text()).toContain("once you empty the Recycle Bin");
    expect(text()).toContain("What to do about the rest");
    await click(button("Open the Recycle Bin"));
    expect(open).toHaveBeenCalled();
    await press("Escape");
    expect(text()).toContain("can go");
  });

  it("can be stopped after the one it is at", async () => {
    await reviewing();
    await click(button(/^Move .* to the bin/), 100);
    await click(button("Stop after this one"), 120_000);
    expect(text()).toContain("You stopped it");
    expect(text()).toContain("It was not its turn yet");
    await click(button("Back to the list"));
    expect(text()).toContain("can go");
  });

  it("deletes for good once the word is typed", async () => {
    await reviewing();
    await click(screen.getAllByRole("radio")[1]!, 1000);
    await fireEvent.input(screen.getByRole("textbox"), { target: { value: "delete" } });
    await pass();
    await click(button(/^Delete .*, recycle/), 120_000);
    expect(text()).toContain("Deleted");
  });
});

describe("what fills the drive", () => {
  const tree = () => screen.getByRole("tree", { name: "What fills the drive" });
  const layers = () => screen.getAllByRole("treeitem");
  const selected = () => layers().find((l) => l.getAttribute("aria-selected") === "true")!;
  const titles = () => document.querySelectorAll(".title").length;

  async function explored() {
    const app = await opened();
    await press("2", { ctrlKey: true });
    await pass(2000);
    return app;
  }

  it("shows how far the reading is, and can be stopped", async () => {
    const { engine } = await opened();
    const stop = vi.spyOn(engine, "stop");
    await press("2", { ctrlKey: true });
    await pass(100);
    expect(text()).toContain("of C:\\ read");
    expect(text()).toContain("is used");
    await click(button("Stop"), 0);
    expect(stop).toHaveBeenCalled();
    await pass(2000);
    expect(text()).toContain("on C:\\");
  });

  it("is moved through with the keyboard", async () => {
    await explored();
    expect(text()).toContain("Click a layer to see it closer");
    const columns = titles();
    await press("ArrowDown", {}, tree());
    await press("ArrowDown", {}, tree());
    await press("ArrowUp", {}, tree());
    await press("ArrowLeft", {}, tree());
    expect(titles()).toBeLessThanOrEqual(columns);
    for (let i = 0; i < 6; i++) await press("ArrowLeft", {}, tree());
    expect(titles()).toBe(2);
    await press("ArrowUp", {}, tree());
    await press("Enter", {}, tree());
    expect(titles()).toBeGreaterThan(1);
    await press("ArrowRight", {}, tree());
    await press("x", {}, tree());
    // Down to a file, where there is nothing to go into.
    for (let i = 0; i < 8; i++) await press("ArrowRight", {}, tree());
    const deep = titles();
    await press("Enter", {}, tree());
    expect(titles()).toBe(deep);
  });

  it("opens a layer that is clicked, and offers what can go", async () => {
    await scanned();
    await press("2", { ctrlKey: true });
    await pass(2000);
    for (const name of ["Users", "sam", "code", "kettle", "target"]) {
      const layer = layers().findLast((l) => l.getAttribute("aria-label")?.startsWith(`${name},`));
      if (layer) await click(layer);
    }
    expect(document.querySelector(".foot")).toBeTruthy();
    expect(selected()).toBeTruthy();
    expect(dom.scrolled.length).toBeGreaterThan(0);
    await click(button("Pick it"));
    await click(button("Let go of it"));
    await click(button("See why"));
    expect(screen.getByRole("button", { name: "What can go" }).getAttribute("aria-current")).toBe("page");
  });

  it("is looked at again with F5 and the drive buttons, and keeps its place", async () => {
    const { engine } = await explored();
    const explore = vi.spyOn(engine, "explore");
    await press("F5");
    await pass(2000);
    await click(button("C:"), 2000);
    expect(explore).toHaveBeenCalledTimes(2);
    await press("1", { ctrlKey: true });
    await press("2", { ctrlKey: true });
    expect(tree()).toBeTruthy();
    expect(explore).toHaveBeenCalledTimes(2);
    await click(button("What can go"));
    await click(button("What fills the drive"));
    expect(explore).toHaveBeenCalledTimes(2);
  });

  it("is started from the title bar", async () => {
    await opened();
    await click(button("What fills the drive"), 2000);
    expect(tree()).toBeTruthy();
  });

  it("says why a drive could not be read", async () => {
    const engine = mockEngine();
    engine.explore = async () => {
      throw new Error("the drive is gone");
    };
    render(App, { engine });
    await pass();
    await press("2", { ctrlKey: true });
    expect(screen.getByRole("alert").textContent).toContain("the drive is gone");
    await press("F5");
    await press("ArrowDown", {}, tree());
    await press("Enter", {}, tree());
  });
});
