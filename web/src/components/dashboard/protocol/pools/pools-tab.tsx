/**
 * The tab 04 of a protocol's page: the pools born over the period, bar by bar and by the lock put
 * at their birth, with the period's medians and the largest first deposits; the positions' life
 * cycle; and the most active creators. The server words every reading.
 */

import { Suspense } from "react";
import { getLocale, getTranslations } from "next-intl/server";

import {
  ADVANCED_ONLY,
  CELL_CLASS,
  GRID_CLASS,
  HEAD_ROW_CLASS,
  LABEL_CLASS,
  NUM_CLASS,
  ROW_CLASS,
} from "@/components/dashboard/overview/overview-layout";
import { BlockHeading, closedReason, PeriodNotice } from "@/components/dashboard/overview/overview-parts";
import { BlockFailed, BlockSkeleton, SkeletonRows } from "@/components/dashboard/overview/overview-states";
import { InfoPopover } from "@/components/shared/info-popover";
import { ApiClientError, type ApiClientErrorKind } from "@/lib/api/errors";
import type { ProtocolResponse } from "@/lib/api/schema/zod.gen";
import {
  fetchLargestLiquidityMoves,
  fetchLiquidityMoveTotals,
  fetchPoolCreationsSeries,
  fetchPoolCreationTotals,
  fetchPositionChangeTotals,
  fetchPositionFirstDepositTotals,
} from "@/lib/api/server/protocols";
import { formatCount } from "@/lib/format/format-count";
import { formatRelative, formatUtcMoment, type FormatLocale } from "@/lib/format/date";
import { formatDuration } from "@/lib/format/format-duration";
import { formatPercent } from "@/lib/format/format-percent";
import { formatUsdCompact } from "@/lib/format/format-usd";
import { pairLabel, shortenPubkey } from "@/lib/format/pubkey";
import { axisOf, daysAgoOf, hourOf, readsClock, roundTicks } from "@/lib/overview/chart";
import type { Period } from "@/lib/overview/period";
import {
  BIRTH_LOCKS,
  birthLockSharesOf,
  birthSlotsOf,
  birthLockSlotsOf,
  birthLockTotalOf,
  birthMediansOf,
  firstDepositOf,
  lifeCountOf,
  lockKey,
  type BirthLock,
  type BirthLockCounts,
  type BirthMedians,
} from "@/lib/protocol/pools";

import { SplitBars, type SplitDetail } from "../split-bars";
import { Creators, CREATORS_SHOWN, CREATORS_SPAN } from "./creators";

/** The chart's height, and its tallest bar a little under it for the top mark's label. */
const CHART_PX = { height: 122, top: 112 } as const;

const DEPOSITS_SHOWN = 5;

const BIRTHS_SPAN = "col-span-12";

const LIFE_SPAN = `col-span-12 ${ADVANCED_ONLY.block}`;

const LIFE_CLASS = `${CELL_CLASS} ${LIFE_SPAN} min-h-[262px]`;

const LIFE_COLUMNS = "grid-cols-[minmax(0,1fr)_auto]";

/** The life cycle's rows, each with the event it counts; the owners are the liquidity moves'. */
const LIFE_ROWS = [
  { key: "opened", event: "create_position" },
  { key: "vestingLocks", event: "lock_position" },
  { key: "permanentLocks", event: "permanent_lock_position" },
  { key: "splits", event: "split_position" },
  { key: "closed", event: "close_position" },
] as const;

const BIRTHS_CLASS = `${CELL_CLASS} ${BIRTHS_SPAN} min-h-[262px]`;

const BIRTH_TONE: Record<BirthLock, string> = {
  none: "bg-dash-flow-create",
  vesting: "bg-dash-lock-vesting",
  permanent: "bg-dash-lock-permanent",
  both: "bg-dash-lock-both",
};

const DEPOSIT_COLUMNS = "grid-cols-[minmax(0,1.2fr)_minmax(0,0.9fr)_auto_auto_auto]";

const MEDIAN_COLUMNS = "grid-cols-[minmax(0,0.8fr)_minmax(0,1fr)_minmax(0,1fr)]";

