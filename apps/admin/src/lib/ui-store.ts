import { create } from "zustand";

type UiState = {
  activeRoute: string;
  drawerOpen: boolean;
  setActiveRoute: (route: string) => void;
  setDrawerOpen: (open: boolean) => void;
};

export const useUiStore = create<UiState>((set) => ({
  activeRoute: "home",
  drawerOpen: false,
  setActiveRoute: (activeRoute) => set({ activeRoute }),
  setDrawerOpen: (drawerOpen) => set({ drawerOpen }),
}));
