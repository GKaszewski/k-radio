import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query"
import { stationList } from "@/api/client"

const STATION_LIST_KEY = ["station-list"] as const

export function useStationListLink() {
  return useQuery({ queryKey: STATION_LIST_KEY, queryFn: stationList.link })
}

export function useReplaceStationListLink() {
  const queryClient = useQueryClient()

  return useMutation({
    meta: { success: "toast.playlistReady" },
    mutationFn: stationList.replaceLink,
    onSuccess: (link) => queryClient.setQueryData(STATION_LIST_KEY, link),
  })
}
