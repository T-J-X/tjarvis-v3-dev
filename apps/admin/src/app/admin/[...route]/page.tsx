import { ControlMapShell } from "@/components/control-map-shell";

type AdminRoutePageProps = {
  params: Promise<{
    route?: string[];
  }>;
};

export default async function AdminRoutePage({ params }: AdminRoutePageProps) {
  const { route = [] } = await params;

  return <ControlMapShell route={route.join("/")} />;
}
