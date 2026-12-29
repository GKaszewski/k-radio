import { useTranslation } from "react-i18next"
import { Hint } from "@/components/ui/hint"
import { STATION_COLOURS } from "@/lib/station-colours"
import type { StationColour } from "@/lib/station-colours"
import { cn } from "@/lib/utils"

interface ColourPickerProps {
  value: string
  onChange: (colour: string) => void
}

export function ColourPicker({ value, onChange }: ColourPickerProps) {
  const { t } = useTranslation()
  const colours = Object.keys(STATION_COLOURS) as StationColour[]

  return (
    <fieldset>
      <legend className="mb-2 text-sm font-medium">
        {t("station.colour")}
      </legend>
      <div className="grid w-fit grid-cols-4 gap-3 sm:grid-cols-8">
        {colours.map((colour) => (
          <Hint key={colour} text={t(`colours.${colour}`)}>
            <label className="cursor-pointer">
              <input
                type="radio"
                name="colour"
                value={colour}
                checked={value === colour}
                onChange={() => onChange(colour)}
                className="peer sr-only"
              />
              <span className="sr-only">{t(`colours.${colour}`)}</span>
              <span
                aria-hidden="true"
                className={cn(
                  "block size-8 rounded-lg border border-white/30 bg-linear-to-br peer-checked:ring-3 peer-checked:ring-white peer-focus-visible:ring-3 peer-focus-visible:ring-primary pointer-coarse:size-11",
                  STATION_COLOURS[colour]
                )}
              />
            </label>
          </Hint>
        ))}
      </div>
    </fieldset>
  )
}
