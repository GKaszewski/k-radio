import { Play, Square } from "lucide-react"
import { usePlayer } from "./player-context"
import type { PlayerStatus } from "./player-context"
import type { OnAir } from "@/api/schema"
import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"
import { useNow } from "@/hooks/use-now"
import { progressOf } from "@/lib/on-air"

const STATUS_TEXT: Record<PlayerStatus, string> = {
  stopped: "Stopped",
  connecting: "Tuning in…",
  playing: "Live",
  failed: "No signal, press play to try again",
}

export function PlayerBar() {
  const { station, status, play, stop } = usePlayer()
  if (!station) return null

  const isOn = status === "playing" || status === "connecting"

  return (
    <section
      aria-label="Player"
      className="fixed inset-x-0 bottom-0 z-40 border-t border-border bg-popover pb-[env(safe-area-inset-bottom)] backdrop-blur-xl"
    >
      {station.onAir && <SongProgress onAir={station.onAir} />}
      <div className="mx-auto flex max-w-6xl items-center gap-4 px-4 py-3">
        <Button
          size="icon-lg"
          className="size-12 shrink-0 rounded-full"
          aria-label={isOn ? `Stop ${station.name}` : `Play ${station.name}`}
          onClick={() => (isOn ? stop() : play(station.id))}
        >
          {isOn ? <Square fill="currentColor" /> : <Play fill="currentColor" />}
        </Button>
        <div className="min-w-0 flex-1">
          <p className="truncate font-medium">
            {station.onAir?.title ?? station.name}
          </p>
          <p className="truncate text-sm text-muted-foreground">
            {station.onAir
              ? `${station.onAir.artist} on ${station.name}`
              : "Off air"}
          </p>
        </div>
        <p
          role="status"
          className="flex shrink-0 items-center gap-2 text-sm text-muted-foreground"
        >
          {status === "connecting" && <Spinner />}
          {STATUS_TEXT[status]}
        </p>
      </div>
    </section>
  )
}

function SongProgress({ onAir }: { onAir: OnAir }) {
  const progress = progressOf(onAir, useNow())

  return (
    <div className="h-1 bg-muted" aria-hidden="true">
      <div
        className="h-full bg-primary transition-[width] duration-1000 ease-linear"
        style={{ width: `${progress * 100}%` }}
      />
    </div>
  )
}
