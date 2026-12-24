import { SvelteSet } from "svelte/reactivity";
import type { Cache, Checked, CleanEvent, Drive, Engine, Find, Folder, Left, Overview } from "./contract";
import { rockOf } from "./kinds";
import type { SectionRow } from "./strata/Section.svelte";

export type Order = "size" | "age" | "kind";
export type Step = "start" | "log" | "review" | "cleaning" | "result";
export type View = "log" | "drive";

export type LogRow = SectionRow &
  (
    | { type: "head"; band: "safe" | "check" | "left" | "caches"; size: number; count: number }
    | { type: "find"; find: Find }
    | { type: "left"; left: Left }
    | { type: "cache"; cache: Cache }
  );

export interface Outcome {
  find: Find;
  state: "waiting" | "working" | "gone" | "part" | "stayed";
  text: string;
  gone: number;
  size: number;
  /** Something of it is neither gone nor where it was. */
  moved: boolean;
}

export const keyOf = (find: Find) => `${find.rule}|${find.path}`;

const byOrder: Record<Order, (a: Find, b: Find) => number> = {
  size: (a, b) => b.size - a.size,
  // The longer nobody touched it, the deeper it lies.
  age: (a, b) => b.changed - a.changed,
  kind: (a, b) => a.title.localeCompare(b.title) || b.size - a.size,
};

/** Everything the window knows and can do. The components only show it and call it. */
export class Survey {
  overview = $state<Overview | null>(null);
  view = $state<View>("log");
  step = $state<Step>("start");
  error = $state("");

  roots = $state<string[]>([]);
  busy = $state(false);
  progress = $state({ folders: 0, files: 0, bytes: 0, where: "" });
  seconds = $state(0);
  stopped = $state(false);
  scannedAt = $state(0);

  finds = $state.raw<Find[]>([]);
  left = $state.raw<Left[]>([]);
  caches = $state.raw<Cache[]>([]);

  order = $state<Order>("size");
  filter = $state("");
  kinds = new SvelteSet<string>();
  picked = new SvelteSet<string>();
  cursor = $state<string | null>(null);

  permanent = $state(false);
  /** The list that is under review. It never changes; another pick ends the review instead. */
  reviewed = $state.raw<Find[]>([]);
  checked = $state.raw<Checked[] | null>(null);
  outcomes = $state<Outcome[]>([]);
  closing = $state(false);
  private token = "";
  /** Counts the reviews: only the newest one may answer. */
  private turn = 0;
  /** Settles when the engine has let go of the last review. */
  private looking: Promise<unknown> | null = null;

  constructor(private engine: Engine) {
    engine.onClosing((closing) => (this.closing = closing));
  }

  readonly shown = $derived.by(() => {
    const words = this.filter.toLowerCase().split(/\s+/).filter(Boolean);
    return this.finds
      .filter((f) => !this.kinds.size || this.kinds.has(f.title))
      .filter((f) => words.every((w) => `${f.name} ${f.place} ${f.title}`.toLowerCase().includes(w)))
      .sort(byOrder[this.order]);
  });
  readonly filtered = $derived(this.filter.trim() !== "" || this.kinds.size > 0);
  readonly picks = $derived(this.finds.filter((f) => this.picked.has(keyOf(f))).sort(byOrder.size));
  readonly pickedSize = $derived(this.picks.reduce((sum, f) => sum + f.size, 0));
  readonly total = $derived(this.finds.reduce((sum, f) => sum + f.size, 0));
  readonly current = $derived(this.finds.find((f) => keyOf(f) === this.cursor) ?? null);

  readonly rows = $derived.by((): LogRow[] => {
    const out: LogRow[] = [];
    (["safe", "check"] as const).forEach((level, band) => {
      const finds = this.shown.filter((f) => f.level === level);
      if (!finds.length) return;
      const size = finds.reduce((sum, f) => sum + f.size, 0);
      out.push({ type: "head", key: `head-${level}`, height: 74, band: level, size, count: finds.length });
      for (const find of finds) {
        const layer = { size: find.size, rock: rockOf(find.rule), band };
        out.push({ type: "find", key: keyOf(find), height: 54, layer, find });
      }
    });
    if (this.filtered || this.busy) return out;
    if (this.left.length) {
      out.push({
        type: "head",
        key: "head-left",
        height: 74,
        band: "left",
        size: 0,
        count: this.left.length,
      });
      for (const left of this.left) out.push({ type: "left", key: `left|${left.path}`, height: 48, left });
    }
    if (this.caches.length) {
      const size = this.caches.reduce((sum, c) => sum + c.size, 0);
      out.push({
        type: "head",
        key: "head-caches",
        height: 74,
        band: "caches",
        size,
        count: this.caches.length,
      });
      for (const cache of this.caches)
        out.push({ type: "cache", key: `cache|${cache.path}`, height: 48, cache });
    }
    return out;
  });

