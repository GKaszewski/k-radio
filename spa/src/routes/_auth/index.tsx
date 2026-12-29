import { useTranslation } from "react-i18next"
import { createFileRoute, Link } from "@tanstack/react-router"
import { Plus } from "lucide-react"
import { FirstConnection } from "@/components/settings/first-connection"
import { StationTile } from "@/components/station/station-tile"
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from "@/components/ui/empty"
import { Skeleton } from "@/components/ui/skeleton"
import { useLibrary } from "@/hooks/use-library"
import { useStations } from "@/hooks/use-stations"
import { messageFor } from "@/lib/api-message"
import { buttonLook } from "@/lib/button-style"

export const Route = createFileRoute("/_auth/")({ component: StationWall })

function StationWall() {
  const { t } = useTranslation()
  const library = useLibrary()
  const stations = useStations()
  const error = library.error ?? stations.error

  if (error && !stations.data) return <p role="alert">{messageFor(error)}</p>
  if (library.data === undefined || !stations.data) return <WallSkeleton />
  if (library.data === null) return <FirstConnection />
  if (stations.data.length === 0) return <NoStations />

  return (
    <>
      <div className="mb-5 flex items-center justify-between">
        <h1 className="text-2xl font-bold">{t("common.stations")}</h1>
        <NewStationLink />
      </div>
      <ul className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {stations.data.map((station) => (
          <StationTile key={station.id} station={station} />
        ))}
      </ul>
    </>
  )
}

function NewStationLink() {
  const { t } = useTranslation()
  return (
    <Link to="/stations/new" className={buttonLook({ size: "lg" })}>
      <Plus aria-hidden="true" />
      {t("wall.newStation")}
    </Link>
  )
}

function NoStations() {
  const { t } = useTranslation()
  return (
    <Empty className="py-20">
      <EmptyHeader>
        <EmptyTitle>{t("wall.emptyTitle")}</EmptyTitle>
        <EmptyDescription>{t("wall.emptyText")}</EmptyDescription>
      </EmptyHeader>
      <EmptyContent>
        <NewStationLink />
      </EmptyContent>
    </Empty>
  )
}

function WallSkeleton() {
  return (
    <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      <Skeleton className="h-40" />
      <Skeleton className="h-40" />
      <Skeleton className="h-40" />
    </div>
  )
}