/** The locks that have medians: a pool born without a lock has none. */
const MEDIAN_LOCKS = ["vesting", "permanent", "both"] as const;

const PER_SLOT = {
  "1h": "perFiveMinutes",
  "24h": "perHour",
  "7d": "perSixHours",
  "30d": "perDay",
} as const;

const CHART_LABEL = {
  "1h": "chartLabelFiveMinutes",
  "24h": "chartLabelHourly",
  "7d": "chartLabelSixHours",
  "30d": "chartLabelDaily",
} as const;

type TabProps = { period: Period; protocol: ProtocolResponse };

export async function PoolsTab({ period, protocol }: TabProps) {
  const t = await getTranslations("Dashboard.Protocol.pools");
  const tPeriod = await getTranslations("Dashboard.Overview.period");

  return (
    <div className={GRID_CLASS}>
      <Suspense
        key={`births-${period}`}
        fallback={
          <BlockSkeleton title={t("births.title")} span={BIRTHS_SPAN} minHeight="min-h-[262px]" shape="chart" />
        }
      >
        <Births period={period} protocol={protocol} />
      </Suspense>
      <Suspense
        key={`life-${period}`}
        fallback={
          <BlockSkeleton
            title={t("life.title", { period: tPeriod(`short.${period}`) })}
            span={LIFE_SPAN}
            minHeight="min-h-[262px]"
            shape={{ rows: 6 }}
          />
        }
      >
        <LifeCycle period={period} protocol={protocol} />
      </Suspense>
      <Suspense
        key={`creators-${period}`}
        fallback={
          <BlockSkeleton
            title={t("creators.title", { period: tPeriod(`short.${period}`) })}
            span={CREATORS_SPAN}
            minHeight="min-h-[262px]"
            shape={{ rows: CREATORS_SHOWN }}
          />
        }
      >
        <Creators period={period} protocol={protocol} tones={BIRTH_TONE} />
      </Suspense>
    </div>
  );
}

/** The births' chart, then side by side the period's medians and the largest first deposits. */
async function Births({ period, protocol }: TabProps) {
  const t = await getTranslations("Dashboard.Protocol.pools.births");
  const title = t("title");

  const [series, totals] = await Promise.all([
    fetchPoolCreationsSeries(protocol, period).catch(failureKind),
    fetchPoolCreationTotals(protocol, period).catch(failureKind),
  ]);
  const chart = typeof series === "string" ? null : await birthsChart(series, period);

  return (
    <section aria-label={title} className={BIRTHS_CLASS}>
      <BlockHeading title={title} info={t("info")}>
        {chart?.legend}
      </BlockHeading>
      {typeof series === "string" ? <BlockFailed kind={series} /> : chart?.body}
      <div className="mt-5 grid items-start gap-x-8 gap-y-6 dash-wide:grid-cols-2">
        <MediansTable totals={totals} />
        <Suspense key={`deposits-${period}`} fallback={<SkeletonRows rows={DEPOSITS_SHOWN} />}>
          <LargestDeposits period={period} protocol={protocol} />
        </Suspense>
      </div>
    </section>
  );
}

/** An API failure as its kind, said in its part's place; any other error goes on. */
function failureKind(err: unknown): ApiClientErrorKind {
  if (err instanceof ApiClientError) return err.details.kind;
  throw err;
}

type BirthsSeries = Awaited<ReturnType<typeof fetchPoolCreationsSeries>>;

type BirthsTotals = Awaited<ReturnType<typeof fetchPoolCreationTotals>>;

