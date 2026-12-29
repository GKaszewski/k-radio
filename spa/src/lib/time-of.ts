export function timeOf(startsAt: string, now: Date): string {
  const start = new Date(startsAt)
  const isToday = start.toDateString() === now.toDateString()
  return start.toLocaleString(undefined, {
    weekday: isToday ? undefined : "short",
    hour: "2-digit",
    minute: "2-digit",
  })
}