  readonly legend = $derived.by(() => {
    const kinds = new Map<string, { title: string; rule: string; size: number; count: number }>();
    for (const f of this.finds) {
      const kind = kinds.get(f.title) ?? { title: f.title, rule: f.rule, size: 0, count: 0 };
      kind.size += f.size;
      kind.count += f.parts;
      kinds.set(f.title, kind);
    }
    return [...kinds.values()].sort((a, b) => b.size - a.size);
  });

  async open() {
    try {
      this.overview = await this.engine.overview();
    } catch (error) {
      this.error = say(error);
    }
  }

  async scan(roots: string[] = this.roots) {
    if (this.busy) return;
    this.busy = true;
    await this.dropReview();
    const drawn = this.columns.map((folder) => folder.path);
    this.columns = [];
    this.drawing++;
    this.roots = roots;
    this.error = "";
    this.view = "log";
    this.step = "log";
    this.finds = [];
    this.left = [];
    this.caches = [];
    this.picked.clear();
    this.kinds.clear();
    this.filter = "";
    this.cursor = null;
    this.stopped = false;
    this.progress = { folders: 0, files: 0, bytes: 0, where: "" };
    // Finds can come by the hundred; the window takes them in once a frame.
    let waiting: Find[] = [];
    let frame = 0;
    const take = () => {
      frame = 0;
      this.finds = [...this.finds, ...waiting];
      waiting = [];
    };
    try {
      await this.engine.scan(roots, (event) => {
        if (event.type === "progress") this.progress = event;
        else if (event.type === "find") {
          waiting.push(event.find);
          frame ||= requestAnimationFrame(take);
        } else {
          cancelAnimationFrame(frame);
          waiting = [];
          this.finds = event.finds;
          this.left = event.left;
          this.caches = event.caches;
          this.seconds = event.seconds;
          this.stopped = event.stopped;
          this.scannedAt = Date.now();
        }
      });
    } catch (error) {
      this.error = say(error);
      this.step = this.finds.length ? "log" : "start";
    } finally {
      cancelAnimationFrame(frame);
      this.busy = false;
    }
    await this.redraw(drawn);
  }

  stop() {
    void this.engine.stop();
  }

  async chooseFolder() {
    const folder = await this.engine.chooseFolder();
    if (folder) await this.scan([folder]);
  }

  /** The picks are about to change, so what was reviewed is no longer what is picked. */
  private changing(): boolean {
    if (this.busy) return false;
    if (this.step === "review") this.back();
    return true;
  }

  toggle(find: Find) {
    if (!this.changing()) return;
    const key = keyOf(find);
    if (!this.picked.delete(key)) this.picked.add(key);
  }

  /** Picks all of a level that are shown, or lets go of them when all are picked. */
  toggleAll(level: "safe" | "check") {
    if (!this.changing()) return;
    const keys = this.shown.filter((f) => f.level === level).map(keyOf);
    const all = keys.every((key) => this.picked.has(key));
    for (const key of keys) {
      if (all) this.picked.delete(key);
      else this.picked.add(key);
    }
  }

  letGo() {
    if (this.changing()) this.picked.clear();
  }

  move(by: number) {
    const rows = this.rows.filter((r) => r.type === "find");
    if (!rows.length) return;
    const now = rows.findIndex((r) => r.key === this.cursor);
    const next = now < 0 ? (by > 0 ? 0 : rows.length - 1) : Math.min(rows.length - 1, Math.max(0, now + by));
    this.cursor = rows[next]!.key;
  }

  async startReview() {
    if (!this.picks.length || this.busy) return;
    this.view = "log";
    this.step = "review";
    this.permanent = false;
    this.reviewed = this.picks;
    await this.check();
  }

  /** Forgets the last review and waits until the engine has let go of it. */
  private async dropReview() {
    this.turn++;
    this.token = "";
    this.checked = null;
    if (!this.looking) return;
    await this.engine.stop();
    await this.looking;
  }

  /** Looks at every picked thing again. Only what this round allows can be cleaned. */
  private async check() {
    this.error = "";
    const dropped = this.dropReview();
    const turn = this.turn;
    await dropped;
    if (turn !== this.turn) return;
    const review = this.engine.review(
      this.reviewed.map((f) => f.id),
      this.permanent,
    );
    const looking = review.then(
      () => undefined,
      () => undefined,
    );
    this.looking = looking;
    try {
      const { token, items } = await review;
      if (turn !== this.turn) return;
      this.token = token;
      this.checked = items;
    } catch (error) {
      if (turn === this.turn) this.error = say(error);
    } finally {
      if (this.looking === looking) this.looking = null;
    }
  }

  async setPermanent(permanent: boolean) {
    if (this.step !== "review") return;
    this.permanent = permanent;
    await this.check();
  }

  /** What the review allows, line by line; of some lines only a part. */
  readonly goes = $derived.by(() => {
    const allowed = new Map(this.checked?.filter((c) => c.count > 0).map((c) => [c.id, c]));
    return this.reviewed.flatMap((find) => {
      const checked = allowed.get(find.id);
      return checked ? [{ find, count: checked.count, size: checked.size, goes: checked.goes }] : [];
    });
  });
  readonly goesSize = $derived(this.goes.reduce((sum, g) => sum + g.size, 0));

