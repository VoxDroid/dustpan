/** A stand-in for the engine, so that the window can be worked on in a browser. Never part of the app. */
import demo from "../../demo.json";
import type { Engine, Find, ScanEvent } from "../lib/contract";
import made from "./finds.json";

const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));
const slow = new URLSearchParams(location.search).has("slow");

export function mockEngine(): Engine {
  let finds = made.finds as unknown as Find[];
  return {
    async overview() {
      return { version: "3.0.0", demo: true, home: demo.home };
    },
    async scan(on: (event: ScanEvent) => void) {
      await wait(slow ? 8000 : 600);
      on({
        type: "done",
        finds,
      });
    },
  };
}
