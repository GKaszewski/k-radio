import { LanguageCard } from "@/components/settings/language-card"
import { useTranslation } from "react-i18next"
import { createFileRoute } from "@tanstack/react-router"
import { AccountCard } from "@/components/settings/account-card"
import { FirstConnection } from "@/components/settings/first-connection"
import { LibraryCard } from "@/components/settings/library-card"
import { StationListCard } from "@/components/settings/station-list-card"
import { useLibrary } from "@/hooks/use-library"

export const Route = createFileRoute("/_auth/settings")({
  component: SettingsPage,
})

function SettingsPage() {
  const { t } = useTranslation()
  const { data: library } = useLibrary()

  return (
    <div className="mx-auto flex max-w-xl flex-col gap-5">
      <h1 className="text-2xl font-bold">{t("common.settings")}</h1>
      {library && <LibraryCard library={library} />}
      {library === null && <FirstConnection />}
      {library && <StationListCard />}
      <LanguageCard />
      <AccountCard />
    </div>
  )
}
