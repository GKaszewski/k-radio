import i18n from "@/i18n"

export function timeOf(startsAt: string, now: Date): string {
  const start = new Date(startsAt)
  const isToday = start.toDateString() === now.toDateString()
  return start.toLocaleString(i18n.language, {
    weekday: isToday ? undefined : "short",
    hour: "2-digit",
    minute: "2-digit",
  })
}
