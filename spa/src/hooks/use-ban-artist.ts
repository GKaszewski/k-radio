import i18n from "@/i18n"
import { useMutation, useQueryClient } from "@tanstack/react-query"
import { stations } from "@/api/client"
import type { Rules } from "@/api/schema"
import { toast } from "@/components/ui/toast"
import { messageFor } from "@/lib/api-message"
import { withBan, withoutBan } from "@/lib/never-play"

interface Ban {
  stationId: string
  artist: string
}

async function changeRules(id: string, change: (rules: Rules) => Rules) {
  const { name, colour, rules } = await stations.get(id)
  return stations.update(id, { name, colour, rules: change(rules) })
}

export function useBanArtist() {
  const queryClient = useQueryClient()
  const refresh = () =>
    queryClient.invalidateQueries({ queryKey: ["stations"] })

  const undo = async ({ stationId, artist }: Ban) => {
    try {
      await changeRules(stationId, (rules) => withoutBan(rules, artist))
      toast.add({ title: i18n.t("ban.undone", { artist }), type: "success" })
    } catch (error) {
      toast.add({ title: messageFor(error), type: "error" })
    }
    await refresh()
  }

  return useMutation({
    mutationFn: ({ stationId, artist }: Ban) =>
      changeRules(stationId, (rules) => withBan(rules, artist)),
    onSuccess: async (station, ban) => {
      const id = toast.add({
        title: i18n.t("ban.done", {
          artist: ban.artist,
          station: station.name,
        }),
        description: i18n.t("ban.stillPlaying"),
        type: "success",
        actionProps: {
          children: i18n.t("ban.undo"),
          onClick: () => {
            toast.close(id)
            void undo(ban)
          },
        },
      })
      await refresh()
    },
  })
}
