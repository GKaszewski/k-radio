import type { TFunction } from "i18next"

const LONG_ENOUGH_TO_ROUND = 10

export function lengthInWords(totalSeconds: number, t: TFunction): string {
  const minutes = Math.round(totalSeconds / 60)
  if (minutes < 60) return t("length.minutes", { count: minutes })

  const hours = totalSeconds / 3600
  const count =
    hours < LONG_ENOUGH_TO_ROUND
      ? Math.round(hours * 10) / 10
      : Math.round(hours)
  return t("length.hours", { count })
}
