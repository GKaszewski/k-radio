import { createFileRoute, Link } from "@tanstack/react-router"
import { Plus } from "lucide-react"
import { ConnectLibraryForm } from "@/components/settings/connect-library-form"
import { StationTile } from "@/components/station/station-tile"
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card"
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
        <h1 className="text-2xl font-bold">Stations</h1>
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
  return (
    <Link to="/stations/new" className={buttonLook({ size: "lg" })}>
      <Plus aria-hidden="true" />
      New station
    </Link>
  )
}

function FirstConnection() {
  return (
    <Card className="mx-auto max-w-md">
      <CardHeader>
        <CardTitle>Connect your music</CardTitle>
        <CardDescription>
          K-Radio plays from Navidrome or any other Subsonic server. Your files
          are only read, never changed.
        </CardDescription>
      </CardHeader>
      <CardContent>
        <ConnectLibraryForm />
      </CardContent>
    </Card>
  )
}

function NoStations() {
  return (
    <Empty className="py-20">
      <EmptyHeader>
        <EmptyTitle>Nothing on the air yet</EmptyTitle>
        <EmptyDescription>
          Create your first station: a decade, a genre, or a playlist you love.
        </EmptyDescription>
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
