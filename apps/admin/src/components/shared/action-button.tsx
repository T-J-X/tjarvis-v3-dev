"use client";

import { forwardRef, useState } from "react";
import { Loader2Icon } from "lucide-react";
import { Button, type ButtonProps } from "@/components/ui/button";
import { ToastBridge } from "@/components/shared/toast-bridge";
import { cn } from "@/lib/utils";

export interface ActionButtonProps extends Omit<ButtonProps, "onClick"> {
  onClick?: (event: React.MouseEvent<HTMLButtonElement, MouseEvent>) => void | Promise<void>;
  successMessage?: string;
  errorMessage?: string;
  disableOnLoading?: boolean;
}

export const ActionButton = forwardRef<HTMLButtonElement, ActionButtonProps>(
  (
    {
      children,
      onClick,
      disabled,
      successMessage,
      errorMessage = "An error occurred",
      disableOnLoading = true,
      className,
      ...props
    },
    ref
  ) => {
    const [isLoading, setIsLoading] = useState(false);

    const handleClick = async (event: React.MouseEvent<HTMLButtonElement, MouseEvent>) => {
      if (!onClick) return;

      const result = onClick(event);

      if (result instanceof Promise) {
        setIsLoading(true);
        try {
          await result;
          if (successMessage) {
            ToastBridge.success(successMessage);
          }
        } catch (error) {
          console.error(error);
          ToastBridge.error(errorMessage, {
            description: error instanceof Error ? error.message : "Unknown error",
          });
        } finally {
          setIsLoading(false);
        }
      }
    };

    const isEffectivelyDisabled = disabled || (disableOnLoading && isLoading);

    return (
      <Button
        ref={ref}
        disabled={isEffectivelyDisabled}
        onClick={handleClick}
        className={cn("relative", className)}
        {...props}
      >
        <span className={cn("inline-flex items-center gap-2", isLoading && "text-transparent")}>
          {children}
        </span>
        {isLoading && (
          <span className="absolute left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2 flex items-center justify-center">
            <Loader2Icon className="h-4 w-4 animate-spin text-current" />
          </span>
        )}
      </Button>
    );
  }
);
ActionButton.displayName = "ActionButton";
