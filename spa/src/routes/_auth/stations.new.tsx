import { useTranslation } from "react-i18next"
import { createFileRoute, useNavigate } from "@tanstack/react-router"
import { StationForm } from "@/components/station/station-form"
import { Skeleton } from "@/components/ui/skeleton"
import { useRuleOptions } from "@/hooks/use-library"
import { useCreateStation } from "@/hooks/use-stations"
import { messageFor } from "@/lib/api-message"

export const Route = createFileRoute("/_auth/stations/new")({
  component: NewStation,
})

function NewStation() {
  const { t } = useTranslation()
  const options = useRuleOptions()
  const create = useCreateStation()
  const navigate = useNavigate()

  return (
    <>
      <h1 className="mb-5 text-2xl font-bold">{t("wall.newStation")}</h1>
      {options.error && <p role="alert">{messageFor(options.error)}</p>}
      {options.isPending && <Skeleton className="h-96" />}
      {options.data && (
        <StationForm
          options={options.data}
          isSaving={create.isPending}
          error={create.error}
          onSave={(request) =>
            create.mutate(request, { onSuccess: () => navigate({ to: "/" }) })
          }
        />
      )}
    </>
  )
}
