import { describe, expect, it } from "vitest";

import { seriesOf } from "@/lib/overview/__tests__/series";
import { birthSlotsOf, birthTotalOf, firstDepositOf, lifeCountOf, lockKey } from "../pools";

const AS_OF = "2026-10-25T03:00:00Z";

const hour = (h: number) => new Date(Date.parse(AS_OF) - (24 - h) * 3_600_000).toISOString();

describe("birthSlotsOf", () => {
  // Mutation: the response's step not read.
  it("draws the last hour on its twelve tranches", () => {
    const at = new Date(Date.parse(AS_OF) - 5 * 60_000).toISOString();
    const slots = birthSlotsOf(seriesOf("5m", AS_OF, [{ from: at, pools: 2 }]));

    expect(slots).toHaveLength(12);
    expect(slots.at(-1)?.value).toBe(2);
  });

  // Mutation: a slot without a bar read as zero — an hour not measured drawn as one without birth.
  it("carries each hour's births, and nothing where no bar is", () => {
    const slots = birthSlotsOf(seriesOf("1h", AS_OF, [
      { from: hour(22), pools: 3 },
      { from: hour(23), pools: 0 },
    ]));

    expect(slots.slice(21).map((s) => s.value)).toEqual([null, 3, 0]);
  });
});

describe("birthTotalOf", () => {
  // Mutation: the total started at zero — a period nothing measured read as one without birth.
  it("sums the slots, and is nothing without any bar", () => {
    const slots = birthSlotsOf(seriesOf("1h", AS_OF, [
      { from: hour(22), pools: 3 },
      { from: hour(23), pools: 4 },
    ]));

    expect(birthTotalOf(slots)).toBe(7);
    expect(birthTotalOf(birthSlotsOf(seriesOf("1h", AS_OF, [])))).toBeNull();
  });
});

describe("lockKey", () => {
  // Mutation: a lock not measured read as none — a creation valued before the lock was measured
  // said unlocked.
  it("keeps each lock, and a lock not measured apart from none", () => {
    expect(lockKey("permanent")).toBe("permanent");
    expect(lockKey("vesting")).toBe("vesting");
    expect(lockKey("none")).toBe("none");
    expect(lockKey(null)).toBe("unmeasured");
  });
});

describe("lifeCountOf", () => {
  // Mutation: a window without a row read as 0 — a life cycle not measured shown as one without
  // any change.
  it("is the row's count, and nothing while the window holds no row", () => {
    expect(lifeCountOf([{ opened: 7 }], (r) => r.opened)).toBe(7);
    expect(lifeCountOf([{ opened: 0 }], (r) => r.opened)).toBe(0);
    expect(lifeCountOf([] as { opened: number }[], (r) => r.opened)).toBeNull();
  });
});

describe("firstDepositOf", () => {
  const row = {
    protocol: "meteora_damm_v2" as const,
    deposits: 4,
    depositsValued: 3,
    meanUsd: "5",
    medianUsd: "2",
  };

  // Mutation: the mean and the median exchanged, or the two counts — the coverage read backwards.
  it("carries each value under its name", () => {
    expect(firstDepositOf([row])).toEqual({ mean: "5", median: "2", valued: 3, total: 4 });
  });

  // Mutation: an unknown mean read as 0, or a window without a row read as no deposit.
  it("keeps an unknown value unknown, and nothing while the window holds no row", () => {
    expect(firstDepositOf([{ ...row, depositsValued: 0, meanUsd: null, medianUsd: null }])).toEqual({
      mean: null,
      median: null,
      valued: 0,
      total: 4,
    });
    expect(firstDepositOf([])).toBeNull();
  });
});
