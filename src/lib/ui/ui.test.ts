import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { pass, stubDom } from "../../test/dom";
import { checked, drives, engine, find, folder } from "../../test/fixtures";
import type { Engine, Find } from "../contract";
import { keyOf, Survey, type Outcome } from "../survey.svelte";
import Bare from "./Bare.svelte";
import Explore from "./Explore.svelte";
import Mark from "./Mark.svelte";
import Review from "./Review.svelte";
import Specimen from "./Specimen.svelte";
import Start from "./Start.svelte";
import TitleBar from "./TitleBar.svelte";

const frame = vi.hoisted(() => {
  const window = {
    maximized: false,
    resized: () => {},
    off: vi.fn(),
    isMaximized: async () => window.maximized,
    onResized: async (on: () => void) => ((window.resized = on), window.off),
    minimize: vi.fn(),
    toggleMaximize: vi.fn(),
    close: vi.fn(),
  };
  return window;
});
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => frame }));

let dom: ReturnType<typeof stubDom>;

beforeEach(() => {
  vi.useFakeTimers();
  dom = stubDom();
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
  delete (window as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__;
});

const text = () => document.body.textContent!.replace(/\s+/g, " ");
const button = (name: RegExp | string) => screen.getByRole("button", { name });
const click = async (element: Element) => {
  await fireEvent.click(element);
  await pass();
};

async function surveyed(over: Partial<Engine> = {}) {
  const survey = new Survey(engine(over));
  await survey.open();
  return survey;
}

describe("the mark", () => {
  it("is as big as asked", () => {
    render(Mark);
    expect(document.querySelector("svg")!.getAttribute("width")).toBe("22");
  });
});

describe("the title bar", () => {
  const props = { theme: "light" as const, ontheme: () => {}, onkeys: () => {} };

  it("works the frame of its own window inside the app", async () => {
    (window as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__ = {};
    const view = render(TitleBar, { ...props, survey: await surveyed() });
    await vi.waitFor(() => expect(button("Maximize")).toBeTruthy());
    await pass();
    await click(button("Minimize"));
    await click(button("Maximize"));
    await click(button("Close"));
    await vi.waitFor(() => expect(frame.close).toHaveBeenCalled());
    expect(frame.minimize).toHaveBeenCalled();
    expect(frame.toggleMaximize).toHaveBeenCalled();
    frame.maximized = true;
    frame.resized();
    await vi.waitFor(() => expect(button("Restore")).toBeTruthy());
    view.unmount();
    expect(frame.off).toHaveBeenCalled();
    frame.maximized = false;
  });

  it("has no frame in a browser, and explores C: when no drive is known", async () => {
    const survey = new Survey(engine());
    const explore = vi.spyOn(survey, "explore");
    render(TitleBar, { ...props, survey });
    expect(screen.queryByRole("button", { name: "Close" })).toBeNull();
    await click(button("What fills the drive"));
    expect(explore).toHaveBeenCalledWith("C:\\");
  });
});

describe("the start", () => {
  it("has words before anything is known", () => {
    render(Start, { survey: new Survey(engine()), theme: "light" });
    expect(text()).toContain("Look through my folder");
  });

  it("draws the drives, marks the one that is pointed at and opens it", async () => {
    const survey = await surveyed();
    const explore = vi.spyOn(survey, "explore").mockResolvedValue();
    const choose = vi.spyOn(survey, "chooseFolder").mockResolvedValue();
    render(Start, { survey, theme: "light" });
    await pass();
    const drive = button(/See what fills C:/);
    expect(drive.style.height).not.toBe("");
    const drawn = () => dom.calls.filter((call) => call.name === "strokeRect").length;
    for (const event of [fireEvent.mouseEnter, fireEvent.mouseLeave, fireEvent.focus, fireEvent.blur]) {
      const before = drawn();
      await event(drive);
      await pass();
      expect(drawn()).toBeGreaterThan(before);
    }
    await click(drive);
    expect(explore).toHaveBeenCalledWith("C:\\");
    await click(button("Choose a folder"));
    expect(choose).toHaveBeenCalled();
  });

  it("says what went wrong", async () => {
    const survey = await surveyed();
    survey.error = "The drive did not answer.";
    render(Start, { survey, theme: "light" });
    expect(screen.getByRole("alert").textContent).toBe("The drive did not answer.");
  });
});

describe("bare rock", () => {
  const left = (n: number) =>
    Array.from({ length: n }, (_, i) => ({
      name: `n${i}`,
      path: `C:\\p${i}`,
      place: `place${i}`,
      title: "t",
      why: "why",
    }));

  it("says what was looked in, and offers to look elsewhere", async () => {
    const survey = await surveyed();
    const choose = vi.spyOn(survey, "chooseFolder");
    const scan = vi.spyOn(survey, "scan");
    render(Bare, { survey, theme: "light" });
    expect(text()).toContain("Nothing in C:\\Users\\sam that a tool");
    await click(button("Choose another folder"));
    await click(button("Look again"));
    expect(choose).toHaveBeenCalled();
    expect(scan).toHaveBeenCalled();
  });

  it("names the one folder that stays", async () => {
    const survey = await surveyed();
    survey.roots = ["D:\\a", "D:\\b"];
    survey.stopped = true;
    survey.left = left(1);
    render(Bare, { survey, theme: "light" });
    expect(text()).toContain("stopped before anything was found in D:\\a, D:\\b");
    expect(text()).toContain("One folder looks like it, and stays");
  });

  it("counts several, and shows the first five", async () => {
    dom.room.height = 0;
    const survey = await surveyed();
    survey.left = left(7);
    render(Bare, { survey, theme: "light" });
    expect(text()).toContain("7 folders look like it, and stay");
    expect(screen.getAllByRole("listitem")).toHaveLength(5);
    expect(document.querySelector("canvas")).toBeNull();
  });
});

describe("one find, closer", () => {
  async function shown(more: Partial<Find>, over: Partial<Engine> = {}) {
    const survey = await surveyed(over);
    const one = find(1, "kettle", 2048, more);
    survey.finds = [one];
    render(Specimen, { find: one, survey, theme: "light", now: 1000 });
    await pass();
    return { survey, one };
  }
  const proof = (file: string, place: "next to it" | "in it") => ({ text: `${file} ${place}`, file });

  it("shows the folder with what gives it away", async () => {
    await shown({
      evidence: [
        proof("Cargo.toml", "next to it"),
        proof("other.txt", "next to it"),
        proof(".rustc_info.json", "in it"),
        proof("odd.bin", "in it"),
        { text: "git has no files of it", file: null },
      ],
    });
    expect(text()).toContain("How dustpan knows");
    expect(text()).toContain("a Rust project");
    expect(text()).toContain("Git has no files of it");
    expect(document.querySelectorAll(".tree li")).toHaveLength(6);
  });

  it("copies the command that gets it back", async () => {
    await shown({ place: "target" });
    await click(button("cargo build"));
    expect(dom.clipboard.writeText).toHaveBeenCalledWith("cargo build");
    expect(text()).toContain("Copied");
    await pass(2000);
    expect(button("cargo build")).toBeTruthy();
    expect(text()).toContain("Where it is");
  });

  for (const [lock, command] of [
    ["pnpm-lock.yaml", "pnpm install"],
    ["yarn.lock", "yarn install --frozen-lockfile"],
    ["package-lock.json", "npm ci"],
  ] as const) {
    it(`names the one command that fits ${lock}`, async () => {
      await shown({
        rule: "node-modules",
        evidence: [proof(".package-lock.json", "in it"), proof(lock, "next to it")],
      });
      expect(button(command)).toBeTruthy();
    });
  }

  it("writes a sentence where there is no command", async () => {
    await shown({ rebuild: "open the project again" });
    expect(text()).toContain("Open the project again");
  });

  it("leaves a python command as it is", async () => {
    await shown({ rebuild: "python -m venv .venv" });
    expect(document.querySelector(".back")!.textContent).toBe("python -m venv .venv");
  });

  it("lists the biggest of many, and all of them when asked", async () => {
    const all = [
      { name: "a\\b\\c", size: 2 },
      { name: "d", size: 1 },
      { name: "e", size: 1 },
    ];
    const names = vi.fn(async () => all);
    await shown({ parts: 3, biggest: all.slice(0, 1) }, { names });
    expect(text()).toContain("The biggest of 3");
    await click(button("Show all 3"));
    expect(text()).toContain("All 3");
    expect(screen.queryByRole("button", { name: "Show all 3" })).toBeNull();
    expect(text()).toContain("b\\c");
  });

  it("picks it, shows it, and opens the source", async () => {
    const reveal = vi.fn(async () => undefined);
    const openSource = vi.fn(async () => undefined);
    const { survey, one } = await shown({}, { reveal, openSource });
    await click(button("Show in Explorer"));
    await click(button("What the rule rests on"));
    await click(button("Pick it"));
    expect(reveal).toHaveBeenCalledWith(1);
    expect(openSource).toHaveBeenCalledWith(one.source);
    expect(survey.picked.has(keyOf(one))).toBe(true);
    await click(button("Let go of it"));
    expect(survey.picked.size).toBe(0);
  });
});

describe("the review and what came of it", () => {
  const things = [
    find(1, "kettle", 100, { parts: 3, title: "kettle" }),
    find(2, "lantern", 100, { level: "check" }),
    find(3, "plotter", 100),
  ];
  const outcome = (find: Find, more: Partial<Outcome> = {}): Outcome => ({
    find,
    state: "gone",
    text: "",
    gone: 1,
    size: find.size,
    moved: false,
    ...more,
  });

  async function reviewing(over: Partial<Engine> = {}) {
    const survey = await surveyed(over);
    survey.finds = things;
    for (const thing of things) survey.toggle(thing);
    await survey.startReview();
    render(Review, { survey, theme: "light" });
    await pass();
    return survey;
  }

  async function result(outcomes: Outcome[], set: (survey: Survey) => void = () => {}) {
    const survey = await surveyed();
    survey.outcomes = outcomes;
    survey.step = "result";
    set(survey);
    render(Review, { survey, theme: "light" });
    await pass();
    return survey;
  }

  it("says what of a line stays, and what has left the list", async () => {
    await reviewing({
      review: async () => ({
        token: "t",
        items: [checked(1, { count: 1, why: "in use" }), checked(3, { goes: "delete" })],
      }),
    });
    expect(text()).toContain("1 go, 2 stay: in use");
    expect(text()).toContain("Stays: it is not in the list any more");
    expect(text()).toContain("and 3 that stay");
    expect(button("Delete 1, recycle 1")).toBeTruthy();
  });

  it("offers only to delete when all of it would be", async () => {
    await reviewing({
      review: async (ids) => ({ token: "t", items: ids.map((id) => checked(id, { goes: "delete" })) }),
    });
    expect(button(/^Delete 3 things$/)).toBeTruthy();
  });

  it("waits while it looks again, and says what went wrong", async () => {
    let fail = (_: Error) => {};
    const survey = await surveyed({ review: () => new Promise((_, reject) => (fail = reject)) });
    survey.finds = things;
    survey.toggle(things[0]!);
    void survey.startReview();
    await pass();
    render(Review, { survey, theme: "light" });
    expect(text()).toContain("Looking again");
    fail(new Error("the engine fell over"));
    await pass();
    expect(screen.getByRole("alert").textContent).toBe("the engine fell over");
  });

  it("does not clean with administrator rights", async () => {
    await reviewing({
      overview: async () => ({ version: "3", demo: false, admin: true, home: "h", drives }),
    });
    expect(text()).toContain("does not clean with administrator rights");
    expect(screen.queryByRole("button", { name: /to the bin$/ })).toBeNull();
  });

  it("says that the window closes after this one", async () => {
    const survey = await surveyed();
    survey.outcomes = [outcome(things[0]!, { state: "waiting" })];
    survey.step = "cleaning";
    survey.closing = true;
    render(Review, { survey, theme: "light" });
    expect(text()).toContain("Starting. The window closes as soon as this one is done");
    expect(text()).toContain("0 of 1");
  });

  it("points at what is not where it was", async () => {
    const survey = await result(
      [outcome(things[0]!, { state: "stayed", moved: true, text: "it is in the bin", gone: 0, size: 0 })],
      (survey) => (survey.error = "something odd"),
    );
    expect(text()).toContain("1 thing did not go and is not where it was");
    expect(text()).toContain("Have a look: it is in the bin");
    expect(text()).toContain("history.jsonl");
    expect(text()).not.toContain("everything stayed");
    expect(text()).toContain("as before");
    expect(screen.getByRole("alert").textContent).toBe("something odd");
    await click(button("Back to the list"));
    expect(survey.step).toBe("log");
    expect(survey.error).toBe("");
  });

  it("counts what moved apart from what stayed", async () => {
    await result([
      outcome(things[0]!, { state: "stayed", moved: true, text: "x", gone: 0, size: 0 }),
      outcome(things[1]!, { state: "part", moved: true, text: "y", gone: 0, size: 0 }),
      outcome(things[2]!, { state: "part", text: "in use", gone: 2 }),
    ]);
    expect(text()).toContain("2 things did not go and are not where they were");
    expect(text()).toContain("1 thing stayed, with the reason");
    expect(text()).toContain("2 things gone. in use");
  });

  it("says nothing of a plan when it only went wrong", async () => {
    await result([], (survey) => (survey.error = "no"));
    expect(text()).not.toContain("as planned");
  });

  it("says that all went as planned, and that space is free now", async () => {
    await result([outcome(things[0]!)], (survey) => (survey.permanent = true));
    expect(text()).toContain("Everything went as planned");
    expect(text()).toContain("free on C: now.");
    expect(text()).toContain("Deleted");
  });
});

describe("the drive", () => {
  const part = (name: string, size: number, more = {}) => ({
    name,
    path: `C:\\${name}`,
    size,
    folder: false,
    find: null,
    veins: [],
    mostly: null,
    ...more,
  });

  it("describes the layer that is chosen, and names what is too small", async () => {
    const survey = await surveyed({ explore: async () => root });
    const root = folder("C:\\", {
      size: 1000,
      parts: [
        part("films", 500, { mostly: "disks", veins: [{ rule: "rust-target", size: 100 }] }),
        part("misc", 300),
      ],
      rest: { count: 4, size: 200 },
    });
    await survey.explore("C:\\");
    render(Explore, { survey, theme: "light" });
    await pass();
    expect(text()).toContain("4 smaller");
    const layers = () => screen.getAllByRole("treeitem");
    await click(layers()[0]!);
    expect(text()).toContain("mostly disk images");
    expect(text()).toContain("of it can go");
    await click(layers()[1]!);
    expect(text()).not.toContain("mostly");
    await click(layers()[2]!);
    expect(text()).toContain("Click a layer");
  });

  it("calls them small files when their number is not known, and shows an empty folder", async () => {
    const survey = await surveyed();
    survey.columns = [folder("C:\\", { size: 10, rest: { count: 0, size: 10 } })];
    survey.view = "drive";
    render(Explore, { survey, theme: "light" });
    await pass();
    expect(text()).toContain("small files");
    survey.columns = [folder("C:\\")];
    await pass();
    await fireEvent.keyDown(screen.getByRole("tree"), { key: "ArrowDown" });
    expect(screen.queryAllByRole("treeitem")).toHaveLength(0);
  });

  it("has no drives to offer before anything is known", () => {
    const survey = new Survey(engine());
    render(Explore, { survey, theme: "light" });
    expect(screen.queryAllByRole("button")).toHaveLength(0);
  });
});
