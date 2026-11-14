/** Lets numbers glide to where they should be, all in one animation frame. */

const still = () =>
  typeof matchMedia !== "undefined" && matchMedia("(prefers-reduced-motion: reduce)").matches;

export class Glide {
  private now = new Map<string, number>();
  private aim = new Map<string, number>();
  private frame = 0;
  private last = 0;

  /** `draw` is called whenever something moved. `speed` is how much of the way is left after a second. */
  constructor(
    private draw: () => void,
    private speed = 1e-5,
    /** True while something else on the canvas still moves. */
    private busy: () => boolean = () => false,
  ) {}

  /** Moves a value to `to`; a value that is new starts at `from`. */
  to(key: string, to: number, from = to) {
    if (!this.now.has(key)) this.now.set(key, from);
    if (this.aim.get(key) === to) return;
    this.aim.set(key, to);
    if (still()) this.now.set(key, to);
    this.wake();
  }

  has(key: string): boolean {
    return this.now.has(key);
  }

  get(key: string, otherwise = 0): number {
    return this.now.get(key) ?? otherwise;
  }

  /** Drops what is not in `keep`, so that the maps do not grow for ever. */
  keep(keys: Set<string>) {
    for (const key of this.now.keys()) {
      if (keys.has(key)) continue;
      this.now.delete(key);
      this.aim.delete(key);
    }
  }

  wake() {
    if (this.frame) return;
    this.last = performance.now();
    this.frame = requestAnimationFrame(this.step);
  }

  stop() {
    cancelAnimationFrame(this.frame);
    this.frame = 0;
  }

  private step = (time: number) => {
    const rest = this.speed ** (Math.min(64, Math.max(1, time - this.last)) / 1000);
    this.last = time;
    let moving = false;
    for (const [key, aim] of this.aim) {
      const now = this.now.get(key)!;
      if (now === aim) continue;
      const next = aim + (now - aim) * rest;
      if (Math.abs(next - aim) < 0.002 * Math.max(1, Math.abs(aim) * 0.02)) this.now.set(key, aim);
      else {
        this.now.set(key, next);
        moving = true;
      }
    }
    this.draw();
    this.frame = moving || this.busy() ? requestAnimationFrame(this.step) : 0;
  };
}