async function birthsChart(series: BirthsSeries, period: Period) {
  const t = await getTranslations("Dashboard.Protocol.pools.births");
  const tVolume = await getTranslations("Dashboard.Overview.volume");
  const tPeriod = await getTranslations("Dashboard.Overview.period");
  const locale = (await getLocale()) as FormatLocale;

  const closed = await closedReason(series);
  if (closed !== null) {
    return { legend: null, body: <PeriodNotice reason={closed} /> };
  }

  let slots;
  try {
    slots = birthLockSlotsOf(series);
  } catch (err) {
    return { legend: null, body: <BlockFailed kind={failureKind(err)} /> };
  }
  const grid = birthSlotsOf(series);
  const total = birthLockTotalOf(slots);
  const sumOf = (counts: BirthLockCounts) => BIRTH_LOCKS.reduce((sum, lock) => sum + counts[lock], 0);
  const max = Math.max(0, ...slots.map((s) => (s === null ? 0 : sumOf(s))));
  const scale = (v: number) => (max > 0 ? (v / max) * CHART_PX.top : 0);
  const daysAgo = (days: number) => (days === 0 ? tVolume("today") : tVolume("daysAgo", { days }));
  const moment = (date: Date) => formatUtcMoment(date, locale) ?? "—";
  const percent = (ratio: number | null) => (ratio === null ? "—" : formatPercent(String(ratio), locale));

  const detailOf = (when: string, counts: BirthLockCounts | null): SplitDetail<BirthLock> => {
    const shares = counts === null ? null : birthLockSharesOf(counts);
    return {
      when,
      total: formatCount(counts === null ? null : sumOf(counts)),
      rows: BIRTH_LOCKS.map((lock) => ({
        tone: lock,
        name: t(`locks.${lock}`),
        value: formatCount(counts === null ? null : counts[lock]),
        share: shares === null ? "" : percent(shares[lock]),
      })),
    };
  };

  const bars = grid.map((slot, i) => {
    const counts = slots[i] ?? null;
    const when =
      !readsClock(period)
        ? `${daysAgo(daysAgoOf(grid, i))} · ${moment(slot.from)} → ${moment(slot.to)}`
        : `${hourOf(slot.from)} UTC`;
    if (counts === null) {
      return { segments: [], detail: { when, total: t("noValue"), rows: [] } };
    }
    const height = (v: number) => Math.max(v > 0 ? 1 : 0, Math.round(scale(v)));
    return {
      segments: BIRTH_LOCKS.map((lock) => ({ tone: lock, height: height(counts[lock]) })).filter((s) => s.height > 0),
      detail: detailOf(when, counts),
    };
  });

  const legend = (
    <div className="flex flex-wrap gap-x-4 gap-y-1.5 text-[12px] text-dash-ink-2">
      {BIRTH_LOCKS.map((lock) => (
        <span key={lock}>
          <span aria-hidden="true" className={`mr-1.5 inline-block h-2.5 w-2.5 align-[-1px] ${BIRTH_TONE[lock]}`} />
          {t(`locks.${lock}`)}
        </span>
      ))}
    </div>
  );

  const body = (
    <>
      <p className="mb-2 flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1">
        <span className={LABEL_CLASS}>{t(PER_SLOT[period])}</span>
        <span className="font-dash-mono text-[12px] text-dash-ink-2 tabular-nums">
          {t("total", { total: formatCount(total === null ? null : sumOf(total)) })}
        </span>
      </p>
      <SplitBars
        bars={bars}
        period={detailOf(t("periodTotal", { period: tPeriod(`short.${period}`) }), total)}
        ticks={roundTicks(max)
          .filter(Number.isInteger)
          .map((value) => ({
            bottom: Math.round(scale(value)),
            label: formatCount(value),
          }))}
        axis={axisOf(period, grid, daysAgo)}
        height={CHART_PX.height}
        label={t(CHART_LABEL[period])}
        tones={BIRTH_TONE}
      />
    </>
  );

  return { legend, body };
}

