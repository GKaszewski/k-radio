import { STATION_COLOURS } from "@/lib/station-colours"
import { cn } from "@/lib/utils"

interface ColourPickerProps {
  value: string
  onChange: (colour: string) => void
}

export function ColourPicker({ value, onChange }: ColourPickerProps) {
  return (
    <fieldset>
      <legend className="mb-2 text-sm font-medium">Colour</legend>
      <div className="flex flex-wrap gap-3">
        {Object.entries(STATION_COLOURS).map(([colour, gradient]) => (
          <label key={colour} className="cursor-pointer">
            <input
              type="radio"
              name="colour"
              value={colour}
              checked={value === colour}
              onChange={() => onChange(colour)}
              className="peer sr-only"
            />
            <span className="sr-only">{colour}</span>
            <span
              aria-hidden="true"
              className={cn(
                "block size-8 rounded-lg border border-white/30 bg-linear-to-br ring-offset-2 ring-offset-transparent peer-checked:ring-3 peer-checked:ring-white peer-focus-visible:ring-3 peer-focus-visible:ring-primary",
                gradient
              )}
            />
          </label>
        ))}
      </div>
    </fieldset>
  )
}
