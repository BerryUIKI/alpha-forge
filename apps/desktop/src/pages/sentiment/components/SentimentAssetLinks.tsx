// Instrument links for one sentiment item.
//
// A sentiment item may concern several instruments, so this is a multi-select:
// existing links render as removable chips and the selector offers the active
// assets that are not linked yet. Both directions are user actions — capture
// never writes this join table, and nothing here reads or writes a thesis.
//
// Instrument ids come back from the backend as bare UUIDs. They are resolved
// against the active-asset list for display, but a link whose asset is archived
// or missing still renders (falling back to the id) so it can be removed.

import { useState } from "react";
import { Link2, Plus, X } from "lucide-react";
import { useLocale } from "@/lib/i18n/useLocale";
import { useListActiveAssets } from "@/features/portfolio/hooks/useFinancialData";
import {
  useLinkSentimentAsset,
  useUnlinkSentimentAsset,
} from "@/features/sentiment/hooks/useSentiment";
import type { Asset } from "@/lib/desktop-api/financial";

interface SentimentAssetLinksProps {
  workspaceId: string;
  itemId: string;
  assetIds: string[];
}

/** Readable label for an asset, matching the thesis and portfolio forms. */
function assetLabel(asset: Asset): string {
  const code = asset.display_code || asset.instrument_symbol;
  if (code && asset.name) return `${code} - ${asset.name}`;
  return code || asset.name || asset.id;
}

export function SentimentAssetLinks({ workspaceId, itemId, assetIds }: SentimentAssetLinksProps) {
  const { t } = useLocale();
  const { data: assets = [], isLoading } = useListActiveAssets();
  const linkMutation = useLinkSentimentAsset(workspaceId);
  const unlinkMutation = useUnlinkSentimentAsset(workspaceId);
  const [candidateId, setCandidateId] = useState("");

  const assetsById = new Map(assets.map((asset) => [asset.id, asset]));
  const linked = new Set(assetIds);
  const candidates = assets.filter((asset) => !linked.has(asset.id));
  // While the asset list is still loading, `candidates` is empty for a reason
  // that has nothing to do with the user having linked everything — showing
  // "nothing left to link" then would be a lie that resolves a second later.
  const nothingToLink = !isLoading && candidates.length === 0;
  const busy = linkMutation.isPending || unlinkMutation.isPending;

  const handleLink = () => {
    if (!candidateId) return;
    linkMutation.mutate({ itemId, assetId: candidateId }, { onSuccess: () => setCandidateId("") });
  };

  return (
    <section aria-label={t("sentimentLinkedAssets")} className="space-y-2">
      <h3 className="text-xs font-medium uppercase tracking-wide text-muted-foreground">
        {t("sentimentLinkedAssets")}
      </h3>

      {assetIds.length === 0 ? (
        <p className="text-xs text-muted-foreground">{t("sentimentNoLinkedAssets")}</p>
      ) : (
        <ul className="flex flex-wrap gap-1">
          {assetIds.map((assetId) => {
            const asset = assetsById.get(assetId);
            return (
              <li
                key={assetId}
                className="inline-flex items-center gap-1 rounded-full bg-muted py-0.5 pl-2 pr-1 text-[11px]"
              >
                <Link2 className="h-3 w-3" aria-hidden="true" />
                <span className="font-mono">{asset ? assetLabel(asset) : assetId}</span>
                <button
                  type="button"
                  onClick={() => unlinkMutation.mutate({ itemId, assetId })}
                  disabled={busy}
                  title={t("sentimentUnlinkAsset")}
                  aria-label={t("sentimentUnlinkAsset")}
                  className="rounded-full p-0.5 hover:bg-background disabled:opacity-50"
                >
                  <X className="h-3 w-3" aria-hidden="true" />
                </button>
              </li>
            );
          })}
        </ul>
      )}

      {nothingToLink ? (
        <p className="text-xs text-muted-foreground">{t("sentimentNoAssignableAssets")}</p>
      ) : (
        <div className="flex gap-2">
          <label htmlFor={`sentiment-link-${itemId}`} className="sr-only">
            {t("sentimentLinkAsset")}
          </label>
          <select
            id={`sentiment-link-${itemId}`}
            value={candidateId}
            onChange={(event) => setCandidateId(event.target.value)}
            disabled={busy || candidates.length === 0}
            className="min-w-0 flex-1 rounded-md border border-input bg-background px-2 py-1.5 text-xs"
          >
            <option value="">{t("sentimentLinkAsset")}</option>
            {candidates.map((asset) => (
              <option key={asset.id} value={asset.id}>
                {assetLabel(asset)}
              </option>
            ))}
          </select>
          <button
            type="button"
            onClick={handleLink}
            disabled={busy || !candidateId}
            className="inline-flex items-center gap-1 rounded-md border border-input px-2 py-1.5 text-xs hover:bg-accent disabled:opacity-50"
          >
            <Plus className="h-3 w-3" aria-hidden="true" />
            {t("link")}
          </button>
        </div>
      )}

      {linkMutation.error && (
        <p role="alert" className="text-xs text-destructive">
          {t("sentimentLinkFailed")}
        </p>
      )}
      {unlinkMutation.error && (
        <p role="alert" className="text-xs text-destructive">
          {t("sentimentUnlinkFailed")}
        </p>
      )}
    </section>
  );
}
