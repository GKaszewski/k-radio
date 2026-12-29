import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query"
import { stations } from "@/api/client"
import { millisecondsUntilNextSong } from "@/lib/on-air"
import type { LinkKind, Rules, StationRequest } from "@/api/schema"

const STATIONS_KEY = ["stations"] as const

export function useStations() {
  return useQuery({
    queryKey: STATIONS_KEY,
    queryFn: stations.list,
    refetchInterval: (query) =>
      millisecondsUntilNextSong(query.state.data ?? [], Date.now()),
  })
}

export function usePreview(rules: Rules) {
  return useQuery({
    queryKey: ["preview", rules],
    queryFn: () => stations.preview(rules),
    placeholderData: keepPreviousData,
    retry: false,
  })
}

function useStationMutation<TBody, TResult>(
  mutationFn: (body: TBody) => Promise<TResult>,
  success: string,
  silent = false
) {
  const queryClient = useQueryClient()

  return useMutation({
    meta: { success, silent },
    mutationFn,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: STATIONS_KEY }),
  })
}

export const useCreateStation = () =>
  useStationMutation(stations.create, "On the air!", true)

export const useUpdateStation = (id: string) =>
  useStationMutation(
    (body: StationRequest) => stations.update(id, body),
    "Station saved",
    true
  )

export const useDeleteStation = () =>
  useStationMutation(stations.remove, "Station deleted")

export const useReplaceLink = () =>
  useStationMutation(
    ({ id, kind }: { id: string; kind: LinkKind }) =>
      stations.replaceLink(id, kind),
    "New link created, the old one no longer works"
  )
