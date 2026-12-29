import { MonthField } from "./month-field"
import { NumberField } from "./number-field"
import type { Rules } from "@/api/schema"
import { Field, FieldDescription, FieldLabel } from "@/components/ui/field"
import { Label } from "@/components/ui/label"
import { Switch } from "@/components/ui/switch"

const LOWEST_POSITION = 100

interface ChartFieldsProps {
  rules: Rules
  onChange: (change: Partial<Rules>) => void
}

export function ChartFields({ rules, onChange }: ChartFieldsProps) {
  const isOn = rules.chartPeak !== null

  return (
    <div className="flex flex-col gap-4">
      <div className="flex items-center justify-between gap-6">
        <Label htmlFor="uses-chart">Only Billboard Hot 100 hits</Label>
        <Switch
          id="uses-chart"
          checked={isOn}
          onCheckedChange={(checked) =>
            onChange({
              chartPeak: checked ? LOWEST_POSITION : null,
              chartFrom: null,
              chartTo: null,
            })
          }
        />
      </div>
      {isOn && (
        <>
          <Field>
            <FieldLabel htmlFor="chart-from">In the charts from</FieldLabel>
            <div className="flex flex-wrap items-center gap-3">
              <MonthField
                id="chart-from"
                label="In the charts from"
                defaultMonth="01"
                value={rules.chartFrom}
                onChange={(chartFrom) => onChange({ chartFrom })}
              />
              to
              <MonthField
                id="chart-to"
                label="In the charts to"
                defaultMonth="12"
                value={rules.chartTo}
                onChange={(chartTo) => onChange({ chartTo })}
              />
            </div>
            <FieldDescription>
              June 1998 to August 1998 plays the hits of that summer. Leave the
              years empty for hits of any time.
            </FieldDescription>
          </Field>
          <Field>
            <FieldLabel htmlFor="chart-peak">
              Reached at least number
            </FieldLabel>
            <NumberField
              id="chart-peak"
              label="Reached at least number"
              placeholder={String(LOWEST_POSITION)}
              max={LOWEST_POSITION}
              value={rules.chartPeak}
              onChange={(peak) =>
                onChange({
                  chartPeak: Math.ceil(peak ?? 0) || LOWEST_POSITION,
                })
              }
            />
          </Field>
        </>
      )}
    </div>
  )
}