/** The period's medians by lock: the share of the starting liquidity locked, the vesting time. */
async function MediansTable({ totals }: { totals: BirthsTotals | ApiClientErrorKind }) {
  const t = await getTranslations("Dashboard.Protocol.pools.births");
  const locale = (await getLocale()) as FormatLocale;

  if (typeof totals === "string") {
    return <BlockFailed kind={totals} />;
  }
  const closed = await closedReason(totals);
  if (closed !== null) {
    return <PeriodNotice reason={closed} />;
  }
  let medians: BirthMedians | null;
  try {
    medians = birthMediansOf(totals.items);
  } catch (err) {
    return <BlockFailed kind={failureKind(err)} />;
  }
  return (
    <div role="table" aria-label={t("medians.tableLabel")}>
      {/* ⚠️ Each header wraps on its own: the row's `whitespace-nowrap` lays the long ones over each other. */}
      <div role="row" className={`${HEAD_ROW_CLASS} ${MEDIAN_COLUMNS}`}>
        <div role="columnheader">{t("medians.lock")}</div>
        <div role="columnheader" className="text-right whitespace-normal">
          {t("medians.share")}
        </div>
        <div role="columnheader" className="text-right whitespace-normal">
          {t("medians.duration")}
        </div>
      </div>
      {MEDIAN_LOCKS.map((lock) => {
        const median = medians === null ? null : medians[lock];
        return (
          <div key={lock} role="row" className={`${ROW_CLASS} ${MEDIAN_COLUMNS}`}>
            <div role="cell" className="text-dash-ink">
              <span aria-hidden="true" className={`mr-1.5 inline-block h-2.5 w-2.5 align-[-1px] ${BIRTH_TONE[lock]}`} />
              {t(`locks.${lock}`)}
            </div>
            <div role="cell" className={`${NUM_CLASS} text-dash-ink`}>
              {median === null || median.share === null ? "—" : formatPercent(median.share, locale)}
            </div>
            <div role="cell" className={`${NUM_CLASS} text-dash-ink`}>
              {formatDuration(median?.vestingSeconds ?? null, locale)}
            </div>
          </div>
        );
      })}
    </div>
  );
}

