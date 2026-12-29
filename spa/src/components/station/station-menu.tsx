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
    toast.add({ title: "Copy this link", description: url, timeout: 0 })
  }
}

export function StationMenu({ station }: { station: Station }) {
  const [question, setQuestion] = useState<Question | null>(null)
  const navigate = useNavigate()
  const remove = useDeleteStation()
  const replaceLink = useReplaceLink()

  const confirm = () => {
    if (question === "delete") remove.mutate(station.id)
    else if (question) replaceLink.mutate({ id: station.id, kind: question })
    setQuestion(null)
  }

  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger
          render={
            <Button
              variant="ghost"
              size="icon"
              className="text-white"
              aria-label={`Options for ${station.name}`}
            />
          }
        >
          <MoreVertical aria-hidden="true" />
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-60">
          <DropdownMenuItem
            onClick={() =>
              navigate({ to: "/stations/$id", params: { id: station.id } })
            }
          >
            <Pencil /> Edit
          </DropdownMenuItem>
          <DropdownMenuItem
            onClick={() =>
              navigate({
                to: "/stations/$id/history",
                params: { id: station.id },
              })
            }
          >
            <History /> Recently played
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem
            disabled={!station.privateUrl}
            onClick={() => copy(station.privateUrl, "Private link copied")}
          >
            <Link2 /> Copy private link
          </DropdownMenuItem>
          <DropdownMenuItem
            disabled={!station.shareUrl}
            onClick={() => copy(station.shareUrl, "Share link copied")}
          >
            <Share2 /> Copy share link
          </DropdownMenuItem>
          <DropdownMenuItem onClick={() => setQuestion("private")}>
            <RefreshCw /> Replace private link
          </DropdownMenuItem>
          <DropdownMenuItem onClick={() => setQuestion("share")}>
            <RefreshCw /> Replace share link
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem
            variant="destructive"
            onClick={() => setQuestion("delete")}
          >
            <Trash2 /> Delete
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>

      <AlertDialog
        open={question !== null}
        onOpenChange={(isOpen) => !isOpen && setQuestion(null)}
      >
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>
              {question === "delete"
                ? `Delete ${station.name}?`
                : `Replace the ${question} link?`}
            </AlertDialogTitle>
            <AlertDialogDescription>
              {question === "delete"
                ? "The station and its links stop working. Your music is not touched."
                : "Everything that uses the old link stops playing."}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <Button variant="destructive" onClick={confirm}>
              {question === "delete" ? "Delete" : "Replace"}
            </Button>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </>
  )
}
