export function lengthInWords(totalSeconds: number): string {
  const minutes = Math.round(totalSeconds / 60)
  if (minutes < 60) return `${minutes} min`

  const hours = totalSeconds / 3600
  return `${hours < 10 ? hours.toFixed(1) : Math.round(hours)} hours`
}
