// Local sentiment model status and installation, shown in Settings.
//
// Two jobs, in that order: disclosure first (is my text scored on this
// machine?), then the single action that makes on-device scoring possible —
// fetching the model. Everything shown here is read from the backend; the
// component makes no guess about readiness.
//
// The install button exists only for a language the backend reports as
// installable. The Chinese checkpoint publishes no ONNX graph, so offering the
// same button there would promise something that cannot happen; that language
// keeps its explanatory text instead.

import { useCallback, useEffect, useState } from "react";
import { Cpu, Download, HardDrive, Loader2, ShieldCheck } from "lucide-react";
import { desktopApi } from "@/lib/desktop-api";
import { useLocale } from "@/lib/i18n/useLocale";
import { formatMessage } from "@/lib/i18n/locale";
import type { LocalModelStatus } from "@/lib/desktop-api/sentiment";

export function LocalModelSettings() {
  const { t } = useLocale();
  const [status, setStatus] = useState<LocalModelStatus | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  // The language currently being installed, so the pending state names which
  // download is running rather than disabling every button anonymously.
  const [installing, setInstalling] = useState<string | null>(null);
  const [installed, setInstalled] = useState<string | null>(null);
  const [installError, setInstallError] = useState<string | null>(null);

  const load = useCallback(
    (isActive: () => boolean) => {
      void desktopApi.sentiment
        .getLocalModelStatus()
        .then((value) => {
          if (isActive()) setStatus(value);
        })
        .catch(() => {
          if (isActive()) setError(t("localModelLoadFailed"));
        })
        .finally(() => {
          if (isActive()) setIsLoading(false);
        });
    },
    [t],
  );

  useEffect(() => {
    let cancelled = false;
    load(() => !cancelled);
    return () => {
      cancelled = true;
    };
  }, [load]);

  const install = async (language: string) => {
    setInstalling(language);
    setInstallError(null);
    setInstalled(null);
    try {
      const report = await desktopApi.sentiment.installLocalModel(language);
      setInstalled(language);
      setStatus((current) => {
        if (!current) return current;
        // Reflect the result without waiting for a refetch: the report is the
        // backend's own answer about what is now on disk.
        const isNowInstalled = report.alreadyPresent.length + report.downloaded.length > 0;
        if (!isNowInstalled) return current;
        return {
          ...current,
          installedLanguages: current.installedLanguages.includes(language)
            ? current.installedLanguages
            : [...current.installedLanguages, language],
          missingLanguages: current.missingLanguages.filter((item) => item !== language),
          installableLanguages: current.installableLanguages.filter((item) => item !== language),
        };
      });
    } catch (cause) {
      // The backend distinguishes "cannot be downloaded" from a transport
      // failure, and that distinction is the difference between "try again" and
      // "this will never work here". Show its message when it has one.
      setInstallError(describeInstallFailure(cause, t("localModelInstallFailed")));
    } finally {
      setInstalling(null);
    }
  };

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

          {status.installableLanguages.length > 0 && (
            <div className="flex flex-wrap items-center gap-2">
              {status.installableLanguages.map((language) => {
                const isPending = installing === language;
                return (
                  <button
                    key={language}
                    type="button"
                    onClick={() => void install(language)}
                    disabled={installing !== null}
                    className="inline-flex items-center gap-1.5 rounded-md bg-primary px-3 py-1.5 text-xs font-medium text-primary-foreground disabled:opacity-50"
                  >
                    {isPending ? (
                      <Loader2 className="h-3 w-3 animate-spin" aria-hidden="true" />
                    ) : (
                      <Download className="h-3 w-3" aria-hidden="true" />
                    )}
                    {isPending
                      ? formatMessage(t("localModelInstalling"), { language })
                      : formatMessage(t("localModelInstall"), { language })}
                  </button>
                );
              })}
            </div>
          )}

          {installing !== null && (
            <p role="status" className="text-[11px] text-muted-foreground">
              {t("localModelDownloadHint")}
            </p>
          )}

          {installed !== null && installError === null && (
            <p role="status" className="text-xs text-emerald-600 dark:text-emerald-400">
              {formatMessage(t("localModelInstallSuccess"), { language: installed })}
            </p>
          )}

          {installError !== null && (
            <p role="alert" className="text-xs text-destructive">
              {installError}
            </p>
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

/**
 * Turns an install failure into something a user can act on.
 *
 * The backend already writes the useful sentence for the one failure that is
 * not transient (the model has no published ONNX graph). Replacing it with a
 * generic "install failed" would send the user to retry something that cannot
 * succeed, so its message is preferred; only a failure with nothing to say
 * falls back to the caller's copy.
 */
function describeInstallFailure(cause: unknown, fallback: string): string {
  if (typeof cause === "string" && cause.trim()) return cause;
  if (cause && typeof cause === "object" && "message" in cause) {
    const message = (cause as { message: unknown }).message;
    if (typeof message === "string" && message.trim()) return message;
  }
  if (cause instanceof Error && cause.message.trim()) return cause.message;
  return fallback;
}
