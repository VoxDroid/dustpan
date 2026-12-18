/** A stand-in for the engine, so that the window can be worked on in a browser. Never part of the app. */
import demo from "../../demo.json";
import type { Drive, Engine, Find, Folder, Ground, Left, Cache, Part, ScanEvent } from "../lib/contract";
import made from "./finds.json";

const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));
const slow = new URLSearchParams(location.search).has("slow");
const GB = 1024 ** 3;

interface Node {
  name: string;
  path: string;
  size: number;
  below: Map<string, Node> | null;
}

function grow(): Node {
  const root: Node = { name: "C:\\", path: "C:\\", size: 0, below: new Map() };
  for (const [path, size] of demo.files as unknown as [string, number][]) {
    let node = root;
    node.size += size;
    const names = path.slice(3).split("\\");
    names.forEach((name, i) => {
      const last = i === names.length - 1;
      let next = node.below!.get(name);
      if (!next) {
        next = {
          name,
          path: node.path + (node === root ? "" : "\\") + name,
          size: 0,
          below: last ? null : new Map(),
        };
        node.below!.set(name, next);
      }
      next.size += size;
      node = next;
    });
  }
  return root;
}

const SORTS: [Ground, RegExp][] = [
  ["video", /\.(mov|mp4|mkv)$/i],
  ["pictures", /\.(cr3|heic|tif|png|exr|jpg)$/i],
  ["sound", /\.(wav|flac|mp3)$/i],
  ["programs", /\.(dll|exe|msi|node|sys)$/i],
  ["archives", /\.(zip|cab|whl|crate)$/i],
  ["disks", /\.(vmdk|iso)$/i],
  ["documents", /\.(pdf|docx|mbox)$/i],
];

function mostly(node: Node): Ground | null {
  const sums = new Map<Ground, number>();
  const add = (n: Node) => {
    if (n.below) return n.below.forEach(add);
    const sort = SORTS.find(([, test]) => test.test(n.name))?.[0];
    if (sort) sums.set(sort, (sums.get(sort) ?? 0) + n.size);
  };
  add(node);
  const [best] = [...sums].sort((a, b) => b[1] - a[1]);
  return best && best[1] > node.size * 0.6 ? best[0] : null;
}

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
  const tree = grow();
  let stop = false;
  let chosen: number[] = [];

  const folder = (path: string): Folder => {
    let node = tree;
    if (path !== "C:\\") for (const name of path.slice(3).split("\\")) node = node.below!.get(name)!;
    const least = node.size / 400;
    const all = [...node.below!.values()].sort((a, b) => b.size - a.size);
    const parts = all
      .filter((n) => n.size >= least)
      .map((n): Part => {
        const veins = new Map<string, number>();
        for (const f of finds) {
          if (n.path === f.path || n.path.startsWith(`${f.path}\\`)) veins.set(f.rule, n.size);
          else if (f.path.startsWith(`${n.path}\\`)) veins.set(f.rule, (veins.get(f.rule) ?? 0) + f.size);
        }
        return {
          name: n.name,
          path: n.path,
          size: n.size,
          folder: !!n.below,
          find: finds.find((f) => f.path === n.path)?.id ?? null,
          veins: [...veins].map(([rule, size]) => ({ rule, size })).sort((a, b) => b.size - a.size),
          mostly: mostly(n),
        };
      });
    const small = all.filter((n) => n.size < least);
    return {
      path,
      size: node.size,
      parts,
      rest: { count: small.length, size: small.reduce((a, n) => a + n.size, 0) },
      locked: 0,
    };
  };

  return {
    async overview() {
      return { version: "3.0.0", demo: true, admin: false, home: demo.home, drives };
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
          bytes: ((i + 1) / order.length) * tree.size,
          where: find.path,
        });
        on({ type: "find", find });
      }
      on({
        type: "done",
        finds,
        left: made.left as Left[],
        caches: made.caches as Cache[],
        seconds: slow ? 3.1 : (performance.now() - started) / 1000,
        stopped: stop,
      });
    },
    async explore(_root, on) {
      for (let i = 1; i <= 12; i++) {
        await wait(slow ? 400 : 30);
        on({
          folders: i * 9100,
          files: i * 71234,
          bytes: (tree.size * i) / 12,
          where: "C:\\Users\\sam\\Videos",
        });
      }
      return folder("C:\\");
    },
    folder: async (path) => folder(path),
    async review(ids, permanent) {
      await wait(slow ? 1500 : 250);
      chosen = ids;
      return {
        token: "made-up",
        items: ids.map((id) => {
          const find = finds.find((f) => f.id === id)!;
          const why = find.name === "lantern" ? "it changed after you saw it" : "";
          const goes = permanent && find.level === "safe" ? "delete" : "recycle";
          return { id, why, goes, count: why ? 0 : find.parts, size: why ? 0 : find.size };
        }),
      };
    },
    onClosing() {},
    async names(id) {
      return finds.find((f) => f.id === id)!.biggest;
    },
    async clean(_token, _ids, _permanent, on) {
      stop = false;
      for (const id of chosen) {
        const find = finds.find((f) => f.id === id)!;
        if (find.name === "lantern" || stop) continue;
        on({ type: "working", id });
        await wait(slow ? 1400 : 500);
        const refused = find.name === "plotter";
        on({
          type: "result",
          id,
          done: !refused,
          text: refused ? "in use: python.exe is running in it" : "recycled",
          gone: refused ? 0 : find.parts,
          size: refused ? 0 : find.size,
          moved: false,
          left: refused ? find : null,
        });
        if (!refused) finds = finds.filter((f) => f.id !== id);
      }
      on({ type: "done", stopped: stop, drives });
    },
    async stop() {
      stop = true;
    },
    async reveal() {},
    async openBin() {},
    async openSource(url) {
      window.open(url);
    },
    async chooseFolder() {
      return `${demo.home}\\code`;
    },
  };
}
