import { createBrowserRouter } from "react-router-dom";
import { MainLayout } from "@/components/layout/MainLayout";
import { SettingsLayout } from "@/components/layout/SettingsLayout";
import { FeatureErrorBoundary } from "@/components/common/FeatureErrorBoundary";
import { TodayPage } from "@/pages/today/TodayPage";
import { ResearchPage } from "@/pages/research/ResearchPage";
import { ThesesPage } from "@/pages/theses/ThesesPage";
import { SentimentPage } from "@/pages/sentiment/SentimentPage";
import { JournalPage } from "@/pages/journal/JournalPage";
import { KnowledgePage } from "@/pages/knowledge/KnowledgePage";
import { ArtifactsPage } from "@/pages/artifacts/ArtifactsPage";
import { lazy, Suspense, type ReactNode } from "react";

const PortfolioPage = lazy(() =>
  import("@/pages/portfolio/PortfolioPage").then((m) => ({ default: m.PortfolioPage })),
);
const SettingsPage = lazy(() =>
  import("@/pages/settings/SettingsPage").then((m) => ({ default: m.SettingsPage })),
);
const OptionsPage = lazy(() =>
  import("@/pages/options/OptionsPage").then((m) => ({ default: m.OptionsPage })),
);
const QuotesPage = lazy(() =>
  import("@/pages/quotes/QuotesPage").then((m) => ({ default: m.QuotesPage })),
);
const ArtifactWindowPage = lazy(() =>
  import("@/pages/artifacts/ArtifactWindowPage").then((m) => ({ default: m.ArtifactWindowPage })),
);

function withFeatureBoundary(feature: string, element: ReactNode) {
  return (
    <FeatureErrorBoundary feature={feature}>
      <Suspense fallback={<div role="status" className="h-24 animate-pulse bg-muted" />}>
        {element}
      </Suspense>
    </FeatureErrorBoundary>
  );
}

const artifactWindowRoute = {
  path: "/artifact/:artifactId/:artifactType",
  element: withFeatureBoundary("artifacts", <ArtifactWindowPage />),
};

export const routes = [
  // Artifact windows are intentionally isolated from the main application layout.
  artifactWindowRoute,
  {
    path: "/settings",
    element: <SettingsLayout />,
    children: [{ index: true, element: withFeatureBoundary("settings", <SettingsPage />) }],
  },
  {
    path: "/",
    element: <MainLayout />,
    children: [
      { index: true, element: withFeatureBoundary("today", <TodayPage />) },
      { path: "today", element: withFeatureBoundary("today", <TodayPage />) },
      { path: "research", element: withFeatureBoundary("research", <ResearchPage />) },
      { path: "sentiment", element: withFeatureBoundary("sentiment", <SentimentPage />) },
      { path: "theses", element: withFeatureBoundary("thesis", <ThesesPage />) },
      { path: "journal", element: withFeatureBoundary("journal", <JournalPage />) },
      { path: "portfolio", element: withFeatureBoundary("portfolio", <PortfolioPage />) },
      { path: "knowledge", element: withFeatureBoundary("knowledge", <KnowledgePage />) },
      { path: "artifacts", element: withFeatureBoundary("artifacts", <ArtifactsPage />) },
      { path: "options", element: withFeatureBoundary("options", <OptionsPage />) },
      { path: "quotes", element: withFeatureBoundary("quotes", <QuotesPage />) },
    ],
  },
];

export const router = createBrowserRouter(routes);
