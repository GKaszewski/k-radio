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
        Disconnect library
      </Button>
      <AlertDialog open={isAsking} onOpenChange={setIsAsking}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Disconnect your music library?</AlertDialogTitle>
            <AlertDialogDescription>
              Your stations stay here, but they are off air until you connect a
              library again. Both listening settings go back to their defaults,
              so counting plays is on again. Your music is not touched.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <Button variant="destructive" onClick={confirm}>
              Disconnect
            </Button>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </>
  )
}
