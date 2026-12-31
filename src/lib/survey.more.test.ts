import { describe, expect, it, vi } from "vitest";
import { engine, find, folder } from "../test/fixtures";
import type { CleanEvent } from "./contract";
import { Survey } from "./survey.svelte";

const one = find(1, "kettle", 100);

async function reviewed(over: Parameters<typeof engine>[0]) {
  const survey = new Survey(engine(over));
  await survey.open();
  survey.finds = [one];
  survey.toggle(one);
  await survey.startReview();
  return survey;
}

describe("what goes wrong", () => {
  it("is said when the computer cannot be asked about", async () => {
    const survey = new Survey(engine({ overview: () => Promise.reject("no drives") }));
    await survey.open();
    expect(survey.error).toBe("no drives");
  });

  it("is said when something was cleaned that was not in the list", async () => {
    const survey = await reviewed({
      clean: async (_t, _i, _p, on) => on({ type: "working", id: 999 } as CleanEvent),
    });
    await survey.clean();
    expect(survey.error).toContain("not in this list");
  });

  it("is said when cleaning ends in the middle of a thing", async () => {
    const survey = await reviewed({
      clean: async (_t, _i, _p, on) => {
        on({ type: "working", id: 1 });
        on({ type: "done", stopped: false, drives: [] });
        throw new Error("lost");
      },
    });
    await survey.clean();
    expect(survey.error).toBe("lost");
    expect(survey.outcomes[0]!.text).toContain("ended in the middle");
    expect(survey.step).toBe("result");
  });

  it("is said when the Recycle Bin does not open", async () => {
    const survey = new Survey(engine({ openBin: () => Promise.reject(new Error("no bin")) }));
    await survey.openBin();
    expect(survey.error).toBe("no bin");
  });

  it("shows no columns when the folders cannot be drawn again", async () => {
    const survey = new Survey(engine({ folder: () => Promise.reject("gone") }));
    survey.columns = [folder("C:\\")];
    await survey.scan([]);
    expect(survey.columns).toEqual([]);
  });
});

describe("small things", () => {
  it("does nothing to move through, review or choose when there is nothing", async () => {
    const scan = vi.fn(async () => undefined);
    const survey = new Survey(engine({ scan }));
    survey.move(1);
    expect(survey.cursor).toBeNull();
    await survey.startReview();
    expect(survey.step).toBe("start");
    await survey.setPermanent(true);
    expect(survey.permanent).toBe(false);
    await survey.chooseFolder();
    expect(scan).not.toHaveBeenCalled();
    survey.back();
    await survey.clean();
    expect(survey.step).toBe("start");
  });

  it("starts at the end when moving up into the list, and names what a line stands for", async () => {
    const survey = new Survey(engine({ names: async () => [{ name: "a", size: 1 }] }));
    survey.finds = [one, find(2, "lantern", 50)];
    survey.move(-1);
    expect(survey.cursor).toContain("lantern");
    expect(await survey.names(one)).toEqual([{ name: "a", size: 1 }]);
    expect(survey.driveOf("C:\\x")).toBeUndefined();
  });

  it("leaves the picks alone while busy", async () => {
    const survey = new Survey(engine());
    survey.busy = true;
    survey.toggle(one);
    survey.toggleAll("safe");
    survey.letGo();
    expect(survey.picked.size).toBe(0);
    await survey.scan([]);
    await survey.explore("C:\\");
    expect(survey.view).toBe("log");
  });

  it("goes from a review straight to the drive", async () => {
    const survey = await reviewed({});
    await survey.explore("C:\\");
    expect(survey.step).toBe("log");
    expect(survey.view).toBe("drive");
  });
});
