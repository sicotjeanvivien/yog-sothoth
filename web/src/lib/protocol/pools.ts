/** The pools tab's chart, as data: the pools born in each bar, by the lock put at their birth. */

import { ApiClientError } from "@/lib/api/errors";
import type {
  LiquidityMoveLockResponse,
  PoolBirthLocksResponse,
  PoolCreationsMeteoraDammV2Response,
  ProtocolPositionFirstDepositsResponse,
} from "@/lib/api/schema/zod.gen";
import { slotsOf, type Series, type Slot } from "@/lib/overview/chart";
import { shareOf } from "@/lib/overview/totals";

type BirthBar = { from: string; pools: number };

/** The locks a pool is born under, in the chart's order, bottom first. */
export const BIRTH_LOCKS = ["none", "vesting", "permanent", "both"] as const;

export type BirthLock = (typeof BIRTH_LOCKS)[number];

export type BirthLockCounts = Record<BirthLock, number>;

/** A DAMM v2 row of `pool-creations`, which carries its births' locks. */
type LockedRow = { meteoraDammV2?: PoolCreationsMeteoraDammV2Response | undefined };

/** The pools born in the series' slots; a slot without any bar is `null`, not 0. */
export function birthSlotsOf(series: Series<BirthBar>): Slot[] {
  return slotsOf(
    series,
    series.items.map((bar) => ({ from: bar.from, value: String(bar.pools) })),
  );
}

/**
 * Each slot's births by lock, `null` where no bar is.
 * @throws ApiClientError (validation) on a bar without its locks, or whose locks do not add up to it.
 */
export function birthLockSlotsOf(series: Series<BirthBar & LockedRow>): (BirthLockCounts | null)[] {
  const byStart = new Map(series.items.map((bar) => [Date.parse(bar.from), lockedBarOf(bar)]));
  return birthSlotsOf(series).map((slot) =>
    slot.value === null ? null : (byStart.get(slot.from.getTime()) ?? null),
  );
}

/** The period's births by lock: the slots summed, `null` when none holds a bar. */
export function birthLockTotalOf(slots: readonly (BirthLockCounts | null)[]): BirthLockCounts | null {
  return slots.reduce<BirthLockCounts | null>((total, slot) => {
    if (slot === null) {
      return total;
    }
    return total === null
      ? { ...slot }
      : {
          none: total.none + slot.none,
          vesting: total.vesting + slot.vesting,
          permanent: total.permanent + slot.permanent,
          both: total.both + slot.both,
        };
  }, null);
}

/** Each lock's share of the births counted, `null` where they sum to nothing. */
export function birthLockSharesOf(counts: BirthLockCounts): Record<BirthLock, number | null> {
  const whole = BIRTH_LOCKS.reduce((sum, lock) => sum + counts[lock], 0);
  return {
    none: shareOf(counts.none, whole),
    vesting: shareOf(counts.vesting, whole),
    permanent: shareOf(counts.permanent, whole),
    both: shareOf(counts.both, whole),
  };
}

/** A locked kind's medians over the period: the share of the starting liquidity, the vesting time. */
export type BirthMedian = { share: string | null; vestingSeconds: string | null };

export type BirthMedians = Record<Exclude<BirthLock, "none">, BirthMedian>;

/**
 * The period's medians, `null` while the window holds no row.
 * @throws ApiClientError (validation) on a row without its locks.
 */
export function birthMediansOf(items: readonly LockedRow[]): BirthMedians | null {
  const row = items[0];
  if (row === undefined) {
    return null;
  }
  const locks = locksOf(row);
  return {
    vesting: { share: locks.vesting.medianLockedShare, vestingSeconds: locks.vesting.medianVestingSeconds },
    permanent: { share: locks.permanent.medianLockedShare, vestingSeconds: null },
    both: { share: locks.both.medianLockedShare, vestingSeconds: locks.both.medianVestingSeconds },
  };
}

function lockedBarOf(bar: BirthBar & LockedRow): BirthLockCounts {
  const counts = countsOf(locksOf(bar));
  if (BIRTH_LOCKS.reduce((sum, lock) => sum + counts[lock], 0) !== bar.pools) {
    throw ApiClientError.validation([`the DAMM v2 pool-creations bar at ${bar.from}: its locks do not add up to its pools`]);
  }
  return counts;
}

function locksOf(row: LockedRow): PoolBirthLocksResponse {
  if (row.meteoraDammV2 === undefined) {
    throw ApiClientError.validation(["a DAMM v2 pool-creations row without meteoraDammV2.locks"]);
  }
  return row.meteoraDammV2.locks;
}

function countsOf(locks: PoolBirthLocksResponse): BirthLockCounts {
  return {
    none: locks.none.pools,
    vesting: locks.vesting.pools,
    permanent: locks.permanent.pools,
    both: locks.both.pools,
  };
}

/** The word of a creation's lock: `unmeasured` for a move valued before it was measured. */
export function lockKey(lock: LiquidityMoveLockResponse | null): LiquidityMoveLockResponse | "unmeasured" {
  return lock ?? "unmeasured";
}

/** A life cycle count as its window serves it: `null` while the window holds no row. */
export function lifeCountOf<T>(items: readonly T[], count: (row: T) => number): number | null {
  const row = items[0];
  return row === undefined ? null : count(row);
}

type FirstDeposit = { mean: string | null; median: string | null; valued: number; total: number };

/** The first deposits as their window serves them: `null` while it holds no row. */
export function firstDepositOf(
  items: readonly ProtocolPositionFirstDepositsResponse[],
): FirstDeposit | null {
  const row = items[0];
  return row === undefined
    ? null
    : { mean: row.meanUsd, median: row.medianUsd, valued: row.depositsValued, total: row.deposits };
}
