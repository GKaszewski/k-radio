import type { OnAir, Station } from "@/api/schema"

const SOONEST_MS = 5_000
const LATEST_MS = 30_000

function endOf(onAir: OnAir): number {
  return Date.parse(onAir.startsAt) + onAir.durationSeconds * 1000
}

export function progressOf(onAir: OnAir, now: number): number {
  const played = now - Date.parse(onAir.startsAt)
  return Math.min(1, Math.max(0, played / (onAir.durationSeconds * 1000)))
}

export function millisecondsUntilNextSong(
  stations: Station[],
  now: number
): number {
  const waits = stations.flatMap(({ onAir }) =>
    onAir ? [endOf(onAir) - now + 1000] : []
  )
  return Math.min(LATEST_MS, Math.max(SOONEST_MS, Math.min(...waits)))
}