async function LargestDeposits({ period, protocol }: TabProps) {
  const t = await getTranslations("Dashboard.Protocol.pools.deposits");
  const tPeriod = await getTranslations("Dashboard.Overview.period");
  const tShell = await getTranslations("Dashboard.shell");
  const locale = (await getLocale()) as FormatLocale;
  const title = t("title", { period: tPeriod(`short.${period}`) });

  const heading = (
    <span className="mb-2 flex min-h-6 items-center gap-1.5">
      <span className={LABEL_CLASS}>{title}</span>
      <InfoPopover label={tShell("metricInfo")} iconSize={14}>
        {t("info")}
      </InfoPopover>
    </span>
  );

  let creations;
  try {
    creations = await fetchLargestLiquidityMoves(protocol, period, DEPOSITS_SHOWN, "create");
  } catch (err) {
    return (
      <div aria-label={title} role="group">
        {heading}
        <BlockFailed kind={failureKind(err)} />
      </div>
    );
  }

  const closed = await closedReason(creations);
  const now = new Date();

  return (
    <div aria-label={title} role="group">
      {heading}
      {closed !== null ? (
        <PeriodNotice reason={closed} />
      ) : creations.items.length === 0 ? (
        <p className="py-6 text-[14px] text-dash-ink-2">{t("empty")}</p>
      ) : (
        <div className="overflow-x-auto">
          <div role="table" aria-label={t("tableLabel")} className="min-w-[420px]">
            <div role="row" className={`${HEAD_ROW_CLASS} ${DEPOSIT_COLUMNS}`}>
              <div role="columnheader">{t("pair")}</div>
              <div role="columnheader">{t("creator")}</div>
              <div role="columnheader">{t("lock")}</div>
              <div role="columnheader" className={NUM_CLASS}>
                {t("deposit")}
              </div>
              <div role="columnheader" className={NUM_CLASS}>
                {t("ago")}
              </div>
            </div>
            {/* ⚠️ The rank in the key: two creations of one transaction share signature and time. */}
            {creations.items.map((creation, rank) => (
              <div key={`${creation.signature}-${rank}`} role="row" className={`${ROW_CLASS} ${DEPOSIT_COLUMNS}`}>
                <div role="cell" className="truncate text-dash-ink">
                  {pairLabel(creation)}
                </div>
                <div role="cell" className="font-dash-mono text-[12px] whitespace-nowrap text-dash-ink-2">
                  {shortenPubkey(creation.owner)}
                </div>
                <div role="cell" className="font-dash-mono text-[12px] whitespace-nowrap text-dash-ink-2">
                  {t(`locks.${lockKey(creation.lock)}`)}
                </div>
                <div role="cell" className={`${NUM_CLASS} text-dash-ink`}>
                  {formatUsdCompact(creation.amountUsd)}
                </div>
                <div role="cell" className={`${NUM_CLASS} text-dash-ink-2`}>
                  {formatRelative(creation.at, locale, now) ?? "—"}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}

/** The positions' life cycle over the period: one count per event, the distinct LPs, and what a
 * position opened in an existing pool first received. */
async function LifeCycle({ period, protocol }: TabProps) {
  const t = await getTranslations("Dashboard.Protocol.pools.life");
  const tPeriod = await getTranslations("Dashboard.Overview.period");
  const tError = await getTranslations("Dashboard.Overview.error");
  const title = t("title", { period: tPeriod(`short.${period}`) });

  let changes, moves, deposits;
  try {
    [changes, moves, deposits] = await Promise.all([
      fetchPositionChangeTotals(protocol, period),
      fetchLiquidityMoveTotals(protocol, period),
      // ⚠️ Their failure is said on their own row only, not over the counts beside it.
      fetchPositionFirstDepositTotals(protocol, period).catch((err: unknown) => {
        if (err instanceof ApiClientError) return err.details.kind;
        throw err;
      }),
    ]);
  } catch (err) {
    if (err instanceof ApiClientError) {
      return (
        <section aria-label={title} className={LIFE_CLASS}>
          <BlockHeading title={title} info={t("info")} />
          <BlockFailed kind={err.details.kind} />
        </section>
      );
    }
    throw err;
  }

  const rows = [
    ...LIFE_ROWS.map(({ key, event }) => ({
      key,
      event,
      count: lifeCountOf(changes.items, (r) => r[key]),
    })),
    {
      key: "owners" as const,
      event: "owner (liquidity)",
      count: lifeCountOf(moves.items, (r) => r.owners),
    },
  ];
  const failed = typeof deposits === "string" ? deposits : null;
  const deposit = typeof deposits === "string" ? null : firstDepositOf(deposits.items);

  return (
    <section aria-label={title} className={LIFE_CLASS}>
      <BlockHeading title={title} info={t("info")} />
      <div role="table" aria-label={title}>
        <div role="row" className={`${HEAD_ROW_CLASS} ${LIFE_COLUMNS}`}>
          <div role="columnheader">{t("step")}</div>
          <div role="columnheader" className={NUM_CLASS}>
            {t("count")}
          </div>
        </div>
        {rows.map((row) => (
          <div key={row.key} role="row" className={`${ROW_CLASS} ${LIFE_COLUMNS}`}>
            <div role="cell" className="min-w-0">
              <div className="truncate text-dash-ink">{t(`rows.${row.key}`)}</div>
              <div className="truncate font-dash-mono text-[11px] text-dash-ink-3">{row.event}</div>
            </div>
            <div role="cell" className={`${NUM_CLASS} text-dash-ink`}>
              {formatCount(row.count)}
            </div>
          </div>
        ))}
        <div role="row" className={`${ROW_CLASS} ${LIFE_COLUMNS}`}>
          <div role="cell" className="min-w-0">
            <div className="truncate text-dash-ink">{t("firstDeposit")}</div>
            <div className="truncate font-dash-mono text-[11px] text-dash-ink-3">
              {t("firstDepositEvent")}
            </div>
          </div>
          <div role="cell" className={`${NUM_CLASS} text-dash-ink`}>
            {failed !== null ? (
              <div className="text-[12px] text-dash-warn">{tError(failed)}</div>
            ) : deposit === null ? (
              formatCount(null)
            ) : (
              <>
                <div>
                  {t("firstDepositValue", {
                    mean: formatUsdCompact(deposit.mean),
                    median: formatUsdCompact(deposit.median),
                  })}
                </div>
                <div className="font-dash-mono text-[11px] text-dash-ink-3">
                  {t("firstDepositMark", {
                    valued: formatCount(deposit.valued),
                    valuedCount: deposit.valued,
                    total: formatCount(deposit.total),
                  })}
                </div>
              </>
            )}
          </div>
        </div>
      </div>
    </section>
  );
}
