import { useQuery } from "@tanstack/react-query"
import { server } from "@/api/client"

export function useServerInfo() {
  return useQuery({ queryKey: ["server"], queryFn: server.info })
}
