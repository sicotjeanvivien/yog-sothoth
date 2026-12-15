import { describe, expect, it } from "vitest";

import { seriesOf } from "@/lib/overview/__tests__/series";
import {
  birthLockSharesOf,
  birthLockSlotsOf,
  birthLockTotalOf,
  birthMediansOf,
  birthSlotsOf,
  firstDepositOf,
  lifeCountOf,
  lockKey,
  type BirthLockCounts,
} from "../pools";

const AS_OF = "2026-10-25T03:00:00Z";

const hour = (h: number) => new Date(Date.parse(AS_OF) - (24 - h) * 3_600_000).toISOString();

/** A DAMM v2 bar of `h`, its pools those of its locks. */
const bornAt = (h: number, counts: BirthLockCounts) => ({
  from: hour(h),
  pools: counts.none + counts.vesting + counts.permanent + counts.both,
  meteoraDammV2: {
    locks: {
      none: { pools: counts.none },
      vesting: { pools: counts.vesting, medianLockedShare: null, medianVestingSeconds: null },
      permanent: { pools: counts.permanent, medianLockedShare: null },
      both: { pools: counts.both, medianLockedShare: null, medianVestingSeconds: null },
    },
  },
});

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

describe("birthLockSlotsOf", () => {
  // Mutation: a slot without a bar read as zero births of each lock.
  it("carries each hour's births by lock, and nothing where no bar is", () => {
    const slots = birthLockSlotsOf(seriesOf("1h", AS_OF, [
      bornAt(22, { none: 2, vesting: 1, permanent: 0, both: 0 }),
      bornAt(23, { none: 0, vesting: 0, permanent: 3, both: 1 }),
    ]));

    expect(slots).toHaveLength(24);
    expect(slots.slice(21)).toEqual([
      null,
      { none: 2, vesting: 1, permanent: 0, both: 0 },
      { none: 0, vesting: 0, permanent: 3, both: 1 },
    ]);
  });

  // Mutation: a bar without its locks drawn unsplit, or as no birth.
  it("refuses a bar without its locks", () => {
    const series = seriesOf("1h", AS_OF, [{ from: hour(23), pools: 2 }]);

    expect(() => birthLockSlotsOf(series)).toThrow(
      expect.objectContaining({
        details: { kind: "validation", issues: [expect.stringContaining("without meteoraDammV2")] },
      }),
    );
  });

  // Mutation: a bar whose locks fall short of its pools drawn short — births lost without a word.
  it("refuses a bar whose locks do not add up to its pools", () => {
    const short = { ...bornAt(23, { none: 0, vesting: 0, permanent: 0, both: 0 }), pools: 3 };

    expect(() => birthLockSlotsOf(seriesOf("1h", AS_OF, [short]))).toThrow(
      expect.objectContaining({
        details: { kind: "validation", issues: [expect.stringContaining("do not add up")] },
      }),
    );
  });
});

describe("birthLockTotalOf", () => {
  // Mutation: the total started at zero — a period nothing measured read as one without birth;
  // or one lock summed into another.
  it("sums each lock over the slots, and is nothing without any bar", () => {
    const total = birthLockTotalOf([
      { none: 2, vesting: 1, permanent: 0, both: 0 },
      null,
      { none: 5, vesting: 0, permanent: 3, both: 1 },
    ]);

    expect(total).toEqual({ none: 7, vesting: 1, permanent: 3, both: 1 });
    expect(birthLockTotalOf([null, null])).toBeNull();
  });
});

describe("birthLockSharesOf", () => {
  // Mutation: a share over one lock's count, or a period without birth read as 0 %.
  it("divides each lock by the births counted, and has none without a birth", () => {
    expect(birthLockSharesOf({ none: 6, vesting: 2, permanent: 1, both: 1 })).toEqual({
      none: 0.6,
      vesting: 0.2,
      permanent: 0.1,
      both: 0.1,
    });
    expect(birthLockSharesOf({ none: 0, vesting: 0, permanent: 0, both: 0 })).toEqual({
      none: null,
      vesting: null,
      permanent: null,
      both: null,
    });
  });
});

describe("birthMediansOf", () => {
  const locks = {
    none: { pools: 9 },
    vesting: { pools: 2, medianLockedShare: "0.11", medianVestingSeconds: "86401" },
    permanent: { pools: 1, medianLockedShare: "0.3" },
    both: { pools: 1, medianLockedShare: "0.41", medianVestingSeconds: "2592000" },
  };

  // Mutation: the vesting's and the both's medians exchanged, or a permanent lock given a time.
  it("carries each lock's medians under its name, the permanent without a time", () => {
    expect(birthMediansOf([{ meteoraDammV2: { locks } }])).toEqual({
      vesting: { share: "0.11", vestingSeconds: "86401" },
      permanent: { share: "0.3", vestingSeconds: null },
      both: { share: "0.41", vestingSeconds: "2592000" },
    });
  });

  // Mutation: a window without a row read as medians of nothing, or a row without its locks so.
  it("is nothing while the window holds no row, and refuses a row without its locks", () => {
    expect(birthMediansOf([])).toBeNull();
    expect(() => birthMediansOf([{}])).toThrow(
      expect.objectContaining({ details: expect.objectContaining({ kind: "validation" }) }),
    );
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
