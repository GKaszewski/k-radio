import type { MutationMeta } from "@tanstack/react-query"
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query"
import { ApiError, library } from "@/api/client"
import type { Library } from "@/api/schema"

const LIBRARY_KEY = ["library"] as const

async function findLibrary(): Promise<Library | null> {
  try {
    return await library.get()
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) return null
    throw error
  }
}

export function useLibrary() {
  return useQuery({ queryKey: LIBRARY_KEY, queryFn: findLibrary })
}

export function useRuleOptions() {
  return useQuery({
    queryKey: ["rule-options"],
    queryFn: library.options,
    staleTime: 5 * 60 * 1000,
  })
}

function useLibraryMutation<T>(
  mutationFn: (body: T) => Promise<Library>,
  success: MutationMeta["success"],
  silent = false
) {
  const queryClient = useQueryClient()

  return useMutation({
    meta: { success, silent },
    mutationFn,
    onSuccess: (data) => {
      queryClient.setQueryData(LIBRARY_KEY, data)
      queryClient.invalidateQueries({ queryKey: ["rule-options"] })
      queryClient.invalidateQueries({ queryKey: ["favourites"] })
      queryClient.invalidateQueries({ queryKey: ["stations"] })
    },
  })
}

export const useConnectLibrary = () =>
  useLibraryMutation(library.connect, "toast.libraryConnected", true)

export function useDisconnectLibrary() {
  const queryClient = useQueryClient()

  return useMutation({
    meta: { success: "toast.libraryDisconnected" },
    mutationFn: library.disconnect,
    onSuccess: () => {
      queryClient.setQueryData(LIBRARY_KEY, null)
      queryClient.removeQueries({ queryKey: ["favourites"] })
      queryClient.removeQueries({ queryKey: ["rule-options"] })
      return queryClient.invalidateQueries({ queryKey: ["stations"] })
    },
  })
}

export const useRefreshLibrary = () =>
  useLibraryMutation<void>(library.refresh, "toast.libraryRefreshed")

export const useLibrarySettings = () =>
  useLibraryMutation(library.change, "toast.saved")
