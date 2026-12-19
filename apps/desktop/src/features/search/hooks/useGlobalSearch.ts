import { useState, useEffect } from "react";
import { useQuery } from "@tanstack/react-query";
import type { SearchSectionId } from "@/lib/desktop-api/research";
export type { SearchSectionId } from "@/lib/desktop-api/research";
import { desktopApi } from "@/lib/desktop-api";
import { useActiveWorkspaceId } from "@/features/workspace/hooks/useActiveWorkspace.context";

/** A single searchable entity with its navigation target. */
export interface SearchEntry {
  section: SearchSectionId;
  id: string;
  title: string;
  subtitle: string | null;
  to: string;
}

/** A section of grouped search results. */
export interface SearchSection {
  id: SearchSectionId;
  entries: SearchEntry[];
}

function target(
  section: SearchSectionId,
  workspace: string,
  id: string,
  title: string,
  subtitle: string | null,
) {
  const project = "/research?workspace=" + encodeURIComponent(workspace) + "&project=";
  const key = encodeURIComponent(id);
  switch (section) {
    case "projects":
      return project + key;
    case "documents":
      return project + encodeURIComponent(subtitle ?? "") + "&document=" + key;
    case "reports":
      return project + encodeURIComponent(subtitle ?? "") + "&report=" + key;
    case "theses":
      return "/theses?thesis=" + key;
    case "knowledge":
      return "/knowledge?entity=" + key;
    case "artifacts":
      return "/artifact/" + key + "/" + encodeURIComponent(title);
  }
}

export function useGlobalSearch(query: string, enabled = true) {
  const workspaceId = useActiveWorkspaceId();
  const needle = query.trim();
  const [settled, setSettled] = useState(needle);
  useEffect(() => {
    const timer = setTimeout(() => setSettled(needle), 150);
    return () => clearTimeout(timer);
  }, [needle]);
  const active = enabled && Boolean(workspaceId && needle);
  const result = useQuery({
    queryKey: ["workspaceSearch", workspaceId, settled],
    queryFn: () => desktopApi.research.searchWorkspace(workspaceId, settled),
    enabled: active && needle === settled,
    gcTime: 30000,
    staleTime: 0,
    retry: false,
  });
  const data = active && needle === settled ? result.data : undefined;
  const sections: SearchSection[] = [];
  let totalMatches = 0;
  for (const { section, id, title, subtitle, matches } of data?.hits ?? []) {
    let group = sections.find((s) => s.id === section);
    if (!group) {
      group = { id: section, entries: [] };
      sections.push(group);
      totalMatches += matches;
    }
    group.entries.push({
      section,
      id,
      title,
      subtitle,
      to: target(section, workspaceId, id, title, subtitle),
    });
  }
  const total = data?.hits.length ?? 0;
  const failedSources = data?.failed ?? [];
  return {
    workspaceId,
    isLoading: active && (needle !== settled || result.isLoading),
    sections,
    total,
    totalMatches,
    truncated: totalMatches > total,
    hasError: active && (result.isError || failedSources.length > 0),
    failedSources,
    refetch: result.refetch,
  };
}
