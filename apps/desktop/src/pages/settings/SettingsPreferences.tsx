import { useEffect, useState } from "react";
import { useTheme } from "next-themes";
import { desktopApi } from "@/lib/desktop-api";
import { useLocale } from "@/lib/i18n/useLocale";
import { DEFAULT_PROFESSIONAL_TERMS, type ProfessionalTerm, useProfessionalTerms } from "@/lib/i18n/professional-terms";

const MARKET_COLORS_KEY = "app.theme.marketColors";

export function AppearanceSettings() {
  const { t } = useLocale();
  const { theme, setTheme } = useTheme();
  const [marketColors, setMarketColors] = useState("global");

  useEffect(() => {
    void desktopApi.settings.getSetting(MARKET_COLORS_KEY).then((storedMarketColors) => {
      if (storedMarketColors === "china" || storedMarketColors === "global") setMarketColors(storedMarketColors);
    }).catch(() => undefined);
  }, []);

  const updateMarketColors = (value: string) => {
    setMarketColors(value);
    document.documentElement.dataset.marketColors = value;
    void desktopApi.settings.setSetting(MARKET_COLORS_KEY, value);
  };

  return (
    <section id="appearance" className="scroll-mt-4 rounded-lg border border-border bg-card p-5">
      <h2 className="font-semibold">{t("settingsAppearance")}</h2>
      <p className="mt-1 text-sm text-muted-foreground">{t("appearanceDescription")}</p>
      <div className="mt-4 grid gap-5 sm:grid-cols-2">
        <label className="text-sm font-medium">
          {t("themeMode")}
          <select className="mt-2 w-full rounded-md border border-input bg-background px-3 py-2" value={theme} onChange={(event) => setTheme(event.target.value)}>
            <option value="system">{t("followSystem")}</option>
            <option value="light">{t("lightMode")}</option>
            <option value="dark">{t("darkMode")}</option>
          </select>
        </label>
        <label className="text-sm font-medium">
          {t("marketColorScheme")}
          <select className="mt-2 w-full rounded-md border border-input bg-background px-3 py-2" value={marketColors} onChange={(event) => updateMarketColors(event.target.value)}>
            <option value="global">{t("marketColorsGlobal")}</option>
            <option value="china">{t("marketColorsChina")}</option>
          </select>
        </label>
      </div>
      {/* The brand allows exactly one accent: brass. It is fixed rather than
          chosen, so this is a statement of the palette, not a picker. */}
      <div className="mt-5">
        <p className="text-sm font-medium">{t("accentColor")}</p>
        <div className="mt-2 flex items-center gap-2 text-xs text-muted-foreground">
          <span
            className="h-4 w-4 rounded-full bg-primary ring-1 ring-inset ring-primary-foreground/20"
            aria-hidden="true"
          />
          <span>{t("accentColorFixed")}</span>
        </div>
      </div>
    </section>
  );
}

export function ProfessionalTerminologySettings() {
  const { t } = useLocale();
  const { enabled, overrides, setEnabled, setOverride } = useProfessionalTerms();
  const terms = Object.keys(DEFAULT_PROFESSIONAL_TERMS) as ProfessionalTerm[];

  return (
    <section id="localization" className="scroll-mt-4 rounded-lg border border-border bg-card p-5">
      <h2 className="font-semibold">{t("professionalTerminology")}</h2>
      <p className="mt-1 text-sm text-muted-foreground">{t("professionalTerminologyDescription")}</p>
      <label className="mt-4 flex items-center gap-3 text-sm">
        <input type="checkbox" checked={enabled} onChange={(event) => void setEnabled(event.target.checked)} />
        {t("enableProfessionalTerminology")}
      </label>
      <details className="mt-4 rounded-lg border border-border p-3">
        <summary className="cursor-pointer text-sm font-medium">{t("editTerminology")}</summary>
        <div className="mt-3 grid gap-3 sm:grid-cols-2">
          {terms.map((term) => (
            <label key={term} className="text-xs font-medium text-muted-foreground">
              {term}
              <input
                defaultValue={overrides[term] ?? DEFAULT_PROFESSIONAL_TERMS[term]}
                onBlur={(event) => void setOverride(term, event.target.value)}
                className="mt-1 w-full rounded-md border border-input bg-background px-3 py-2 text-sm text-foreground"
              />
            </label>
          ))}
        </div>
      </details>
    </section>
  );
}

export function ApiUsageSettings() {
  const { t } = useLocale();
  return (
    <section id="usage" className="scroll-mt-4 rounded-lg border border-border bg-card p-5">
      <h2 className="font-semibold">{t("apiUsage")}</h2>
      <p className="mt-1 text-sm text-muted-foreground">{t("apiUsageNotCollecting")}</p>
    </section>
  );
}
