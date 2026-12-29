import type { MutationMeta } from "@tanstack/react-query"
import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query"
import { stations } from "@/api/client"
import { millisecondsUntilNextSong } from "@/lib/on-air"
import { problemWith } from "@/lib/station-draft"
import type { LinkKind, Rules, StationRequest } from "@/api/schema"

const HISTORY_REFRESH_MS = 30_000
const STATIONS_KEY = ["stations"] as const

export function useStations() {
  return useQuery({
    queryKey: STATIONS_KEY,
    queryFn: stations.list,
    refetchInterval: (query) =>
      millisecondsUntilNextSong(query.state.data ?? [], Date.now()),
  })
}

export function useHistory(stationId: string) {
  return useQuery({
    queryKey: ["history", stationId],
    queryFn: () => stations.history(stationId),
    refetchInterval: HISTORY_REFRESH_MS,
  })
}

export function usePreview(rules: Rules) {
  return useQuery({
    queryKey: ["preview", rules],
    queryFn: () => stations.preview(rules),
    placeholderData: keepPreviousData,
    retry: false,
    enabled: problemWith(rules) === null,
  })
}

function useStationMutation<TBody, TResult>(
  mutationFn: (body: TBody) => Promise<TResult>,
  success: MutationMeta["success"],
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
  useStationMutation(stations.create, "toast.stationCreated", true)

export const useUpdateStation = (id: string) =>
  useStationMutation(
    (body: StationRequest) => stations.update(id, body),
    "toast.stationSaved",
    true
  )

export const useDeleteStation = () =>
  useStationMutation(stations.remove, "toast.stationDeleted")

export const useReplaceLink = () =>
  useStationMutation(
    ({ id, kind }: { id: string; kind: LinkKind }) =>
      stations.replaceLink(id, kind),
    "toast.linkReplaced"
  )
