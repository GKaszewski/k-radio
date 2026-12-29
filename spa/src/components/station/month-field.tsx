import { useTranslation } from "react-i18next"
import { NativeSelect } from "@/components/ui/native-select"
import { useState } from "react"
import { NumberField } from "./number-field"

const MONTHS = Array.from({ length: 12 }, (_, month) => month)

const numberOf = (month: number) => String(month + 1).padStart(2, "0")

const nameOf = (month: number, language: string) =>
  new Date(2000, month).toLocaleString(language, { month: "long" })

interface MonthFieldProps {
  id: string
  label: string
  value: string | null
  defaultMonth: string
  onChange: (value: string | null) => void
}

export function MonthField(props: MonthFieldProps) {
  const { id, label, value, defaultMonth, onChange } = props
  const { t, i18n } = useTranslation()
  const [knownYear, knownMonth] = value ? value.split("-") : ["", defaultMonth]
  const [year, setYear] = useState(knownYear ? Number(knownYear) : null)
  const [month, setMonth] = useState(knownMonth)

  const change = (nextYear: number | null, nextMonth: string) => {
    setYear(nextYear)
    setMonth(nextMonth)
    onChange(nextYear === null ? null : `${nextYear}-${nextMonth}`)
  }

  return (
    <div className="flex min-w-0 items-center gap-2">
      <NativeSelect
        className="min-w-0"
        aria-label={t("chart.month", { label })}
        value={month}
        onChange={(event) => change(year, event.target.value)}
      >
        {MONTHS.map((index) => (
          <option key={index} value={numberOf(index)}>
            {nameOf(index, i18n.language)}
          </option>
        ))}
      </NativeSelect>
      <NumberField
        id={id}
        label={t("chart.year", { label })}
        placeholder={t("common.any")}
        max={9999}
        value={year}
        onChange={(next) => change(next && Math.trunc(next), month)}
      />
    </div>
  )
}
