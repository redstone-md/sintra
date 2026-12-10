import { useState } from "react"

import { Input } from "@/components/ui/input"

type BoundedNumberInputProps = {
  id: string
  value: number | null
  min: number
  max: number
  /** Empty input means `null`; otherwise only whole numbers within the range are passed on. */
  nullable?: boolean
  onChange: (value: number | null) => void
}

/** A number field that keeps what is being typed and passes on only valid values. */
export function BoundedNumberInput({ id, value, min, max, nullable = false, onChange }: BoundedNumberInputProps) {
  const shown = value === null ? "" : String(value)
  const [text, setText] = useState(shown)
  // A new value from outside, such as Discard, replaces what was typed.
  const [seen, setSeen] = useState(value)
  if (seen !== value) {
    setSeen(value)
    setText(shown)
  }
  return (
    <Input
      id={id}
      type="number"
      min={min}
      max={max}
      className="w-full sm:w-40"
      value={text}
      onChange={(e) => {
        const raw = e.target.value.trim()
        setText(raw)
        const n = Math.round(Number(raw))
        if (raw === "" && nullable) onChange(null)
        else if (raw !== "" && n >= min && n <= max) onChange(n)
      }}
      onBlur={() => setText(shown)}
    />
  )
}
