import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Checked, CleanEvent, Engine, Find, Folder, ScanEvent } from "./contract";
import { keyOf, Survey } from "./survey.svelte";

const find = (id: number, name: string, size: number, more: Partial<Find> = {}): Find => ({
  id, name, size, rule: "rust-target", title: "Rust build", path: `C:\\Users\\sam\\code\\${name}\\target`,
  place: `code\\${name}\\target`, files: 3, changed: id, level: "safe", evidence: [], rebuild: "cargo build",
  source: "https://example.org", parts: 1, biggest: [], ...more,
}); // prettier-ignore

const kettle = find(1, "kettle", 600);
const lantern = find(2, "lantern", 200);
const plotter = find(3, "plotter", 100, { rule: "python-venv", title: "Python venv", level: "check" });

const fine = (id: number, permanent = false): Checked => ({
  id,
  why: "",
  goes: permanent ? "delete" : "recycle",
  count: 1,
  size: [600, 200, 100][id - 1]!,
});

function engine(over: Partial<Engine> = {}): Engine {
  return {
    overview: async () => ({ version: "2", demo: true, admin: false, home: "C:\\Users\\sam", drives: [] }),
    scan: async (_roots, on) => {
      on({ type: "find", find: { ...kettle, id: 99 } });
      on({
        type: "done",
        finds: [kettle, lantern, plotter],
        left: [],
        caches: [],
        seconds: 1,
        stopped: false,
      });
    },
    explore: async () => folder("C:\\"),
    folder: async (path) => folder(path),
    review: vi.fn(async (ids: number[], permanent: boolean) => ({
      token: "t",
      items: ids.map((id) => fine(id, permanent)),
    })),
    clean: vi.fn(async () => undefined),
    stop: vi.fn(async () => undefined),
    names: async () => [],
    onClosing: () => undefined,
    reveal: async () => undefined,
    openBin: async () => undefined,
    openSource: async () => undefined,
    chooseFolder: async () => null,
    ...over,
  };
}

const folder = (path: string): Folder => ({
  path,
  size: 0,
  parts: [],
  rest: { count: 0, size: 0 },
  locked: 0,
});

async function scanned(over: Partial<Engine> = {}) {
  const survey = new Survey(engine(over));
  await survey.open();
  await survey.scan([]);
  return survey;
}

describe("looking", () => {
  it("replaces what was shown while scanning by the list at the end", async () => {
    const survey = await scanned();
    expect(survey.finds.map((f) => f.id)).toEqual([1, 2, 3]);
    expect(survey.busy).toBe(false);
    expect(survey.total).toBe(900);
  });

  it("shows safe things first, each group with its own head", async () => {
    const survey = await scanned();
    expect(survey.rows.map((r) => r.key)).toEqual([
      "head-safe",
      keyOf(kettle),
      keyOf(lantern),
      "head-check",
      keyOf(plotter),
    ]);
    survey.order = "age";
    expect(survey.shown.map((f) => f.name)).toEqual(["plotter", "lantern", "kettle"]);
  });

  it("finds every word, in any order, in name, path or kind", async () => {
    const survey = await scanned();
    survey.filter = "RUST lant";
    expect(survey.shown).toEqual([lantern]);
    survey.filter = "";
    survey.kinds.add("Python venv");
    expect(survey.shown).toEqual([plotter]);
  });

  it("says why it could not look, and stays usable", async () => {
    const survey = await scanned({
      scan: async () => {
        throw "There is no folder D:\\gone.";
      },
    });
    expect(survey.error).toBe("There is no folder D:\\gone.");
    expect([survey.step, survey.busy]).toEqual(["start", false]);
  });
});

describe("picking", () => {
  let survey: Survey;
  beforeEach(async () => void (survey = await scanned()));

  it("picks and lets go", () => {
    survey.toggle(kettle);
    survey.toggle(plotter);
    expect([survey.pickedSize, survey.picks.length]).toEqual([700, 2]);
    survey.toggle(kettle);
    expect(survey.picks).toEqual([plotter]);
  });

  it("picks all of a group, but only what is shown", () => {
    survey.filter = "kettle";
    survey.toggleAll("safe");
    expect(survey.picks).toEqual([kettle]);
    survey.filter = "";
    survey.toggleAll("safe");
    expect(survey.picks).toEqual([kettle, lantern]);
    survey.toggleAll("safe");
    expect(survey.picks).toEqual([]);
  });

  it("walks over the heads with the arrow keys", () => {
    survey.move(1);
    survey.move(1);
    survey.move(1);
    expect(survey.current).toEqual(plotter);
    survey.move(1);
    expect(survey.current).toEqual(plotter);
    survey.move(-1e6);
    expect(survey.current).toEqual(kettle);
  });
});

