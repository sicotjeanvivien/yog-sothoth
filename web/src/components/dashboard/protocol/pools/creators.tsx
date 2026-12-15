/**
 * The Pools tab's most active creators over the period: the addresses that created the most
 * pools, each with its pools split by the lock put at their birth.
 */

import { getTranslations } from "next-intl/server";

import {
  CELL_CLASS,
  HEAD_ROW_CLASS,
  NUM_CLASS,
  ROW_CLASS,
} from "@/components/dashboard/overview/overview-layout";
import { BlockHeading, closedReason, PeriodNotice } from "@/components/dashboard/overview/overview-parts";
import { BlockFailed } from "@/components/dashboard/overview/overview-states";
import { ApiClientError } from "@/lib/api/errors";
import type { ProtocolResponse } from "@/lib/api/schema/zod.gen";
import { fetchPoolCreationsByCreator } from "@/lib/api/server/protocols";
import { formatCount } from "@/lib/format/format-count";
import { shortenPubkey } from "@/lib/format/pubkey";
import type { Period } from "@/lib/overview/period";
import { BIRTH_LOCKS, type BirthLock } from "@/lib/protocol/pools";

export const CREATORS_SHOWN = 5;

export const CREATORS_SPAN = "col-span-12";

const CREATORS_CLASS = `${CELL_CLASS} ${CREATORS_SPAN} min-h-[262px]`;

const CREATOR_COLUMNS = "grid-cols-[minmax(0,1fr)_minmax(0,0.6fr)_minmax(0,3fr)]";

type BlockProps = {
  period: Period;
  protocol: ProtocolResponse;
  /** The class of each lock, the births chart's. */
  tones: Record<BirthLock, string>;
};

export async function Creators({ period, protocol, tones }: BlockProps) {
  const t = await getTranslations("Dashboard.Protocol.pools.creators");
  const tLocks = await getTranslations("Dashboard.Protocol.pools.births.locks");
  const tPeriod = await getTranslations("Dashboard.Overview.period");
  const title = t("title", { period: tPeriod(`short.${period}`) });

  let creators;
  try {
    creators = await fetchPoolCreationsByCreator(protocol, period, CREATORS_SHOWN);
  } catch (err) {
    if (err instanceof ApiClientError) {
      return (
        <section aria-label={title} className={CREATORS_CLASS}>
          <BlockHeading title={title} info={t("info")} />
          <BlockFailed kind={err.details.kind} />
        </section>
      );
    }
    throw err;
  }

  const closed = await closedReason(creators);

  return (
    <section aria-label={title} className={CREATORS_CLASS}>
      <BlockHeading title={title} info={t("info")} />
      {closed !== null ? (
        <PeriodNotice reason={closed} />
      ) : creators.items.length === 0 ? (
        <p className="py-6 text-[14px] text-dash-ink-2">{t("empty")}</p>
      ) : (
        <div className="overflow-x-auto">
          <div role="table" aria-label={t("tableLabel")} className="min-w-[460px]">
            <div role="row" className={`${HEAD_ROW_CLASS} ${CREATOR_COLUMNS}`}>
              <div role="columnheader">{t("creator")}</div>
              <div role="columnheader" className={NUM_CLASS}>
                {t("pools")}
              </div>
              <div role="columnheader">{t("locks")}</div>
            </div>
            {creators.items.map((row) => (
              <div key={row.creator} role="row" className={`${ROW_CLASS} ${CREATOR_COLUMNS}`}>
                <div role="cell" className="font-dash-mono text-[12px] whitespace-nowrap text-dash-ink-2">
                  {shortenPubkey(row.creator)}
                </div>
                <div role="cell" className={`${NUM_CLASS} text-dash-ink`}>
                  {formatCount(row.pools)}
                </div>
                <div role="cell">
                  <div
                    role="img"
                    aria-label={BIRTH_LOCKS.map((lock) => `${tLocks(lock)} ${formatCount(row.locks[lock])}`).join(" · ")}
                    className="flex h-2.5 gap-0.5"
                  >
                    {BIRTH_LOCKS.filter((lock) => row.locks[lock] > 0).map((lock) => (
                      <div key={lock} className={`min-w-0 ${tones[lock]}`} style={{ flex: `${row.locks[lock]} 1 0` }} />
                    ))}
                  </div>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </section>
  );
}
