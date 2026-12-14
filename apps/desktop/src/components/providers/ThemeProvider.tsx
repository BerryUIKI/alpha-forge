// Theme provider for managing light/dark mode.

import { ThemeProvider as NextThemesProvider } from "next-themes";
import { useEffect, type ReactNode } from "react";
import { desktopApi } from "@/lib/desktop-api";

/**
 * Restores the market gain/loss convention. The interface has exactly one
 * accent (brass, from the brand tokens), so the retired `app.theme.accent`
 * setting is intentionally not read: a stored value can no longer repaint the
 * product into a second brand colour.
 */
function VisualPreferencesBootstrap() {
  useEffect(() => {
    void desktopApi.settings
      .getSetting("app.theme.marketColors")
      .then((marketColors) => {
        if (marketColors) document.documentElement.dataset.marketColors = marketColors;
      })
      .catch(() => undefined);
  }, []);
  return null;
}

interface ThemeProviderProps {
  children: ReactNode;
}

export function ThemeProvider({ children }: ThemeProviderProps) {
  return (
    <NextThemesProvider
      attribute="class"
      defaultTheme="system"
      enableSystem
      disableTransitionOnChange
    >
      <VisualPreferencesBootstrap />
      {children}
    </NextThemesProvider>
  );
}
