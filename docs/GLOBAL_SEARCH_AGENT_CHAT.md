# Simple Global Search and Agent Chat

## Status

Implemented. The main window opens the palette with Command+K or Ctrl+K. An open palette debounces typed queries for 150 ms. Workspace and query are part of the TanStack Query key. Blank queries and closed palettes do not issue searches. The Rust command `search_workspace` accepts a non-empty workspace ID of at most 256 bytes and a trimmed query of at most 512 characters. Responses contain projected fields, total counts per matching group and failed group names. The IPC layer validates these results with Zod.

## Feature 1 — Simple Global Search

### Searchable scope

Search is workspace-scoped. Given the active workspace and a query string,
results are gathered from:

| Section            | Source                                | Matched fields                   | Navigates to                                       |
| ------------------ | ------------------------------------- | -------------------------------- | -------------------------------------------------- |
| Projects           | `research_projects` | title, description               | `/research?workspace={w}&project={p}`              |
| Documents          | `research_documents` | title, content                   | `/research?workspace={w}&project={p}&document={d}` |
| Reports            | `research_reports` | title, content                   | `/research?workspace={w}&project={p}&report={r}`   |
| Theses             | `investment_theses` | title, thesis                    | `/theses?thesis={id}`                              |
| Knowledge entities | `knowledge_entities` | name, description                | `/knowledge?entity={id}`                           |
| Artifacts          | `artifacts` | artifact_type, input/output text | `/artifact/{id}/{type}`                            |

Notes:

- Research notes attached to documents are searched through the parent
  document's content. Standalone `research_note` rows are out of scope for v1
  (the Research page does not expose a global list command for them).
- The repository issues six parameterized queries regardless of project count. Matching runs in SQLite and the palette receives no full document bodies.
- The artifact window route `/artifact/{id}/{type}` already exists and is
  isolated from the main layout, so artifact results deep-link directly.
- Document, report, thesis, and knowledge results deep-link to the exact
  entity. Receiving pages validate the id against their loaded list, select or
  highlight the record, and remove or explain a stale id instead of silently
  landing on the containing page.
- Search-only queries are gated by the palette's open state: a closed palette
  performs no workspace-wide loading. Each section renders at most 20 matches
  and reports when more were found; failed sources produce a partial-results
  banner with retry rather than an empty result set.

### Matching

Literal substring matching uses SQLite lower() for ASCII case folding. Chinese text is matched directly. Other scripts with case distinctions lack full Unicode case folding.
A result must contain the trimmed query. No tokenization, stemming, or ranking
beyond section ordering — this is deliberately simple.

### Workspace resolution

The active workspace is resolved as:

1. The `workspace` query parameter of the current route, if present; otherwise
2. The first workspace returned by `useWorkspaces`, if any.

If no workspace exists, the dialog shows an empty state directing the user to
create one.

### UI

A `GlobalSearchDialog` command palette:

- Mounted once in `MainLayout`, so it is available on every routed page.
- Opened by clicking the top bar search control and by the `Cmd/Ctrl+K`
  shortcut (global keydown listener in `MainLayout`), matching the hint already
  shown in the top bar.
- Contains a text input, grouped results with section headers and icons, and a
  "no results" state. `ArrowUp`/`ArrowDown` move the selection, `Enter`
  navigates, `Esc` closes.
- Focus is trapped inside the palette while open and restored to the opening
  control on close. The input is a combobox (`aria-activedescendant`), results
  form a listbox, and background controls cannot receive keyboard focus.
- Navigation uses `useNavigate` and closes the dialog on selection.

### New files

- `apps/desktop/src/features/search/hooks/useGlobalSearch.ts` — aggregates the
  entity lists for the active workspace and filters them by the query.
- `apps/desktop/src/features/search/components/GlobalSearchDialog.tsx` — the
  palette UI.
- `apps/desktop/src/features/search/index.ts` — feature exports.

### Modified files

- `apps/desktop/src/components/layout/MainLayout.tsx` — owns the dialog open
  state, binds `Cmd/Ctrl+K`, renders the dialog, passes `onOpenSearch` down.
- `apps/desktop/src/components/layout/MainContent/MainContent.tsx` — forwards
  `onOpenSearch` to the top bar.
- `apps/desktop/src/components/layout/TopBar/TopBar.tsx` — turns the static
  search box into a real button wired to `onOpenSearch`.
- `apps/desktop/src/components/layout/types.ts` — adds `onOpenSearch` to
  `TopBarProps`.
