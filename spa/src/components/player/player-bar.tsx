import { Link } from "@tanstack/react-router"
import { Ban, Play, Square } from "lucide-react"
import { FavouriteButton } from "./favourite-button"
import { usePlayer } from "./player-context"
import type { PlayerStatus } from "./player-context"
import type { OnAir } from "@/api/schema"
import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"
import { useBanArtist } from "@/hooks/use-ban-artist"
import { useNow } from "@/hooks/use-now"
import { progressOf } from "@/lib/on-air"
import { cn } from "@/lib/utils"

const STATUS_TEXT: Record<PlayerStatus, string> = {
  stopped: "Stopped",
  connecting: "Tuning in…",
  playing: "Live",
  failed: "No signal, press play to try again",
}

export function PlayerBar() {
  const { station, status, play, stop } = usePlayer()
  const ban = useBanArtist()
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
        <Link
          to="/stations/$id/history"
          params={{ id: station.id }}
          title="Recently played"
          className="min-w-0 flex-1 rounded-lg outline-none hover:underline focus-visible:ring-3 focus-visible:ring-ring"
        >
          <p className="truncate font-medium">
            {station.onAir?.title ?? station.name}
          </p>
          <p className="truncate text-sm text-muted-foreground">
            {station.onAir
              ? `${station.onAir.artist} on ${station.name}`
              : "Off air"}
          </p>
        </Link>
        {station.onAir && (
          <div className="flex shrink-0 gap-1">
            <FavouriteButton song={station.onAir} />
            <Button
              variant="ghost"
              size="icon-lg"
              aria-label={`Never play ${station.onAir.leadArtist} on ${station.name}`}
              title={`Never play ${station.onAir.leadArtist} here`}
              disabled={ban.isPending}
              onClick={() =>
                station.onAir &&
                ban.mutate({
                  stationId: station.id,
                  artist: station.onAir.leadArtist,
                })
              }
            >
              <Ban aria-hidden="true" />
            </Button>
          </div>
        )}
        <p
          role="status"
          className={cn(
            "flex shrink-0 items-center gap-2 text-sm text-muted-foreground",
            status !== "failed" && "max-sm:sr-only"
          )}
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
