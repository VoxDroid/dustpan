/** A stand-in for the engine, so that the window can be worked on in a browser. Never part of the app. */
import demo from "../../demo.json";
import type { Drive, Engine, Find, ScanEvent } from "../lib/contract";
import made from "./finds.json";

const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));
const slow = new URLSearchParams(location.search).has("slow");
const GB = 1024 ** 3;

export function mockEngine(): Engine {
  const now = Date.now();
  let finds = (made.finds as unknown as (Omit<Find, "changed"> & { ago: number })[]).map(
    ({ ago, ...find }) => ({ ...find, changed: now - ago * 1000 }) as Find,
  );
  const drives: Drive[] = [
    { root: "C:\\", label: "System", ...{ total: demo.drive.total, free: demo.drive.free } },
    { root: "D:\\", label: "Archive", total: 1863 * GB, free: 412 * GB },
    { root: "E:\\", label: "Scratch", total: 465 * GB, free: 391 * GB },
  ];
  let stop = false;
  let chosen: number[] = [];

  return {
    async overview() {
      return { version: "3.0.0", demo: true, home: demo.home, drives };
    },
    async scan(roots, on: (event: ScanEvent) => void) {
      stop = false;
      if (roots[0]?.startsWith("C:\\Windows"))
        throw "Dustpan does not look in C:\\Windows: it belongs to Windows.";
      const started = performance.now();
      const order = [...finds].sort((a, b) => a.path.localeCompare(b.path));
      let seen = 0;
      for (const [i, find] of order.entries()) {
        if (stop) break;
        await wait(slow ? 700 : 40);
        seen += find.files;
        on({
          type: "progress",
          folders: seen >> 3,
          files: seen * 31,
          bytes: ((i + 1) / order.length) * demo.drive.total * 0.6,
          where: find.path,
        });
        on({ type: "find", find });
      }
      on({
        type: "done",
        finds,
        seconds: slow ? 3.1 : (performance.now() - started) / 1000,
        stopped: stop,
      });
    },
    async review(ids) {
      await wait(slow ? 1500 : 250);
      chosen = ids;
      return {
        token: "made-up",
        items: ids.map((id) => {
          const find = finds.find((f) => f.id === id)!;
          const why = find.name === "lantern" ? "it changed after you saw it" : "";
          return { id, why };
        }),
      };
    },
    async clean(_token, on) {
      for (const id of chosen) {
        const find = finds.find((f) => f.id === id)!;
        if (find.name === "lantern") continue;
        await wait(slow ? 1400 : 500);
        const refused = find.name === "plotter";
        on({
          type: "result",
          id,
          done: !refused,
          text: refused ? "in use: python.exe is running in it" : "recycled",
          gone: refused ? 0 : find.parts,
          size: refused ? 0 : find.size,
        });
        if (!refused) finds = finds.filter((f) => f.id !== id);
      }
      on({ type: "done" });
    },
    async stop() {
      stop = true;
    },
    async chooseFolder() {
      return `${demo.home}\\code`;
    },
  };
}