- `apps/desktop/src/lib/i18n/locale.ts` — new keys (see below), added to both
  `zh-CN` and `en` catalogs.

### i18n keys

| Key                       | zh-CN                           | en                                             |
| ------------------------- | ------------------------------- | ---------------------------------------------- |
| `globalSearchTitle`       | 全局搜索                        | Global Search                                  |
| `globalSearchPlaceholder` | 搜索项目、文档、论点、知识实体… | Search projects, documents, theses, knowledge… |
| `searchSectionProjects`   | 研究项目                        | Projects                                       |
| `searchSectionDocuments`  | 研究文档                        | Documents                                      |
| `searchSectionReports`    | 研究报告                        | Reports                                        |
| `searchSectionTheses`     | 投资论点                        | Theses                                         |
| `searchSectionKnowledge`  | 知识实体                        | Knowledge                                      |
| `searchSectionArtifacts`  | 研究产物                        | Artifacts                                      |
| `searchNoResults`         | 没有匹配结果                    | No matching results                            |
| `searchNoWorkspace`       | 请先创建工作区后再搜索          | Create a workspace first to search             |
| `searchResultsFor`        | “{query}”的结果                 | Results for "{query}"                          |

## Feature 2 — Agent Chat

### Behavior

The chat input becomes a quick task launcher:

1. On send (Enter, or the send button) with a non-empty, trimmed query:
   - If the agent is `unconfigured` or `error` (per `useAgentStatus`), open the
     existing `AgentConfigGuide` instead of creating a task.
   - Otherwise create a task with `useCreateAgentTask`
     (`title = query`, no description) and immediately auto-start it with
     `useRunAgentTask({ taskId, status: "created" })`, which queues and then
     starts execution.
2. The query is appended to the message list as a user bubble, and the created
   task becomes the selected task so the existing task-detail card shows its
   status with start/cancel/error handling.
3. The hard-coded sample messages are removed; a single `info`-style welcome
   message explains that sending a question queues a research task. Sending
   errors (task create failure, queue failure) surface through the existing
   task card error banner and inline error text.

### Messages area

`AgentPanel` keeps a small local conversation state:

```ts
type ConversationMessage =
  { id: string; role: "user"; text: string } | { id: string; role: "info"; text: string };
```

Rendered above the create-task button and task list. The user bubble uses an
existing message style (right-aligned user styling) and the info bubble reuses
the current `info` styling.

### Modified files

- `apps/desktop/src/components/layout/RightSidebar/AgentPanel.tsx` — wires
  `AgentInput` to `onSend`, replaces sample messages with the conversation,
  adds `useCreateAgentTask`, and removes `getSampleMessages`.
- `apps/desktop/src/components/layout/RightSidebar/AgentPanel.test.tsx` —
  updates mocks (`useCreateAgentTask`) and adds coverage for sending a message.
- `apps/desktop/src/features/agent/hooks/useAgentTasks.ts` — adds a 5s
  `refetchInterval` to `useAgentTask` so the selected task's status advances
  without manual refresh (matches the existing 5s poll in `useAgentStatus`).
- `apps/desktop/src/lib/i18n/locale.ts` — removes the now-unused
  `agentSample*` keys and adds the new keys below, in both catalogs.

### i18n keys

| Key                    | zh-CN                                            | en                                                                   |
| ---------------------- | ------------------------------------------------ | -------------------------------------------------------------------- |
| `agentChatWelcome`     | 在下方输入研究问题，将以研究任务的形式排队执行。 | Ask a research question below; it will be queued as a research task. |
| `agentChatSendFailed`  | 创建研究任务失败                                 | Failed to create the research task                                   |
| `agentChatNeedsConfig` | 请先完成 Agent 配置后再提问                      | Configure the Agent before asking                                    |

## Verification

For each feature branch:

- `npx tsc --noEmit -p apps/desktop/tsconfig.json` — clean.
- `npx eslint <changed files>` — clean.
- `npx vitest run apps/desktop` — full desktop suite passes, including the
  catalog-parity tests.

## Out of scope / Future work

- Ranking and pagination beyond the first 20 results per group.
- URL deep-linking for documents, reports, and theses.
- Rendering completed task output (structured JSON) inside the Agent panel
  instead of the status card.
- Streaming task progress events into the message list.

## References

- Product review findings (search placeholder that does nothing; dead agent
  chat input).
- `docs/FRONTEND_BACKEND_INTEGRATION.md` — command/type/i18n conventions.
- `src-tauri/src/commands/agent.rs` — agent task pipeline.
- `src-tauri/src/agent/executor.rs` — provider completion and event emission.
