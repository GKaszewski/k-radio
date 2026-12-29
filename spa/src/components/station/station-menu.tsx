import i18n from "@/i18n"
import { Hint } from "@/components/ui/hint"
import { useTranslation } from "react-i18next"
import { useState } from "react"
import { useNavigate } from "@tanstack/react-router"
import {
  History,
  Link2,
  MoreVertical,
  Pencil,
  RefreshCw,
  Share2,
  Trash2,
} from "lucide-react"
import type { LinkKind, Station } from "@/api/schema"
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
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu"
import { toast } from "@/components/ui/toast"
import { useDeleteStation, useReplaceLink } from "@/hooks/use-stations"

type Question = LinkKind | "delete"

async function copy(url: string | null, message: string) {
  if (!url) return
  try {
    await navigator.clipboard.writeText(url)
    toast.add({ title: message, type: "success" })
  } catch {
    toast.add({
      title: i18n.t("menu.copyByHand"),
      description: url,
      timeout: 0,
    })
  }
}

export function StationMenu({ station }: { station: Station }) {
  const { t } = useTranslation()
  const [question, setQuestion] = useState<Question | null>(null)
  const navigate = useNavigate()
  const remove = useDeleteStation()
  const replaceLink = useReplaceLink()

  const titleOf = (asked: Question | null) => {
    if (asked === "private") return t("menu.replacePrivateTitle")
    if (asked === "share") return t("menu.replaceShareTitle")
    return t("menu.deleteTitle", { station: station.name })
  }

  const confirm = () => {
    if (question === "delete") remove.mutate(station.id)
    else if (question) replaceLink.mutate({ id: station.id, kind: question })
    setQuestion(null)
  }

  return (
    <>
      <DropdownMenu>
        <Hint text={t("menu.tooltip")}>
          <DropdownMenuTrigger
            render={
              <Button
                variant="ghost"
                size="icon"
                className="text-white"
                aria-label={t("menu.label", { station: station.name })}
              />
            }
          >
            <MoreVertical aria-hidden="true" />
          </DropdownMenuTrigger>
        </Hint>
        <DropdownMenuContent
          align="end"
          className="w-72 max-w-[calc(100vw-2rem)]"
        >
          <DropdownMenuItem
            onClick={() =>
              navigate({ to: "/stations/$id", params: { id: station.id } })
            }
          >
            <Pencil /> {t("menu.edit")}
          </DropdownMenuItem>
          <DropdownMenuItem
            onClick={() =>
              navigate({
                to: "/stations/$id/history",
                params: { id: station.id },
              })
            }
          >
            <History /> {t("menu.history")}
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem
            disabled={!station.privateUrl}
            onClick={() => copy(station.privateUrl, t("menu.privateCopied"))}
          >
            <Link2 /> {t("menu.copyPrivate")}
          </DropdownMenuItem>
          <DropdownMenuItem
            disabled={!station.shareUrl}
            onClick={() => copy(station.shareUrl, t("menu.shareCopied"))}
          >
            <Share2 /> {t("menu.copyShare")}
          </DropdownMenuItem>
          <DropdownMenuItem onClick={() => setQuestion("private")}>
            <RefreshCw /> {t("menu.replacePrivate")}
          </DropdownMenuItem>
          <DropdownMenuItem onClick={() => setQuestion("share")}>
            <RefreshCw /> {t("menu.replaceShare")}
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem
            variant="destructive"
            onClick={() => setQuestion("delete")}
          >
            <Trash2 /> {t("common.delete")}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>

      <AlertDialog
        open={question !== null}
        onOpenChange={(isOpen) => !isOpen && setQuestion(null)}
      >
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>{titleOf(question)}</AlertDialogTitle>
            <AlertDialogDescription>
              {question === "delete"
                ? t("menu.deleteText")
                : t("menu.replaceText")}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
            <Button variant="destructive" onClick={confirm}>
              {question === "delete" ? t("common.delete") : t("menu.replace")}
            </Button>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </>
  )
}
