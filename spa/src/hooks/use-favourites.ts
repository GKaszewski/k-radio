import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query"
import { library } from "@/api/client"

const FAVOURITES_KEY = ["favourites"] as const

interface Mark {
  trackId: string
  isFavourite: boolean
}

export function useFavourites() {
  return useQuery({
    queryKey: FAVOURITES_KEY,
    queryFn: library.favourites,
    staleTime: 60 * 1000,
  })
}

export function useMarkFavourite() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ trackId, isFavourite }: Mark) =>
      library.markFavourite(trackId, isFavourite),
    onMutate: async ({ trackId, isFavourite }) => {
      await queryClient.cancelQueries({ queryKey: FAVOURITES_KEY })
      queryClient.setQueryData<string[]>(FAVOURITES_KEY, (known = []) => {
        const others = known.filter((id) => id !== trackId)
        return isFavourite ? [...others, trackId] : others
      })
    },
    onSettled: () =>
      queryClient.invalidateQueries({ queryKey: FAVOURITES_KEY }),
  })
}
