import { describe, expect, it } from "vitest";
import { shorten, size } from "./format";

const KB = 1024;
const GB = KB ** 3;

describe("sizes", () => {
  it.each([
    [0, "0 B"],
    [1023, "1023 B"],
    [KB, "1.0 KB"],
    [1536, "1.5 KB"],
    [100 * KB, "100 KB"],
    [61.4 * GB, "61.4 GB"],
  ])("writes %d bytes as %s, like the engine", (bytes, text) => expect(size(bytes)).toBe(text));
});

it("cuts a long path to size", () => {
  const short = shorten("C:\\Users\\sam\\code\\kettle\\target\\debug", 24);
  expect(short).toHaveLength(24);
  expect(shorten("C:\\a", 24)).toBe("C:\\a");
});
