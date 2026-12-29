import { Hint } from "@/components/ui/hint"
import { useTranslation } from "react-i18next"
import { Link } from "@tanstack/react-router"
import { Ban, Play, Square } from "lucide-react"
import { FavouriteButton } from "./favourite-button"
import { usePlayer } from "./player-context"

import type { OnAir } from "@/api/schema"
import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"
import { useBanArtist } from "@/hooks/use-ban-artist"
import { useNow } from "@/hooks/use-now"
import { progressOf } from "@/lib/on-air"
import { cn } from "@/lib/utils"

export function PlayerBar() {
  const { t } = useTranslation()
  const { station, status, play, stop } = usePlayer()
  const ban = useBanArtist()
  if (!station) return null

  const stationName = { station: station.name }
  const artist = station.onAir?.leadArtist ?? ""
  const banLabel = t("player.neverPlay", { artist, ...stationName })
  const isOn = status === "playing" || status === "connecting"

  return (
    <section
      aria-label={t("player.name")}
      className="fixed inset-x-0 bottom-0 z-40 border-t border-border bg-popover pb-safe backdrop-blur-xl"
    >
      {station.onAir && <SongProgress onAir={station.onAir} />}
      <div className="mx-auto flex max-w-6xl items-center gap-2 py-3 px-safe sm:gap-4">
        <Button
          size="icon-lg"
          className="size-12 shrink-0 rounded-full"
          aria-label={t(isOn ? "player.stop" : "player.play", stationName)}
          onClick={() => (isOn ? stop() : play(station.id))}
        >
          {isOn ? <Square fill="currentColor" /> : <Play fill="currentColor" />}
        </Button>
        <Hint text={t("menu.history")}>
          <Link
            to="/stations/$id/history"
            params={{ id: station.id }}
            className="block min-w-0 flex-1 rounded-lg outline-none hover:underline focus-visible:ring-3 focus-visible:ring-ring"
          >
            <p className="truncate font-medium">
              {station.onAir?.title ?? station.name}
            </p>
            <p className="truncate text-sm text-muted-foreground">
              <span className={cn(status === "failed" && "max-sm:hidden")}>
                {station.onAir
                  ? t("player.songOn", {
                      artist: station.onAir.artist,
                      ...stationName,
                    })
                  : t("player.offAir")}
              </span>
              {status === "failed" && (
                <span className="sm:hidden" aria-hidden="true">
                  {t("player.failed")}
                </span>
              )}
            </p>
          </Link>
        </Hint>
        {station.onAir && (
          <div className="flex shrink-0 gap-1">
            <FavouriteButton song={station.onAir} />
            <Hint text={banLabel}>
              <Button
                variant="ghost"
                size="icon-lg"
                aria-label={banLabel}
                disabled={ban.isPending}
                onClick={() => ban.mutate({ stationId: station.id, artist })}
              >
                <Ban aria-hidden="true" />
              </Button>
            </Hint>
          </div>
        )}
        <p
          role="status"
          className="flex shrink-0 items-center justify-end gap-2 text-sm text-muted-foreground max-sm:sr-only sm:min-w-28"
        >
          {status === "connecting" && <Spinner />}
          {t(`player.${status}`)}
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
