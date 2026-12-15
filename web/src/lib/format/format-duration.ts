/** A duration in one unit, rounded: hours under 48 h, days under 60, months under 2 years, then years. */

import type { FormatLocale } from "./date";

const HOUR = 3600;
const DAY = 24 * HOUR;
const YEAR = 365.25 * DAY;
const MONTH = YEAR / 12;

const UNITS: Record<FormatLocale, Record<"hour" | "day" | "month" | "year", string>> = {
  fr: { hour: "h", day: "j", month: "mois", year: "ans" },
  en: { hour: "h", day: "d", month: "mo", year: "yr" },
};

/** `"86401"` → `"24 h"`; under an hour but not zero → `"1 h"`; `null` or a string that does not parse → "—". */
export function formatDuration(seconds: string | null, locale: FormatLocale): string {
  const value = seconds === null ? Number.NaN : Number(seconds);
  if (!Number.isFinite(value)) {
    return "—";
  }
  const [amount, unit] =
    value < 48 * HOUR
      ? [value / HOUR, "hour" as const]
      : value < 60 * DAY
        ? [value / DAY, "day" as const]
        : value < 2 * YEAR
          ? [value / MONTH, "month" as const]
          : [value / YEAR, "year" as const];
  const rounded = Math.round(amount);
  return `${value > 0 && rounded === 0 ? 1 : rounded} ${UNITS[locale][unit]}`;
}
