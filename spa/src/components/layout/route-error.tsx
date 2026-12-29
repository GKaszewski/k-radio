import { useRouter } from "@tanstack/react-router"
import { RotateCw } from "lucide-react"
import { Button } from "@/components/ui/button"
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from "@/components/ui/empty"

export function RouteError({ error }: { error: unknown }) {
  const router = useRouter()

  return (
    <Empty className="py-16">
      <EmptyHeader>
        <EmptyTitle>This screen did not load</EmptyTitle>
        <EmptyDescription>
          {error instanceof Error ? error.message : "Something went wrong."}
        </EmptyDescription>
      </EmptyHeader>
      <EmptyContent>
        <Button variant="outline" onClick={() => router.invalidate()}>
          <RotateCw className="mr-2 h-4 w-4" aria-hidden="true" />
          Try again
        </Button>
      </EmptyContent>
    </Empty>
  )
}
