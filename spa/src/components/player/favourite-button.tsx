import { Hint } from "@/components/ui/hint"
import { useTranslation } from "react-i18next"
import { Heart } from "lucide-react"
import type { OnAir } from "@/api/schema"
import { Button } from "@/components/ui/button"
import { useFavourites, useMarkFavourite } from "@/hooks/use-favourites"
import { cn } from "@/lib/utils"

export function FavouriteButton({ song }: { song: OnAir }) {
  const { t } = useTranslation()
  const { data: favourites } = useFavourites()
  const mark = useMarkFavourite()
  const { trackId, title } = song
  const isFavourite = favourites?.includes(trackId) ?? false

  return (
    <Hint
      text={t(isFavourite ? "player.removeFavourite" : "player.addFavourite")}
    >
      <Button
        variant="ghost"
        size="icon-lg"
        aria-label={t("player.favourite", { title })}
        aria-pressed={isFavourite}
        disabled={!favourites}
        onClick={() => mark.mutate({ trackId, isFavourite: !isFavourite })}
      >
        <Heart
          aria-hidden="true"
          className={cn(isFavourite && "fill-primary text-primary")}
        />
      </Button>
    </Hint>
  )
}
