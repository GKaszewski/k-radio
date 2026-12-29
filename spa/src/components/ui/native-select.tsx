import type { ComponentProps } from "react"
import { cn } from "@/lib/utils"

export function NativeSelect({
  className,
  ...props
}: ComponentProps<"select">) {
  return (
    <select
      data-slot="native-select"
      className={cn(
        "h-8 rounded-lg border border-input bg-input/30 px-2 text-sm outline-none focus-visible:ring-3 focus-visible:ring-ring [&>option]:bg-black",
        className
      )}
      {...props}
    />
  )
}
