import { describe, expect, it } from "vitest";

import { formatDuration } from "../format-duration";

const HOUR = 3600;
const DAY = 24 * HOUR;
const YEAR = 365.25 * DAY;

describe("formatDuration", () => {
  // Mutation: a bound moved, or `<` turned into `<=` — a duration on a bound in the unit below it.
  it("changes unit on each bound, rounded in the unit", () => {
    expect(formatDuration(String(48 * HOUR - 60), "fr")).toBe("48 h");
    expect(formatDuration(String(48 * HOUR), "fr")).toBe("2 j");
    expect(formatDuration(String(60 * DAY - 60), "fr")).toBe("60 j");
    expect(formatDuration(String(60 * DAY), "fr")).toBe("2 mois");
    expect(formatDuration(String(2 * YEAR - 60), "fr")).toBe("24 mois");
    expect(formatDuration(String(2 * YEAR), "fr")).toBe("2 ans");
  });

  // Mutation: the vesting seen most, a day and a second, not read in hours.
  it("says a day and a second in hours", () => {
    expect(formatDuration("86401", "fr")).toBe("24 h");
  });

  // Mutation: the floor removed — a vesting of minutes said to last nothing.
  it("says a duration under an hour 1 h, and none 0 h", () => {
    expect(formatDuration("1200", "fr")).toBe("1 h");
    expect(formatDuration("1", "en")).toBe("1 h");
    expect(formatDuration("0", "fr")).toBe("0 h");
  });

  // Mutation: one locale's units used for both.
  it("speaks each locale's units", () => {
    expect([HOUR, DAY * 3, DAY * 90, YEAR * 3].map((s) => formatDuration(String(s), "en"))).toEqual([
      "1 h",
      "3 d",
      "3 mo",
      "3 yr",
    ]);
  });

  // Mutation: an unknown duration read as 0 h.
  it("says nothing for a duration unknown or that does not parse", () => {
    expect(formatDuration(null, "fr")).toBe("—");
    expect(formatDuration("abc", "en")).toBe("—");
  });
});
