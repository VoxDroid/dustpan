/** What a browser has and jsdom lacks: canvases, sizes, dialogs, scrolling. Only for tests. */
import { vi } from "vitest";

export interface Call {
  name: string;
  args: unknown[];
}

export function stubDom() {
  const room = { width: 1200, height: 700 };
  const calls: Call[] = [];
  const context = new Proxy({} as Record<string | symbol, unknown>, {
    get: (target, name) =>
      name in target ? target[name] : (...args: unknown[]) => calls.push({ name: String(name), args }),
  });
  HTMLCanvasElement.prototype.getContext = (() => context) as never;

  vi.stubGlobal(
    "Path2D",
    class {
      moveTo() {}
      lineTo() {}
      closePath() {}
      bezierCurveTo() {}
      ellipse() {}
      arc() {}
      rect() {}
      roundRect() {}
    },
  );
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );

  const media = {
    matches: false,
    listeners: new Set<() => void>(),
    addEventListener: (_: string, listener: () => void) => void media.listeners.add(listener),
    removeEventListener: (_: string, listener: () => void) => void media.listeners.delete(listener),
  };
  vi.stubGlobal("matchMedia", () => media);

  Object.defineProperty(HTMLElement.prototype, "clientWidth", { configurable: true, get: () => room.width });
  Object.defineProperty(HTMLElement.prototype, "clientHeight", { configurable: true, get: () => room.height });
  const scrolled: unknown[] = [];
  Element.prototype.scrollTo = ((to: unknown) => void scrolled.push(to)) as never;
  Element.prototype.scrollBy = ((by: unknown) => void scrolled.push(by)) as never;
  HTMLDialogElement.prototype.showModal = function () {
    this.open = true;
  };
  HTMLDialogElement.prototype.close = function () {
    this.open = false;
    this.dispatchEvent(new Event("close"));
  };
  Object.defineProperty(document, "fonts", { configurable: true, value: { ready: Promise.resolve() } });
  const clipboard = { writeText: vi.fn(async () => undefined) };
  Object.defineProperty(navigator, "clipboard", { configurable: true, value: clipboard });

  return { room, calls, media, scrolled, clipboard };
}

/** Lets timers, frames and promises run. Needs fake timers. */
export const pass = (ms = 100) => vi.advanceTimersByTimeAsync(ms);