describe("cleaning", () => {
  it("cannot start without a review", async () => {
    const calls = engine();
    const survey = new Survey(calls);
    await survey.scan([]);
    survey.toggle(kettle);
    await survey.clean();
    expect(calls.clean).not.toHaveBeenCalled();
  });

  it("leaves out what the review turned down, and uses its token once", async () => {
    const clean = vi.fn(async (_t: string, _i: number[], _p: boolean, on: (e: CleanEvent) => void) => {
      on({ type: "working", id: 1 });
      on({ type: "result", id: 1, done: true, text: "", gone: 1, size: 600, moved: false, left: null });
      on({ type: "done", stopped: false, drives: [] });
    });
    const survey = await scanned({
      review: async (ids) => ({
        token: "t",
        items: ids.map((id) =>
          id === 2 ? { ...fine(id), why: "it changed after you saw it", count: 0, size: 0 } : fine(id),
        ),
      }),
      clean,
    });
    survey.toggle(kettle);
    survey.toggle(lantern);
    await survey.startReview();
    expect(survey.goes.map((g) => g.find)).toEqual([kettle]);
    await survey.clean();
    expect(survey.step).toBe("result");
    expect(survey.finds).toEqual([lantern, plotter]);
    expect(survey.outcomes.map((o) => o.state)).toEqual(["gone"]);
    await survey.clean();
    expect(clean).toHaveBeenCalledTimes(1);
    expect(clean.mock.calls[0]!.slice(0, 3)).toEqual(["t", [1], false]);
  });

  it("reviews again when the way it goes is changed", async () => {
    const survey = await scanned();
    survey.toggle(kettle);
    await survey.startReview();
    await survey.setPermanent(true);
    expect(survey.checked).toEqual([fine(1, true)]);
  });

  it("keeps what did not go, with the reason, and what was not reached", async () => {
    const survey = await scanned({
      clean: async (_token, _ids, _permanent, on) => {
        on({
          type: "result",
          id: 1,
          done: false,
          text: "in use",
          gone: 0,
          size: 0,
          moved: false,
          left: kettle,
        });
        on({ type: "done", stopped: true, drives: [] });
      },
    });
    survey.toggle(kettle);
    survey.toggle(lantern);
    await survey.startReview();
    await survey.clean();
    expect(survey.outcomes.map((o) => [o.state, o.text])).toEqual([
      ["stayed", "in use"],
      ["stayed", "It was not its turn yet."],
    ]);
    expect(survey.finds).toHaveLength(3);
    expect(survey.stopped).toBe(true);
  });
});

/** An engine whose reviews end when the test says so. It is stopped the way the real one is. */
function patient() {
  const open: { ids: number[]; permanent: boolean; end: () => void }[] = [];
  const clean = vi.fn(async (_token: string, _ids: number[], _permanent: boolean) => undefined);
  const over: Partial<Engine> = {
    review: (ids, permanent) =>
      new Promise((ok) => {
        const token = `${ids}/${permanent}`;
        open.push({
          ids,
          permanent,
          end: () => ok({ token, items: ids.map((id) => fine(id, permanent)) }),
        });
      }),
    clean,
  };
  return { open, clean, over };
}
const settle = () => new Promise((done) => setTimeout(done));

describe("a review stands for exactly what is on the screen", () => {
  it("drops the answer for the other way", async () => {
    const { open, clean, over } = patient();
    const survey = await scanned(over);
    survey.toggle(kettle);
    void survey.startReview();
    await settle();
    open[0]!.end();
    await settle();
    void survey.setPermanent(true);
    await settle();
    void survey.setPermanent(false);
    await settle();
    // The engine looks at one thing at a time, so the new question waits for the old answer.
    expect(open).toHaveLength(2);
    open[1]!.end();
    await settle();
    expect([survey.checked, survey.goes]).toEqual([null, []]);
    await survey.clean();
    expect(clean).not.toHaveBeenCalled();
    open[2]!.end();
    await settle();
    await survey.clean();
    expect(clean.mock.calls[0]!.slice(0, 3)).toEqual(["1/false", [1], false]);
  });

  it("drops the answer for the list before", async () => {
    const { open, clean, over } = patient();
    const survey = await scanned(over);
    survey.toggle(kettle);
    survey.toggle(lantern);
    void survey.startReview();
    await settle();
    survey.back();
    survey.toggle(kettle);
    void survey.startReview();
    await settle();
    open[0]!.end();
    await settle();
    expect(survey.checked).toBeNull();
    open[1]!.end();
    await settle();
    await survey.clean();
    expect(clean.mock.calls[0]!.slice(0, 2)).toEqual(["2/false", [2]]);
  });

  it("ends when something is picked or let go of elsewhere", async () => {
    const survey = await scanned();
    for (const change of [
      () => survey.toggle(lantern),
      () => survey.toggleAll("check"),
      () => survey.letGo(),
    ]) {
      if (!survey.picked.size) survey.toggle(kettle);
      await survey.startReview();
      expect(survey.goes.length).toBeGreaterThan(0);
      change();
      expect([survey.step, survey.goes]).toEqual(["log", []]);
      await survey.clean();
      expect(survey.step).toBe("log");
    }
  });

  it("does not start a scan before the engine has let go of it", async () => {
    const { open, over } = patient();
    const scan = vi.fn(engine().scan);
    const survey = await scanned({ ...over, scan });
    survey.toggle(kettle);
    void survey.startReview();
    await settle();
    const again = survey.scan();
    await settle();
    expect(scan).toHaveBeenCalledTimes(1);
    open[0]!.end();
    await again;
    expect(scan).toHaveBeenCalledTimes(2);
  });
});

