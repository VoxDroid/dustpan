import { SvelteSet } from "svelte/reactivity";
import type { Checked, Engine, Find, Overview } from "./contract";

export type Step = "start" | "log" | "review";

export const keyOf = (find: Find) => `${find.rule}|${find.path}`;

const bigger = (a: Find, b: Find) => b.size - a.size;

/** Everything the window knows and can do. The components only show it and call it. */
export class Survey {
  overview = $state<Overview | null>(null);
  step = $state<Step>("start");
  error = $state("");

  roots = $state<string[]>([]);
  busy = $state(false);

  finds = $state.raw<Find[]>([]);

  picked = new SvelteSet<string>();

  checked = $state.raw<Checked[] | null>(null);
  private token = "";

  constructor(private engine: Engine) {}

  readonly shown = $derived.by(() => {
    return [...this.finds].sort(bigger);
  });
  readonly picks = $derived(this.finds.filter((f) => this.picked.has(keyOf(f))).sort(bigger));
  readonly pickedSize = $derived(this.picks.reduce((sum, f) => sum + f.size, 0));
  readonly total = $derived(this.finds.reduce((sum, f) => sum + f.size, 0));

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
    this.roots = roots;
    this.error = "";
    this.step = "log";
    this.finds = [];
    this.picked.clear();
    try {
      await this.engine.scan(roots, (event) => {
        this.finds = event.finds;
      });
    } catch (error) {
      this.error = say(error);
      this.step = "start";
    } finally {
      this.busy = false;
    }
  }

  async chooseFolder() {
    const folder = await this.engine.chooseFolder();
    if (folder) await this.scan([folder]);
  }

  toggle(find: Find) {
    const key = keyOf(find);
    if (!this.picked.delete(key)) this.picked.add(key);
  }

  async startReview() {
    this.step = "review";
    await this.check();
  }

  /** Looks at every picked thing again. Only what this round allows can be cleaned. */
  private async check() {
    this.error = "";
    this.checked = null;
    const ids = this.picks.map((f) => f.id);
    try {
      const { token, items } = await this.engine.review(ids);
      if (this.step !== "review") return;
      this.token = token;
      this.checked = items;
    } catch (error) {
      this.error = say(error);
    }
  }

  readonly goes = $derived.by(() => {
    const fine = new Set(this.checked?.filter((c) => !c.why).map((c) => c.id));
    return this.picks.filter((f) => fine.has(f.id));
  });
  readonly goesSize = $derived(this.goes.reduce((sum, f) => sum + f.size, 0));

  back() {
    if (this.step === "review") this.step = "log";
    this.error = "";
  }

  async clean() {
    if (!this.goes.length || this.busy || !this.token) return;
    this.busy = true;
    this.error = "";
    const token = this.token;
    this.token = "";
    const gone = new Set<number>();
    try {
      await this.engine.clean(token, (event) => {
        if (event.type === "result" && event.done) gone.add(event.id);
      });
      this.finds = this.finds.filter((f) => !gone.has(f.id));
      this.step = "log";
    } catch (error) {
      this.error = say(error);
    } finally {
      this.busy = false;
    }
  }
}

const say = (error: unknown) => String(error);
