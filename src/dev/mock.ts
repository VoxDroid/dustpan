/** A stand-in for the engine, so that the window can be worked on in a browser. Never part of the app. */
import demo from "../../demo.json";
import type { Drive, Engine, Find, ScanEvent } from "../lib/contract";
import made from "./finds.json";

const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));
const slow = new URLSearchParams(location.search).has("slow");
const GB = 1024 ** 3;

export function mockEngine(): Engine {
  let finds = made.finds as unknown as Find[];
  const drives: Drive[] = [
    { root: "C:\\", label: "System", ...{ total: demo.drive.total, free: demo.drive.free } },
    { root: "D:\\", label: "Archive", total: 1863 * GB, free: 412 * GB },
    { root: "E:\\", label: "Scratch", total: 465 * GB, free: 391 * GB },
  ];

  return {
    async overview() {
      return { version: "3.0.0", demo: true, home: demo.home, drives };
    },
    async scan(roots, on: (event: ScanEvent) => void) {
      if (roots[0]?.startsWith("C:\\Windows"))
        throw "Dustpan does not look in C:\\Windows: it belongs to Windows.";
      await wait(slow ? 8000 : 600);
      on({
        type: "done",
        finds,
      });
    },
    async chooseFolder() {
      return `${demo.home}\\code`;
    },
  };
}