it("shows what is left of a line, and takes gone finds out of the drive", async () => {
  const many = find(1, "many", 600, { parts: 5 });
  const left = { ...many, parts: 2, size: 100 };
  const asked = vi.fn(async (path: string) => folder(path));
  const survey = await scanned({
    folder: asked,
    review: async () => ({
      token: "t",
      items: [{ id: 1, why: "it changed", goes: "recycle", count: 3, size: 500 }],
    }),
    clean: async (_token, _ids, _permanent, on) =>
      on({ type: "result", id: 1, done: false, text: "", gone: 3, size: 500, moved: false, left }),
  });
  await survey.explore("C:\\");
  asked.mockClear();
  survey.toggle(kettle);
  await survey.startReview();
  expect(survey.goesSize).toBe(500);
  await survey.clean();
  expect(survey.finds.find((f) => f.id === 1)).toEqual(left);
  expect(survey.outcomes[0]!.state).toBe("part");
  expect(asked).toHaveBeenCalledWith("C:\\");
});

it("does not let a late answer bring back the drive of the scan before", async () => {
  const waiting: (() => void)[] = [];
  let hold = false;
  const survey = await scanned({
    folder: (path) => {
      const made = { ...folder(path), size: waiting.length };
      return hold ? new Promise((ok) => waiting.push(() => ok(made))) : Promise.resolve(made);
    },
  });
  await survey.explore("C:\\");
  hold = true;
  const first = survey.scan();
  await settle();
  expect(waiting).toHaveLength(1);
  // The second scan starts while the drawing after the first is still under way.
  const drawn = [folder("C:\\")];
  survey.columns = drawn;
  const second = survey.scan();
  await settle();
  waiting[0]!();
  await first;
  expect(survey.columns).toEqual([]);
  waiting[1]!();
  await second;
  expect(survey.columns.map((c) => c.size)).toEqual([1]);
});

it("names what is neither gone nor in its place, and takes it out of the list", async () => {
  const survey = await scanned({
    clean: async (_token, _ids, _permanent, on) => {
      const text = "2 items could not be deleted, what is left is in C:\\.dustpan-1";
      on({ type: "result", id: 1, done: false, text, gone: 0, size: 0, moved: true, left: null });
    },
  });
  survey.toggle(kettle);
  await survey.startReview();
  await survey.clean();
  expect([survey.outcomes[0]!.state, survey.outcomes[0]!.moved]).toEqual(["stayed", true]);
  expect([survey.finds, survey.picks]).toEqual([[lantern, plotter], []]);
});

it("never hides that something else was cleaned, or that it broke", async () => {
  const survey = await scanned({
    clean: async (_token, _ids, _permanent, on) => {
      on({ type: "result", id: 3, done: true, text: "", gone: 1, size: 100, moved: false, left: null });
      on({ type: "working", id: 1 });
    },
  });
  survey.toggle(kettle);
  await survey.startReview();
  await survey.clean();
  expect(survey.error).toContain("not in this list");
  expect(survey.outcomes[0]!.text).toContain("in the middle");
});

it("goes straight down to where the drive gets interesting", async () => {
  const part = (name: string, path: string, size: number) => ({
    name,
    path,
    size,
    folder: true,
    find: null,
    veins: [],
    mostly: null,
  });
  const folders: Record<string, Folder> = {
    "C:\\": {
      ...folder("C:\\"),
      size: 100,
      parts: [part("Users", "C:\\Users", 80), part("Windows", "C:\\Windows", 20)],
    },
    "C:\\Users": { ...folder("C:\\Users"), size: 80, parts: [part("sam", "C:\\Users\\sam", 80)] },
    "C:\\Users\\sam": {
      ...folder("C:\\Users\\sam"),
      size: 80,
      parts: [part("a", "a", 40), part("b", "b", 40)],
    },
  };
  const survey = await scanned({
    explore: async () => folders["C:\\"]!,
    folder: async (path) => folders[path]!,
  });
  await survey.explore("C:\\");
  expect(survey.columns.map((c) => c.path)).toEqual(["C:\\", "C:\\Users", "C:\\Users\\sam"]);
  await survey.enter(0, "C:\\Users");
  expect(survey.columns).toHaveLength(2);
});

// Keeps the type in use, so that a change of the contract breaks here first.
export type { ScanEvent };
