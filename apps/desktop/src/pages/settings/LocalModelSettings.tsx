// Local sentiment model status, shown in Settings.
//
// The point of this panel is disclosure, not configuration: a user should be
// able to see whether their news text is being scored on this machine or sent
// to a provider. Everything shown here is read from the backend; the component
// makes no guess about readiness.

import { useEffect, useState } from "react";
import { Cpu, HardDrive, ShieldCheck } from "lucide-react";
import { desktopApi } from "@/lib/desktop-api";
import { useLocale } from "@/lib/i18n/useLocale";
import type { LocalModelStatus } from "@/lib/desktop-api/sentiment";

export function LocalModelSettings() {
  const { t } = useLocale();
  const [status, setStatus] = useState<LocalModelStatus | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    void desktopApi.sentiment
      .getLocalModelStatus()
      .then((value) => {
        if (!cancelled) setStatus(value);
      })
      .catch(() => {
        if (!cancelled) setError(t("localModelLoadFailed"));
      })
      .finally(() => {
        if (!cancelled) setIsLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [t]);

  const ready = Boolean(status?.workerAvailable && status.installedLanguages.length > 0);

  return (
    <section id="local-model" className="scroll-mt-4 rounded-lg border border-border bg-card p-5">
      <div className="mb-3 flex items-center gap-2">
        <Cpu className="h-4 w-4 text-primary" aria-hidden="true" />
        <h2 className="text-sm font-semibold">{t("localModelTitle")}</h2>
      </div>
      <p className="mb-4 text-xs text-muted-foreground">{t("localModelDescription")}</p>

      {isLoading ? (
        <p className="text-xs text-muted-foreground" role="status">
          {t("loading")}
        </p>
      ) : error ? (
        <p role="alert" className="text-xs text-destructive">
          {error}
        </p>
      ) : status ? (
        <div className="space-y-3">
          <p
            role="status"
            className={`inline-flex items-center gap-1.5 rounded px-2 py-1 text-[11px] font-medium ${
              ready
                ? "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400"
                : "bg-amber-500/10 text-amber-600 dark:text-amber-400"
            }`}
          >
            <ShieldCheck className="h-3 w-3" aria-hidden="true" />
            {ready ? t("localModelReady") : t("localModelUnavailable")}
          </p>

          {status.installedLanguages.length > 0 ? (
            <p className="text-xs">
              {t("localModelInstalled")}:{" "}
              <span className="font-mono">{status.installedLanguages.join(", ")}</span>
            </p>
          ) : (
            <p className="text-xs text-muted-foreground">{t("localModelNoneInstalled")}</p>
          )}

          {status.missingLanguages.length > 0 && (
            <p className="text-xs text-muted-foreground">
              {t("localModelMissing")}:{" "}
              <span className="font-mono">{status.missingLanguages.join(", ")}</span>
            </p>
          )}

          {!status.workerAvailable && (
            <p className="text-xs text-destructive">{t("localModelNoWorker")}</p>
          )}

          <details className="text-xs">
            <summary className="cursor-pointer text-muted-foreground">
              <span className="inline-flex items-center gap-1">
                <HardDrive className="h-3 w-3" aria-hidden="true" />
                {t("localModelLocation")}
              </span>
            </summary>
            <p className="mt-1 break-all rounded bg-muted/40 px-2 py-1 font-mono text-[11px]">
              {status.modelsDir}
            </p>
          </details>

          <p className="border-t pt-2 text-[11px] text-muted-foreground">
            {t("localModelDisclosure")}
          </p>
        </div>
      ) : null}
    </section>
  );
}
