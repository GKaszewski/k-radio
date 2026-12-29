import { useTranslation } from "react-i18next"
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
  const { t } = useTranslation()
  const isOn = rules.chartPeak !== null

  return (
    <div className="flex flex-col gap-4">
      <div className="flex items-center justify-between gap-6">
        <Label htmlFor="uses-chart">{t("chart.only")}</Label>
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
            <FieldLabel htmlFor="chart-from">{t("chart.from")}</FieldLabel>
            <div className="flex flex-wrap items-center gap-3">
              <MonthField
                id="chart-from"
                label={t("chart.from")}
                defaultMonth="01"
                value={rules.chartFrom}
                onChange={(chartFrom) => onChange({ chartFrom })}
              />
              <div className="flex min-w-0 items-center gap-3">
                {t("common.to")}
                <MonthField
                  id="chart-to"
                  label={t("chart.to")}
                  defaultMonth="12"
                  value={rules.chartTo}
                  onChange={(chartTo) => onChange({ chartTo })}
                />
              </div>
            </div>
            <FieldDescription>{t("chart.hint")}</FieldDescription>
          </Field>
          <Field>
            <FieldLabel htmlFor="chart-peak">{t("chart.peak")}</FieldLabel>
            <NumberField
              id="chart-peak"
              label={t("chart.peak")}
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
