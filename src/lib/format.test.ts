import { describe, expect, it } from "vitest";
import { age, ago, shorten, size, things, took } from "./format";

const KB = 1024;
const GB = KB ** 3;
const HOUR = 3_600_000;

describe("sizes", () => {
  it.each([
    [0, "0 B"],
    [1023, "1023 B"],
    [KB, "1.0 KB"],
    [1536, "1.5 KB"],
    [100 * KB, "100 KB"],
    [1048575, "1.0 MB"],
    [61.4 * GB, "61.4 GB"],
    [1023.5 * GB, "1.0 TB"],
  ])("writes %d bytes as %s, like the engine", (bytes, text) => expect(size(bytes)).toBe(text));
});

describe("ages", () => {
  it.each([
    [0, "just now"],
    [HOUR, "1 hour"],
    [47 * HOUR, "1 day"],
    [15 * 24 * HOUR, "2 weeks"],
    [61 * 24 * HOUR, "2 months"],
    [800 * 24 * HOUR, "2 years"],
  ])("rounds down", (ms, text) => expect(age(ms)).toBe(text));

  it("does not say 'just now ago'", () => {
    expect(ago(5)).toBe("just now");
    expect(ago(HOUR)).toBe("1 hour ago");
  });
});

it("counts one thing and many things", () => {
  expect(things(1)).toBe("1 thing");
  expect(things(1204)).toBe("1,204 things");
});

it("keeps the end of a long path", () => {
  const short = shorten("C:\\Users\\sam\\code\\kettle\\target\\debug", 24);
  expect(short).toHaveLength(24);
  expect(short.endsWith("target\\debug")).toBe(true);
  expect(shorten("C:\\a", 24)).toBe("C:\\a");
});

it("says how long it took", () => {
  expect([0.04, 4.23, 59.97, 61, 125].map(took)).toEqual([
    "less than a second", "4.2 seconds", "1 minute", "1 minute 1", "2 minutes 5",
  ]); // prettier-ignore
});
