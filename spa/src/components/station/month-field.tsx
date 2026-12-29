import { useState } from "react"
import { NumberField } from "./number-field"

const MONTHS = Array.from({ length: 12 }, (_, month) => ({
  number: String(month + 1).padStart(2, "0"),
  name: new Date(2000, month).toLocaleString("en", { month: "long" }),
}))

interface MonthFieldProps {
  id: string
  label: string
  value: string | null
  defaultMonth: string
  onChange: (value: string | null) => void
}

export function MonthField(props: MonthFieldProps) {
  const { id, label, value, defaultMonth, onChange } = props
  const [knownYear, knownMonth] = value ? value.split("-") : ["", defaultMonth]
  const [year, setYear] = useState(knownYear ? Number(knownYear) : null)
  const [month, setMonth] = useState(knownMonth)

  const change = (nextYear: number | null, nextMonth: string) => {
    setYear(nextYear)
    setMonth(nextMonth)
    onChange(nextYear === null ? null : `${nextYear}-${nextMonth}`)
  }

  return (
    <div className="flex items-center gap-2">
      <select
        aria-label={`${label}, month`}
        value={month}
        onChange={(event) => change(year, event.target.value)}
        className="h-8 rounded-lg border border-input bg-input/30 px-2 text-sm outline-none focus-visible:ring-3 focus-visible:ring-ring [&>option]:bg-black"
      >
        {MONTHS.map(({ number, name }) => (
          <option key={number} value={number}>
            {name}
          </option>
        ))}
      </select>
      <NumberField
        id={id}
        label={`${label}, year`}
        placeholder="Any"
        max={9999}
        value={year}
        onChange={(next) => change(next && Math.trunc(next), month)}
      />
    </div>
  )
}
