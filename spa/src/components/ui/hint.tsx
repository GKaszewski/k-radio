import { Tooltip as TooltipPrimitive } from "@base-ui/react/tooltip"
import type { ReactElement } from "react"
import { Tooltip, TooltipContent } from "@/components/ui/tooltip"

interface HintProps {
  text: string
  children: ReactElement
}

export function Hint({ text, children }: HintProps) {
  return (
    <Tooltip>
      <TooltipPrimitive.Trigger render={children} />
      <TooltipContent>{text}</TooltipContent>
    </Tooltip>
  )
}
