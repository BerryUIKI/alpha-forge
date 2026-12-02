// News feed settings: the RSS/Atom sources used by sentiment capture.
//
// Feeds are validated server-side (HTTPS only, public host, cap, no
// duplicates); this component renders exactly what the backend stored rather
// than trusting its own input.

import { useEffect, useState } from "react";
import { Plus, Rss, Trash2 } from "lucide-react";
import { desktopApi } from "@/lib/desktop-api";
import { useLocale } from "@/lib/i18n/useLocale";

export function NewsFeedSettings() {
  const { t } = useLocale();
  const [feeds, setFeeds] = useState<string[]>([]);
  const [draft, setDraft] = useState("");
  const [isLoading, setIsLoading] = useState(true);
  const [isSaving, setIsSaving] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [provider, setProvider] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    void Promise.all([
      desktopApi.sentiment.listNewsFeeds(),
      desktopApi.sentiment.getNewsProviderStatus(),
    ])
      .then(([stored, activeProvider]) => {
        if (cancelled) return;
        setFeeds(stored);
        setProvider(activeProvider);
      })
      .catch(() => {
        if (!cancelled) setError(t("newsFeedsLoadFailed"));
      })
      .finally(() => {
        if (!cancelled) setIsLoading(false);
      });
    return () => {
      cancelled = true;
    };
    // `t` is stable for a given locale; re-running on locale change is harmless.
  }, [t]);

  const persist = async (next: string[]) => {
    setIsSaving(true);
    setError(null);
    setMessage(null);
    try {
      const saved = await desktopApi.sentiment.saveNewsFeeds(next);
      setFeeds(saved);
      setProvider(await desktopApi.sentiment.getNewsProviderStatus());
      setMessage(t("newsFeedsSaved"));
    } catch {
      setError(t("newsFeedsInvalid"));
    } finally {
      setIsSaving(false);
    }
  };

  const addFeed = () => {
    const value = draft.trim();
    if (!value) return;
    void persist([...feeds, value]).then(() => setDraft(""));
  };

  const removeFeed = (feed: string) => {
    void persist(feeds.filter((existing) => existing !== feed));
  };

  return (
    <section id="news-feeds" className="scroll-mt-4 rounded-lg border border-border bg-card p-5">
      <div className="mb-3 flex items-center gap-2">
        <Rss className="h-4 w-4 text-primary" aria-hidden="true" />
        <h2 className="text-sm font-semibold">{t("newsFeedsTitle")}</h2>
      </div>
      <p className="mb-4 text-xs text-muted-foreground">{t("newsFeedsDescription")}</p>

      {isLoading ? (
        <p className="text-xs text-muted-foreground" role="status">
          {t("loading")}
        </p>
      ) : (
        <>
          {provider && (
            <p className="mb-3 inline-flex rounded border border-border bg-muted/40 px-2 py-1 text-[11px]">
              {t("newsFeedsActiveSource")}: <span className="ml-1 font-mono font-semibold">{provider}</span>
            </p>
          )}

          {feeds.length === 0 ? (
            <p className="mb-3 rounded border border-dashed p-3 text-xs text-muted-foreground">
              {t("newsFeedsEmpty")}
            </p>
          ) : (
            <ul className="mb-3 space-y-1">
              {feeds.map((feed) => (
                <li
                  key={feed}
                  className="flex items-center justify-between gap-2 rounded border bg-muted/30 px-2 py-1 text-xs"
                >
                  <span className="truncate font-mono">{feed}</span>
                  <button
                    type="button"
                    onClick={() => removeFeed(feed)}
                    disabled={isSaving}
                    aria-label={`${t("newsFeedsRemove")}: ${feed}`}
                    className="shrink-0 rounded p-1 hover:bg-destructive/10 disabled:opacity-50"
                  >
                    <Trash2 className="h-3 w-3" aria-hidden="true" />
                  </button>
                </li>
              ))}
            </ul>
          )}

          <div className="flex flex-wrap gap-2">
            <input
              type="url"
              value={draft}
              onChange={(event) => setDraft(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter") addFeed();
              }}
              placeholder="https://example.com/feed.xml"
              aria-label={t("newsFeedsAddPlaceholder")}
              className="min-w-0 flex-1 rounded-md border border-input bg-background px-3 py-2 text-xs"
            />
            <button
              type="button"
              onClick={addFeed}
              disabled={!draft.trim() || isSaving}
              className="inline-flex items-center gap-1 rounded-md bg-primary px-3 py-2 text-xs font-medium text-primary-foreground disabled:opacity-50"
            >
              <Plus className="h-3 w-3" aria-hidden="true" />
              {t("newsFeedsAdd")}
            </button>
          </div>

          {message && (
            <p role="status" className="mt-2 text-xs text-emerald-600 dark:text-emerald-400">
              {message}
            </p>
          )}
          {error && (
            <p role="alert" className="mt-2 text-xs text-destructive">
              {error}
            </p>
          )}
        </>
      )}
    </section>
  );
}
