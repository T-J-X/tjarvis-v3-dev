"use client";

import * as React from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { Toaster } from "@/components/ui/sonner";
import { TooltipProvider } from "@/components/ui/tooltip";
import { ApiHealthProvider } from "@/components/shared/api-health-provider";

export function AppProviders({ children }: { children: React.ReactNode }) {
  const [queryClient] = React.useState(
    () =>
      new QueryClient({
        defaultOptions: {
          queries: {
            refetchOnWindowFocus: false,
            retry: 1,
            staleTime: 20_000,
          },
        },
      })
  );

  return (
    <QueryClientProvider client={queryClient}>
      <ApiHealthProvider>
        <TooltipProvider delayDuration={250}>
          {children}
          <Toaster position="top-center" duration={3200} />
        </TooltipProvider>
      </ApiHealthProvider>
    </QueryClientProvider>
  );
}
