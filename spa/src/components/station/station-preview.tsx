import type { Preview, Rules } from "@/api/schema"
import { Skeleton } from "@/components/ui/skeleton"
import { useDebounced } from "@/hooks/use-debounced"
import { usePreview } from "@/hooks/use-stations"
import { messageFor } from "@/lib/api-message"
import { lengthInWords } from "@/lib/length"
import { gradientOf } from "@/lib/station-colours"
import { cn } from "@/lib/utils"

interface StationPreviewProps {
  name: string
  colour: string
  rules: Rules
}

function countOf({ songCount, totalSeconds }: Preview): string {
  if (songCount === 0) return "No songs match"
  return `${songCount} songs, ${lengthInWords(totalSeconds)}`
}

export function StationPreview({ name, colour, rules }: StationPreviewProps) {
  const settledRules = useDebounced(rules)
  const { data: preview, error, isPlaceholderData } = usePreview(settledRules)
  const isCounting = isPlaceholderData || settledRules !== rules

  if (error) {
    return (
      <p role="alert" className="text-sm">
        {messageFor(error)}
      </p>
    )
  }
  if (!preview) return <Skeleton className="h-72" />

  return (
    <section aria-label="Preview" className="flex flex-col gap-4">
      <div
        className={cn(
          "flex min-h-32 flex-col justify-between rounded-2xl border border-white/25 bg-linear-to-br p-5",
          gradientOf(colour)
        )}
      >
        <p className="truncate text-2xl font-bold">{name || "Your station"}</p>
        <p role="status">{isCounting ? "Counting songs…" : countOf(preview)}</p>
      </div>

      {!isCounting && preview.songCount > 0 && preview.limitsAreShortened && (
        <p className="rounded-lg border border-primary/60 p-3 text-sm">
          There is not enough music for these repeat limits. A song can come
          back after {lengthInWords(preview.songRestMinutes * 60)}, an artist
          after {lengthInWords(preview.artistRestMinutes * 60)}.
        </p>
      )}

      {preview.samples.length > 0 && (
        <div className={cn(isCounting && "opacity-50")}>
          <h2 className="mb-1 text-sm text-muted-foreground">
            It could sound like this
          </h2>
          <ul className="divide-y divide-border">
            {preview.samples.map((song) => (
              <li
                key={`${song.artist}:${song.title}`}
                className="flex justify-between gap-4 py-2 text-sm"
              >
                <span className="truncate">{song.title}</span>
                <span className="max-w-1/2 truncate text-muted-foreground">
                  {song.artist}
                </span>
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  )
}
