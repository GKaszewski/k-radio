import type { TFunction } from "i18next"
import { useTranslation } from "react-i18next"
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

function countOf({ songCount, totalSeconds }: Preview, t: TFunction): string {
  if (songCount === 0) return t("preview.none")
  return t("preview.total", {
    songs: t("preview.songs", { count: songCount }),
    length: lengthInWords(totalSeconds, t),
  })
}

function useLivePreview(rules: Rules) {
  const settledRules = useDebounced(rules)
  const { data: preview, error, isPlaceholderData } = usePreview(settledRules)
  const isCounting = isPlaceholderData || settledRules !== rules
  return { preview, error, isCounting }
}

export function SongCount({ rules }: { rules: Rules }) {
  const { t } = useTranslation()
  const { preview, error, isCounting } = useLivePreview(rules)
  if (!preview || error) return null

  return (
    <p aria-hidden="true" className="text-sm text-muted-foreground lg:hidden">
      {isCounting ? t("preview.counting") : countOf(preview, t)}
    </p>
  )
}

export function StationPreview({ name, colour, rules }: StationPreviewProps) {
  const { t } = useTranslation()
  const { preview, error, isCounting } = useLivePreview(rules)

  if (error) {
    return (
      <p role="alert" className="text-sm">
        {messageFor(error)}
      </p>
    )
  }
  if (!preview) return <Skeleton className="h-72" />

  return (
    <section aria-label={t("preview.name")} className="flex flex-col gap-4">
      <div
        className={cn(
          "flex min-h-32 flex-col justify-between rounded-2xl border border-white/25 bg-linear-to-br p-5",
          gradientOf(colour)
        )}
      >
        <p className="truncate text-2xl font-bold">
          {name || t("preview.placeholder")}
        </p>
        <p role="status">
          {isCounting ? t("preview.counting") : countOf(preview, t)}
        </p>
      </div>

      {!isCounting && preview.songCount > 0 && preview.limitsAreShortened && (
        <p className="rounded-lg border border-primary/60 p-3 text-sm">
          {t("preview.shortened", {
            song: lengthInWords(preview.songRestMinutes * 60, t),
            artist: lengthInWords(preview.artistRestMinutes * 60, t),
          })}
        </p>
      )}

      {preview.samples.length > 0 && (
        <div className={cn(isCounting && "opacity-50")}>
          <h2 className="mb-1 text-sm text-muted-foreground">
            {t("preview.samples")}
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
