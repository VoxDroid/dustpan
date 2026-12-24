/** What the Rust side sends. Kept in one place so both sides can be read next to each other. */

export type Level = "safe" | "check";

/** One reason to believe that a folder is what it looks like. */
export interface Evidence {
  text: string;
  file: string | null;
}

/** One line of the log: a find, or many small ones of one kind. */
export interface Find {
  id: number;
  rule: string;
  title: string;
  /** The project, or whatever names it best. */
  name: string;
  path: string;
  /** The path without the folder that was looked in. */
  place: string;
  size: number;
  files: number;
  /** When something in it last changed, in milliseconds since 1970. */
  changed: number;
  level: Level;
  evidence: Evidence[];
  rebuild: string;
  source: string;
  /** How many things this line stands for, with the biggest of them. */
  parts: number;
  biggest: { name: string; size: number }[];
}

/** Something that looked like a find, and why it stays. */
export interface Left {
  name: string;
  path: string;
  place: string;
  title: string;
  why: string;
}

/** A cache that its own tool should empty. */
export interface Cache {
  title: string;
  path: string;
  size: number;
  command: string;
  source: string;
}

export interface Drive {
  root: string;
  label: string;
  total: number;
  free: number;
}

export interface Overview {
  version: string;
  demo: boolean;
  /** Cleaning is refused with administrator rights. */
  admin: boolean;
  home: string;
  drives: Drive[];
}

export type ScanEvent =
  | { type: "progress"; folders: number; files: number; bytes: number; where: string }
  | { type: "find"; find: Find }
  | { type: "done"; finds: Find[]; left: Left[]; caches: Cache[]; seconds: number; stopped: boolean };

export interface Checked {
  id: number;
  /** Why it stays, or a part of it. Empty when it may go exactly as it was shown. */
  why: string;
  goes: "recycle" | "delete";
  /** How many things of this line may go, and their size. */
  count: number;
  size: number;
}

export interface Review {
  /** Cleaning needs this, and it works once. */
  token: string;
  items: Checked[];
}

export type CleanEvent =
  | { type: "working"; id: number }
  | {
      type: "result";
      id: number;
      done: boolean;
      text: string;
      gone: number;
      size: number;
      /** Something of it did not go, and is not where it was either. The text says more. */
      moved: boolean;
      /** The line as it is now, unless nothing of it is left. */
      left: Find | null;
    }
  | { type: "done"; stopped: boolean; drives: Drive[] };

/** One folder or file in the picture of a drive. */
export interface Part {
  name: string;
  path: string;
  size: number;
  folder: boolean;
  /** The id of the find that this is, if it is one. */
  find: number | null;
  /** How much of it can go, by rule, biggest first. */
  veins: { rule: string; size: number }[];
  /** What most of it is, when one sort of file makes up most of it. */
  mostly: Ground | null;
}

export type Ground =
  "video" | "pictures" | "sound" | "programs" | "archives" | "disks" | "documents" | "code";

export interface Folder {
  path: string;
  size: number;
  parts: Part[];
  /** What is too small to be listed. */
  rest: { count: number; size: number };
  locked: number;
}

export interface Engine {
  overview(): Promise<Overview>;
  scan(roots: string[], on: (event: ScanEvent) => void): Promise<void>;
  explore(
    root: string,
    on: (event: { folders: number; files: number; bytes: number; where: string }) => void,
  ): Promise<Folder>;
  folder(path: string): Promise<Folder>;
  review(ids: number[], permanent: boolean): Promise<Review>;
  /** `ids` and `permanent` are what is on the screen; the engine refuses when it reviewed something else. */
  clean(token: string, ids: number[], permanent: boolean, on: (event: CleanEvent) => void): Promise<void>;
  /** Stops whatever is running. A cleaning finishes the line it is at. */
  stop(): Promise<void>;
  /** Everything that one line stands for, biggest first. */
  names(id: number): Promise<{ name: string; size: number }[]>;
  /**
   * Tells when somebody closes the window during a cleaning, which has to end first; and
   * when the window stays after all, because of something that has to be read.
   */
  onClosing(tell: (closing: boolean) => void): void;
  /** Shows a find in Explorer. */
  reveal(id: number): Promise<void>;
  openBin(): Promise<void>;
  /** Opens the page a rule or a cache rests on. */
  openSource(url: string): Promise<void>;
  chooseFolder(): Promise<string | null>;
}
