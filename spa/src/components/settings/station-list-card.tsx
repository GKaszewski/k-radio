import { useState } from "react"
import { useTranslation } from "react-i18next"
import { Link2, RefreshCw } from "lucide-react"
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import {
  useReplaceStationListLink,
  useStationListLink,
} from "@/hooks/use-station-list"
import { copyLink } from "@/lib/copy-link"

export function StationListCard() {
  const { t } = useTranslation()
  const [isAsking, setIsAsking] = useState(false)
  const { data: link } = useStationListLink()
  const replace = useReplaceStationListLink()

  if (!link) return null

  const confirm = () => {
    replace.mutate()
    setIsAsking(false)
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("playlist.title")}</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-4">
        <p className="text-sm text-muted-foreground">{t("playlist.text")}</p>
        <div className="flex flex-wrap gap-2">
          {link.url ? (
            <>
              <Button onClick={() => copyLink(link.url, t("playlist.copied"))}>
                <Link2 aria-hidden="true" /> {t("playlist.copy")}
              </Button>
              <Button
                variant="outline"
                disabled={replace.isPending}
                onClick={() => setIsAsking(true)}
              >
                <RefreshCw aria-hidden="true" /> {t("menu.replace")}
              </Button>
            </>
          ) : (
            <Button
              disabled={replace.isPending}
              onClick={() => replace.mutate()}
            >
              <Link2 aria-hidden="true" /> {t("playlist.create")}
            </Button>
          )}
        </div>
      </CardContent>

      <AlertDialog open={isAsking} onOpenChange={setIsAsking}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>{t("playlist.replaceTitle")}</AlertDialogTitle>
            <AlertDialogDescription>
              {t("playlist.replaceText")}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
            <Button variant="destructive" onClick={confirm}>
              {t("menu.replace")}
            </Button>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </Card>
  )
}
