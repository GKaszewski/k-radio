import { useTranslation } from "react-i18next"
import { useState } from "react"
import { usePlayer } from "@/components/player/player-context"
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
import { useDisconnectLibrary } from "@/hooks/use-library"

export function DisconnectLibrary() {
  const { t } = useTranslation()
  const [isAsking, setIsAsking] = useState(false)
  const disconnect = useDisconnectLibrary()
  const { stop } = usePlayer()

  const confirm = () => {
    setIsAsking(false)
    stop()
    disconnect.mutate()
  }

  return (
    <>
      <Button
        variant="destructive"
        className="self-start"
        disabled={disconnect.isPending}
        onClick={() => setIsAsking(true)}
      >
        {t("library.disconnect")}
      </Button>
      <AlertDialog open={isAsking} onOpenChange={setIsAsking}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>{t("library.disconnectTitle")}</AlertDialogTitle>
            <AlertDialogDescription>
              {t("library.disconnectText")}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
            <Button variant="destructive" onClick={confirm}>
              {t("library.disconnectConfirm")}
            </Button>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </>
  )
}
