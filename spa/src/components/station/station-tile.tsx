import { Volume2 } from "lucide-react"
import { StationMenu } from "./station-menu"
import type { Station } from "@/api/schema"
import { usePlayer } from "@/components/player/player-context"
import { gradientOf } from "@/lib/station-colours"
import { cn } from "@/lib/utils"

export function StationTile({ station }: { station: Station }) {
  const player = usePlayer()
  const isPlaying =
    player.station?.id === station.id &&
    (player.status === "playing" || player.status === "connecting")

  return (
    <li
      className={cn(
        "relative overflow-hidden rounded-2xl border border-white/25 bg-linear-to-br shadow-lg backdrop-blur-md",
        "inset-shadow-2xs inset-shadow-white/50 focus-within:ring-3 focus-within:ring-ring",
        gradientOf(station.colour),
        isPlaying && "outline-3 outline-primary"
      )}
    >
      <button
        type="button"
        aria-pressed={isPlaying}
        disabled={!station.privateUrl}
        onClick={() => player.play(station.id)}
        className="flex min-h-40 w-full cursor-pointer flex-col justify-between p-5 text-left text-white outline-none"
      >
        <span className="flex items-center gap-2 pr-10 text-2xl font-bold">
          <span className="truncate">{station.name}</span>
          {isPlaying && <Volume2 className="shrink-0" aria-hidden="true" />}
        </span>
        <NowPlaying station={station} />
      </button>
      <div className="absolute top-3 right-3">
        <StationMenu station={station} />
      </div>
    </li>
  )
}

function NowPlaying({ station }: { station: Station }) {
  if (!station.privateUrl) {
    return (
      <span className="text-sm">
        This link can no longer be read. Replace the private link in the menu.
      </span>
    )
  }

  if (!station.onAir) {
    return (
      <span className="text-sm">
        {station.problem
          ? "Your music library does not answer right now"
          : "Off air, no songs match right now"}
      </span>
    )
  }

  return (
    <span className="flex min-w-0 flex-col">
      <span className="truncate font-medium">{station.onAir.title}</span>
      <span className="truncate text-sm">{station.onAir.artist}</span>
    </span>
  )
}
