import { createContext, use } from "react"
import type { Station } from "@/api/schema"

export type PlayerStatus = "stopped" | "connecting" | "playing" | "failed"

interface Player {
  station: Station | null
  status: PlayerStatus
  play: (stationId: string) => void
  stop: () => void
}

export const PlayerContext = createContext<Player | null>(null)

export function usePlayer(): Player {
  const player = use(PlayerContext)
  if (!player) throw new Error("usePlayer needs a PlayerProvider around it")
  return player
}
