import * as React from "react"
import { Slot } from "radix-ui"

import { cn } from "@/lib/utils"

export type RadiantButtonTone = "primary" | "secondary" | "discord" | "none"

type RadiantButtonProps = React.ComponentProps<"button"> & {
  asChild?: boolean
  tone?: RadiantButtonTone
}

function RadiantButton({
  asChild = false,
  tone = "primary",
  className,
  ...props
}: RadiantButtonProps) {
  const Comp = asChild ? Slot.Root : "button"

  return (
    <Comp
      data-radiant-button={tone}
      className={cn("radiant-button", className)}
      {...props}
    />
  )
}

export { RadiantButton }
