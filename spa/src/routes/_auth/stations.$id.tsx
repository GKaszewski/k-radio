import { useTranslation } from "react-i18next"
import { createFileRoute, useNavigate } from "@tanstack/react-router"
import { StationForm } from "@/components/station/station-form"
import { Skeleton } from "@/components/ui/skeleton"
import { useRuleOptions } from "@/hooks/use-library"
import { useStations, useUpdateStation } from "@/hooks/use-stations"
import { messageFor } from "@/lib/api-message"

export const Route = createFileRoute("/_auth/stations/$id")({
  component: EditStation,
})

function EditStation() {
  const { t } = useTranslation()
  const { id } = Route.useParams()
  const options = useRuleOptions()
  const stations = useStations()
  const update = useUpdateStation(id)
  const navigate = useNavigate()
  const station = stations.data?.find((candidate) => candidate.id === id)
  const error = options.error ?? stations.error

  if (!options.data || !stations.data) {
    return error ? (
      <p role="alert">{messageFor(error)}</p>
    ) : (
      <Skeleton className="h-96" />
    )
  }
  if (!station) return <p>{t("station.missing")}</p>

  return (
    <>
      <h1 className="mb-5 text-2xl font-bold">
        {t("station.editTitle", { station: station.name })}
      </h1>
      <StationForm
        key={id}
        station={station}
        options={options.data}
        isSaving={update.isPending}
        error={update.error}
        onSave={(request) =>
          update.mutate(request, { onSuccess: () => navigate({ to: "/" }) })
        }
      />
    </>
  )
}
