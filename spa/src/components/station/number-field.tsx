import { useState } from "react"
import { Input } from "@/components/ui/input"

interface NumberFieldProps {
  id: string
  label: string
  value: number | null
  placeholder?: string
  max: number
  onChange: (value: number | null) => void
}

export function NumberField(props: NumberFieldProps) {
  const { id, label, value, placeholder, max, onChange } = props
  const [text, setText] = useState(value === null ? "" : String(value))

  return (
    <Input
      id={id}
      aria-label={label}
      type="number"
      inputMode="decimal"
      min={0}
      max={max}
      step="any"
      placeholder={placeholder}
      value={text}
      className="w-24"
      onChange={(event) => {
        setText(event.target.value)
        const number = event.target.valueAsNumber
        onChange(
          Number.isNaN(number) ? null : Math.min(max, Math.max(0, number))
        )
      }}
    />
  )
}