  back() {
    if (this.step !== "review") return;
    this.step = "log";
    this.error = "";
    void this.dropReview();
  }

  async clean() {
    if (this.step !== "review" || !this.goes.length || this.busy || !this.token) return;
    const outcomes = this.goes.map(({ find }) => ({
      find,
      state: "waiting" as const,
      text: "",
      gone: 0,
      size: 0,
      moved: false,
    }));
    this.outcomes = outcomes;
    const byId = new Map(this.outcomes.map((o) => [o.find.id, o]));
    this.step = "cleaning";
    this.busy = true;
    this.stopped = false;
    this.error = "";
    const token = this.token;
    this.token = "";
    const now = new Map(this.finds.map((f) => [f.id, f]));
    try {
      await this.engine.clean(token, [...byId.keys()], this.permanent, (event) =>
        this.onClean(event, byId, now),
      );
    } catch (error) {
      this.error = say(error);
    } finally {
      for (const o of this.outcomes) {
        if (o.state === "working") {
          o.state = "stayed";
          o.text = "It ended in the middle of this one. Look again to see what is there.";
        } else if (o.state === "waiting") {
          o.state = "stayed";
          o.text ||= "It was not its turn yet.";
        }
      }
      this.finds = [...now.values()];
      const there = new Set(this.finds.map(keyOf));
      for (const key of [...this.picked]) if (!there.has(key)) this.picked.delete(key);
      this.busy = false;
      this.step = "result";
    }
    await this.redraw(this.columns.map((folder) => folder.path));
  }

  private onClean(event: CleanEvent, byId: Map<number, Outcome>, now: Map<number, Find>) {
    if (event.type === "done") {
      this.stopped = event.stopped;
      if (this.overview) this.overview.drives = event.drives;
      return;
    }
    const outcome = byId.get(event.id);
    if (!outcome) {
      // Cannot happen; if it ever does, nobody may miss it.
      this.error =
        "Something was cleaned that was not in this list. Look again, and look in the Recycle Bin.";
      return;
    }
    if (event.type === "working") outcome.state = "working";
    else {
      outcome.state = event.done ? "gone" : event.gone ? "part" : "stayed";
      outcome.text = event.text;
      outcome.gone = event.gone;
      outcome.size = event.size;
      outcome.moved = event.moved;
      if (event.left) now.set(event.id, event.left);
      else now.delete(event.id);
    }
  }

  // ---- what fills the drive

  columns = $state.raw<Folder[]>([]);
  exploring = $state(false);
  exploringRoot = $state("");
  /** Only the newest answer about folders may be shown; an older one has the ids of before. */
  private drawing = 0;

  async explore(root: string) {
    if (this.busy) return;
    this.busy = true;
    if (this.step === "review") this.step = "log";
    await this.dropReview();
    this.view = "drive";
    this.error = "";
    this.columns = [];
    this.drawing++;
    this.exploringRoot = root;
    this.exploring = true;
    this.progress = { folders: 0, files: 0, bytes: 0, where: "" };
    try {
      const columns = [await this.engine.explore(root, (p) => (this.progress = p))];
      // Go straight down while one folder is nearly everything: nobody wants to click through C:\\Users.
      for (;;) {
        const { parts, size } = columns.at(-1)!;
        if (!parts[0]?.folder || parts[0].size < size * 0.72 || columns.length > 4) break;
        columns.push(await this.engine.folder(parts[0].path));
      }
      this.columns = columns;
    } catch (error) {
      this.error = say(error);
    } finally {
      this.exploring = this.busy = false;
    }
  }

  /** Shows the same folders with the finds of now. The sizes are still those that were measured. */
  private async redraw(paths: string[]) {
    if (!paths.length) return;
    const drawing = ++this.drawing;
    const columns = await Promise.all(paths.map((path) => this.engine.folder(path))).catch(() => []);
    if (drawing === this.drawing) this.columns = columns;
  }

  /** Opens a folder next to the one it is in. */
  async enter(level: number, path: string) {
    const drawing = ++this.drawing;
    const folder = await this.engine.folder(path);
    if (drawing === this.drawing) this.columns = [...this.columns.slice(0, level + 1), folder];
  }

  // ---- small things

  reveal = (find: Find) => void this.engine.reveal(find.id);
  openBin = async () => {
    try {
      await this.engine.openBin();
    } catch (error) {
      this.error = say(error);
    }
  };
  names = (find: Find) => this.engine.names(find.id);
  openSource = (url: string) => void this.engine.openSource(url);

  driveOf(path: string): Drive | undefined {
    return this.overview?.drives.find((d) => path.toUpperCase().startsWith(d.root.toUpperCase()));
  }
}

const say = (error: unknown) => (error instanceof Error ? error.message : String(error));
