"use client";

import Link from "next/link";
import { Component } from "react";

import { Button } from "@/components/ui/button";

type ErrorBoundaryProps = {
  children: React.ReactNode;
  fallbackRoute?: string;
  currentRoute?: string;
};

type ErrorBoundaryState = {
  hasError: boolean;
};

export class PageRenderBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  override state: ErrorBoundaryState = {
    hasError: false,
  };

  static getDerivedStateFromError(): ErrorBoundaryState {
    return { hasError: true };
  }

  override componentDidCatch(error: Error, info: React.ErrorInfo) {
    console.error("Admin page render failed", { error, info });
  }

  override render() {
    if (!this.state.hasError) {
      return this.props.children;
    }

    const fallbackRoute = this.props.fallbackRoute ?? "/admin";

    return (
      <section className="rounded-lg border border-destructive/50 bg-destructive/5 p-6">
        <h2 className="mb-2 text-lg font-semibold">Could not render this studio right now</h2>
        <p className="mb-4 text-sm text-muted-foreground">
          A runtime issue occurred while loading this screen. This is usually caused by a malformed Rust payload for one
          item; the sidebar still works while you recover.
        </p>
        <div className="flex flex-wrap gap-2">
          <Button size="sm" variant="outline" onClick={() => window.location.reload()}>
            Retry
          </Button>
          <Button asChild size="sm" variant="outline">
            <Link href={fallbackRoute}>Go to overview</Link>
          </Button>
          {this.props.currentRoute ? (
            <Button asChild size="sm" variant="outline">
              <Link href={this.props.currentRoute}>Retry route</Link>
            </Button>
          ) : null}
        </div>
      </section>
    );
  }
}
