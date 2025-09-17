/** What the Rust side sends. Kept in one place so both sides can be read next to each other. */

/** One line of the log: a find, or many small ones of one kind. */
export interface Find {
  id: number;
  rule: string;
  title: string;
  /** The project, or whatever names it best. */
  name: string;
  path: string;
  size: number;
  files: number;
}

export interface Overview {
  version: string;
  demo: boolean;
  home: string;
}

export type ScanEvent = { type: "done"; finds: Find[] };

export interface Engine {
  overview(): Promise<Overview>;
  scan(on: (event: ScanEvent) => void): Promise<void>;
}
