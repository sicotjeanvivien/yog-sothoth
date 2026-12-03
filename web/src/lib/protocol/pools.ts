/** The pools tab's chart, as data: the pools born in each bar. */

import type {
  LiquidityMoveLockResponse,
  ProtocolPositionFirstDepositsResponse,
} from "@/lib/api/schema/zod.gen";
import { slotsOf, type Series, type Slot } from "@/lib/overview/chart";

type BirthBar = { from: string; pools: number };

/** The pools born in the series' slots; a slot without any bar is `null`, not 0. */
export function birthSlotsOf(series: Series<BirthBar>): Slot[] {
  return slotsOf(
    series,
    series.items.map((bar) => ({ from: bar.from, value: String(bar.pools) })),
  );
}

/** The period's births: the slots summed, `null` when none holds a bar. */
export function birthTotalOf(slots: readonly Slot[]): number | null {
  return slots.reduce<number | null>(
    (total, slot) => (slot.value === null ? total : (total ?? 0) + slot.value),
    null,
  );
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
