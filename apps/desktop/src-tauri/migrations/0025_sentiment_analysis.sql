-- Migration 0025: Sentiment / narrative analysis storage.
--
-- Three tables:
--   sentiment_items       one captured piece of external narrative (news, filing, URL, note)
--   sentiment_scores      one score per item per engine, so the same item can carry both an
--                         LLM score and a local-model score and be re-scored later
--   sentiment_item_assets an item may concern several instruments
--
-- De-duplication is enforced by UNIQUE (workspace_id, content_hash): the service computes
-- the hash from normalized title + content before insert.

CREATE TABLE IF NOT EXISTS sentiment_items (
    id TEXT PRIMARY KEY NOT NULL,
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    source_kind TEXT NOT NULL
        CHECK (source_kind IN ('fixture', 'url', 'text', 'news_api', 'sec_edgar')),
    source_id TEXT,
    url TEXT,
    title TEXT NOT NULL,
    snippet TEXT,
    content TEXT,
    language TEXT NOT NULL DEFAULT 'unknown'
        CHECK (language IN ('en', 'zh', 'unknown')),
    content_hash TEXT NOT NULL,
    published_at TEXT,
    retrieved_at TEXT NOT NULL DEFAULT (datetime('now')),
    dismissed_at TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (workspace_id, content_hash)
);

CREATE INDEX IF NOT EXISTS idx_sentiment_items_workspace
    ON sentiment_items(workspace_id, retrieved_at DESC);

CREATE INDEX IF NOT EXISTS idx_sentiment_items_published
    ON sentiment_items(published_at DESC);

CREATE TABLE IF NOT EXISTS sentiment_scores (
    id TEXT PRIMARY KEY NOT NULL,
    item_id TEXT NOT NULL REFERENCES sentiment_items(id) ON DELETE CASCADE,
    engine TEXT NOT NULL CHECK (engine IN ('llm', 'local', 'fixture')),
    model_id TEXT,
    label TEXT NOT NULL CHECK (label IN ('positive', 'negative', 'neutral')),
    confidence INTEGER NOT NULL CHECK (confidence >= 0 AND confidence <= 100),
    rationale TEXT NOT NULL,
    scored_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (item_id, engine)
);

CREATE INDEX IF NOT EXISTS idx_sentiment_scores_item ON sentiment_scores(item_id);

CREATE TABLE IF NOT EXISTS sentiment_item_assets (
    item_id TEXT NOT NULL REFERENCES sentiment_items(id) ON DELETE CASCADE,
    asset_id TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    linked_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (item_id, asset_id)
);

CREATE INDEX IF NOT EXISTS idx_sentiment_item_assets_asset
    ON sentiment_item_assets(asset_id);
