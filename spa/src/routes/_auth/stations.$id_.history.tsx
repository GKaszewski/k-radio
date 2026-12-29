import { useTranslation } from "react-i18next"
import { createFileRoute, Link } from "@tanstack/react-router"
import type { OnAir } from "@/api/schema"
import { FavouriteButton } from "@/components/player/favourite-button"
import { Card, CardContent } from "@/components/ui/card"
import { Skeleton } from "@/components/ui/skeleton"
import { useHistory, useStations } from "@/hooks/use-stations"
import { messageFor } from "@/lib/api-message"
import { timeOf } from "@/lib/time-of"

export const Route = createFileRoute("/_auth/stations/$id_/history")({
  component: StationHistory,
})

function StationHistory() {
  const { t } = useTranslation()
  const { id } = Route.useParams()
  const history = useHistory(id)
  const { data: stations } = useStations()
  const name = stations?.find((station) => station.id === id)?.name

  return (
    <div className="mx-auto max-w-2xl">
      <h1 className="text-2xl font-bold">{t("history.title")}</h1>
      <p className="text-muted-foreground">
        {name && t("history.station", { station: name })}
      </p>
      <Link to="/" className="mb-5 inline-flex min-h-11 items-center underline">
        {t("history.back")}
      </Link>
      {history.data ? (
        <SongList songs={history.data} />
      ) : history.error ? (
        <p role="alert">{messageFor(history.error)}</p>
      ) : (
        <Skeleton className="h-96" />
      )}
    </div>
  )
}

function SongList({ songs }: { songs: OnAir[] }) {
  const { t } = useTranslation()
  if (songs.length === 0) return <p>{t("history.empty")}</p>

  return (
    <Card>
      <CardContent>
        <ul className="divide-y divide-border">
          {songs.map((song) => (
            <li key={song.startsAt} className="flex items-center gap-4 py-2">
              <time
                dateTime={song.startsAt}
                className="w-20 shrink-0 text-sm text-muted-foreground"
              >
                {timeOf(song.startsAt, new Date())}
              </time>
              <div className="min-w-0 flex-1">
                <p className="truncate font-medium">{song.title}</p>
                <p className="truncate text-sm text-muted-foreground">
                  {song.artist}
                </p>
              </div>
              <FavouriteButton song={song} />
            </li>
          ))}
        </ul>
      </CardContent>
    </Card>
  )
}
