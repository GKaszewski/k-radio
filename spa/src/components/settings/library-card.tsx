import { useTranslation } from "react-i18next"
import { RefreshCw } from "lucide-react"
import { ConnectLibraryForm } from "./connect-library-form"
import { DisconnectLibrary } from "./disconnect-library"
import type { Library } from "@/api/schema"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Label } from "@/components/ui/label"
import { Switch } from "@/components/ui/switch"
import { useLibrarySettings, useRefreshLibrary } from "@/hooks/use-library"

export function LibraryCard({ library }: { library: Library }) {
  const { t, i18n } = useTranslation()
  const refresh = useRefreshLibrary()
  const settings = useLibrarySettings()

  return (
    <>
      <Card>
        <CardHeader>
          <CardTitle>{t("library.listening")}</CardTitle>
        </CardHeader>
        <CardContent className="flex flex-col gap-6">
          <Setting
            id="counts-plays"
            title={t("library.countPlays")}
            description={t("library.countPlaysText")}
            isOn={library.countsPlays}
            isDisabled={settings.isPending}
            onChange={(countsPlays) => settings.mutate({ countsPlays })}
          />
          <Setting
            id="publishes-stations"
            title={t("library.publish")}
            description={t("library.publishText")}
            isOn={library.publishesStations}
            isDisabled={settings.isPending}
            onChange={(publishesStations) =>
              settings.mutate({ publishesStations })
            }
          />
        </CardContent>
      </Card>
      <Card>
        <CardHeader>
          <CardTitle>{t("library.title")}</CardTitle>
        </CardHeader>
        <CardContent className="flex flex-col gap-6">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <p className="text-sm">
              {t("preview.songs", { count: library.songCount })}
              {library.refreshedAt && (
                <span className="block text-muted-foreground">
                  {t("library.readAt", {
                    time: new Date(library.refreshedAt).toLocaleString(
                      i18n.language
                    ),
                  })}
                </span>
              )}
            </p>
            <Button
              variant="outline"
              disabled={refresh.isPending}
              onClick={() => refresh.mutate()}
            >
              <RefreshCw aria-hidden="true" />
              {refresh.isPending
                ? t("library.refreshing")
                : t("library.refresh")}
            </Button>
          </div>
          <ConnectLibraryForm library={library} />
          <DisconnectLibrary />
        </CardContent>
      </Card>
    </>
  )
}

interface SettingProps {
  id: string
  title: string
  description: string
  isOn: boolean
  isDisabled: boolean
  onChange: (isOn: boolean) => void
}

function Setting(props: SettingProps) {
  const { id, title, description, isOn, isDisabled, onChange } = props

  return (
    <div className="flex items-start justify-between gap-6">
      <div>
        <Label htmlFor={id}>{title}</Label>
        <p id={`${id}-about`} className="mt-1 text-sm text-muted-foreground">
          {description}
        </p>
      </div>
      <Switch
        id={id}
        aria-describedby={`${id}-about`}
        checked={isOn}
        disabled={isDisabled}
        onCheckedChange={onChange}
      />
    </div>
  )
}
