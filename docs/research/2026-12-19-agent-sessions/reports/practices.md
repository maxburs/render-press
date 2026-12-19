# Organizing long, multi-part coding-agent work: findings for Max's setup (research report, late 2026)

## Bottom line

The evidence supports a small change, not a new framework:

1. Keep one coordinating session. Treat it as the place for the plan, decisions and review, not the place where bulk work happens.
2. Do bounded or noisy work in nested sessions or subagents, each started from a short written brief. Put design decisions in a repo file, not only in chat.
3. Compact deliberately with a focus hint at phase boundaries, and start fresh when the session has compacted many times.
4. Use a clean-context reviewer.

Nothing found argues for loops or rigid pipelines in a human-in-the-loop setup. Max's good results with nested sessions match what the docs and labs describe, but all the evidence below is vendor docs and practitioner accounts, not controlled studies.

## 1. Tool capabilities

### GitHub Copilot CLI

Docs here are the source markdown for docs.github.com pages (`github/docs`, `main`, fetched live; the pages are mostly undated).

- **Compaction.** Auto-compaction starts at about 80% of the window; if context reaches about 95% first, the CLI pauses for it. The summary is structured (goals, work done, key details, files, next steps). Original user instructions and current plan/todo state are kept. Tool output over 20 KiB goes to a temp file, with a path and preview left in context. [context-management](https://github.com/github/docs/blob/main/content/copilot/concepts/prompting-and-context/context-management.md)
  - Not preserved: exact wording, full command output, and minor early decisions. Compaction can't be undone. Same source.
  - The docs say to start fresh after many compactions when important context seems lost, when switching tasks, or after a wrong direction. They also say long sessions suit multi-phase work. Same source.
- **Commands.** `/compact [FOCUS]`, `/context` (token usage by category), `/fork`, `/resume`, `/session checkpoints`, `/undo` and `/rewind`, `/btw`, `/delegate` (or a `&` prefix, which hands off to the cloud agent), `/fleet`, `/tasks`, `/chronicle`, and `/goal`. [CLI command reference](https://github.com/github/docs/blob/main/content/copilot/reference/copilot-cli-reference/cli-command-reference.md)
  - Checkpoints are numbered compaction summaries. Depending on the client they can also be file-restore or fork points. [context-management](https://github.com/github/docs/blob/main/content/copilot/concepts/prompting-and-context/context-management.md)
- **Subagents.** Built-in Explore, General-purpose and Code-review agents; custom agents live in `~/.copilot/agents` or `.github/agents`. Subagents have separate context windows, which keeps the main context focused. The model may delegate or just do the work. [invoke-custom-agents](https://github.com/github/docs/blob/main/content/copilot/how-tos/copilot-cli/use-copilot-cli/invoke-custom-agents.md), [context-management](https://github.com/github/docs/blob/main/content/copilot/concepts/prompting-and-context/context-management.md)
- **`/fleet`.**
  - The orchestrator decides whether work can be split. The documented flow is plan mode, then `/fleet implement the plan`.
  - It costs more AI credits and only helps for independent tasks; sequential work gains nothing. [speed-up-task-completion](https://github.com/github/docs/blob/main/content/copilot/how-tos/copilot-cli/use-copilot-cli/speed-up-task-completion.md)
- **Plan mode** (Shift+Tab, asks clarifying questions) is the in-the-loop mode. Autopilot and `/goal` are autonomous. [CLI overview](https://docs.github.com/en/copilot/concepts/copilot-surfaces/copilot-cli), [command reference](https://github.com/github/docs/blob/main/content/copilot/reference/copilot-cli-reference/cli-command-reference.md)
- **Multiple sessions.** A sidebar shows busy, idle and awaiting-input status. Typing while the agent works steers it; Ctrl+Enter queues the message. [work-with-multiple-sessions](https://github.com/github/docs/blob/main/content/copilot/how-tos/copilot-cli/use-copilot-cli/work-with-multiple-sessions.md), [steer-agents](https://github.com/github/docs/blob/main/content/copilot/how-tos/copilot-cli/use-copilot-cli/steer-agents.md)
- **`/delegate`** gives a fire-and-forget draft PR from the cloud agent. That is a separate environment, not a continuation of the local session. [delegate-tasks-to-cca](https://github.com/github/docs/blob/main/content/copilot/how-tos/copilot-cli/use-copilot-cli/delegate-tasks-to-cca.md)
- **Memory** holds repo-level facts and user preferences. "Dreaming" (public preview) updates memories in the background and needs a paid plan. [copilot-memory](https://github.com/github/docs/blob/main/content/copilot/concepts/prompting-and-context/copilot-memory.md), [copilot-dreaming](https://github.com/github/docs/blob/main/content/copilot/concepts/prompting-and-context/copilot-dreaming.md)
- **Session store / Chronicle.** A local SQLite store of turns, files touched, and PR/issue/commit refs, with `/chronicle` commands. It is searchable history, not injected context. [chronicle](https://github.com/github/docs/blob/main/content/copilot/how-tos/copilot-cli/use-copilot-cli/chronicle.md), [VS Code session history](https://code.visualstudio.com/docs/agents/run/sessions/session-history.md)

### VS Code Agents window

- **Session structure.**
  - A session is the unit of work and holds one or more chats: the main chat, nested sessions, and subagent chats. [sessions](https://code.visualstudio.com/docs/agents/concepts/sessions.md)
  - A nested session starts with no history from the other chats. It uses the parent's folder or worktree by default, and separate conversations don't guarantee separate files. Same source.
  - Multi-chat sessions are supported for Copilot and Claude harnesses only. [agents-window](https://code.visualstudio.com/docs/agents/run/agents-window.md)
- **Subagent vs nested chat.** "The difference is who directs the work." A subagent is delegated by the main agent, returns a result, is read-only to you, and costs extra credits. A nested chat is a separate conversation you direct. [subagents](https://code.visualstudio.com/docs/agents/run/subagents.md)
- **Agent-created sessions.** Agents can create sessions, read their context, and message them. The docs distinguish nested sessions for related work (shared checkout, e.g. read-only review) from independent sessions for isolated work (new worktree). Limits apply by default: `chat.agentHost.agentOrchestrationLimits` caps session creation, messaging and recursion depth. [tools](https://code.visualstudio.com/docs/agents/run/tools.md)
- **Fork, side chat, checkpoints, handoff.**
  - `/fork` inherits history up to the fork point; it opens as a nested session in multi-chat Copilot sessions, and a fork of a worktree session shares the worktree. `/btw` keeps a side question out of the main conversation.
  - Checkpoints rewind conversation and files, but not terminal or external actions.
  - Handoff carries full history and can change harness, environment or agent role. Cloud sessions don't receive local handoffs.
  - Source for all four: [sessions](https://code.visualstudio.com/docs/agents/concepts/sessions.md).
- **Compaction.** Auto-compaction can be disabled with `github.copilot.chat.summarizeAgentConversationHistory.enabled`. `/compact focus on X` is supported. The docs say "details from earlier messages might be summarized or omitted". [manage-sessions](https://code.visualstudio.com/docs/agents/run/sessions/manage-sessions.md)
- **Durable context.** `AGENTS.md` and `.github/copilot-instructions.md` persist across chats. The docs advise putting the project test command there rather than relying on an earlier chat. [context](https://code.visualstudio.com/docs/agents/concepts/context.md)
- **Official recommended workflow.** A read-only Plan agent writes a plan file, then a fresh chat or nested session builds against it. Start small and add rules only for repeated errors. [context-engineering guide](https://code.visualstudio.com/docs/agents/guides/context-engineering-guide.md)
- **Isolation.** Worktrees isolate files, not machine access. [agents-window](https://code.visualstudio.com/docs/agents/run/agents-window.md)
- **Autonomous items to skip.** "Agent merge" (Experimental) switches the session to Autopilot, and cloud sessions are separate. [manage-sessions](https://code.visualstudio.com/docs/agents/run/sessions/manage-sessions.md)

### Comparison tools (only as far as they inform patterns)

- **Claude Code.**
  - Anthropic's own docs list things current models make unnecessary: ALL-CAPS emphasis, "think hard" phrases, "keep going / loop until done" prompts (which cause over-work), aggressive context management, and using subagents mainly to protect context. Subagents remain useful for parallel work, noisy output and independent review, and each costs extra tokens. [best-practices](https://code.claude.com/docs/en/best-practices)
  - Its guidance is a short CLAUDE.md, interview to a SPEC.md and then a fresh session, `/rewind` over correcting, and named sessions for multi-day work. Same source.
  - **Agent teams** are experimental and off by default. They use significantly more tokens and are not recommended for sequential or same-file work. [agent-teams](https://code.claude.com/docs/en/agent-teams)
- **Codex.** Subagents are on by default and use more tokens. Docs say to start with read-heavy parallel work and be careful with parallel writes. Codex notes that "context pollution" and "context rot" are the reason for subagents. [Codex subagents](https://developers.openai.com/codex/subagents)
- **Cursor.** `cursor.com/docs/subagents` redirected to `docs.grok.com/build/agents-window/subagents` for me. I can't explain the redirect, so treat the provenance as unverified. The page describes subagents with their own context windows that start clean, and a split between foreground and background subagents. [page fetched](https://docs.grok.com/build/agents-window/subagents)
- **Convergence.** Simon Willison lists subagent docs across seven-plus tools and calls the pattern "widely supported". [simonwillison.net](https://simonwillison.net/tags/parallel-agents/)

## 2. Practices and the disagreement

**Single thread vs multi-agent.**
- Cognition (June 2025): default to a single linear thread. Parallel writers make conflicting implicit decisions, and sharing full traces matters. [Don't Build Multi-Agents](https://cognition.ai/blog/dont-build-multi-agents)
- Anthropic (June 2025): an orchestrator-worker setup beat a single agent by 90.2% on an internal *research* eval, at about 15x the tokens of a chat. The post itself says "most coding tasks involve fewer truly parallelizable tasks" and that agents are "not yet great at coordinating and delegating." [multi-agent research system](https://www.anthropic.com/research/multi-agent-research-system)
- Cognition (April 2026) reconciles the two. Parallel-writer swarms "still don't see meaningful adoption." What works is multiple agents contributing intelligence while writes stay single-threaded. [Multi-Agents: What's Actually Working](https://cognition.com/blog/multi-agents-working)
  - A clean-context reviewer catches bugs the coder can't see, and works best when it shares no prior context. For Devin's reviewer, their claim is about 2 bugs per PR, about 58% of them severe. This is a vendor self-report.
  - A manager spawning child agents needed heavy context engineering. Managers over-prescribe, agents assume shared state they don't have, and cross-agent messaging doesn't happen by default.
  - Heavy multi-agent use bottlenecks on "management, planning, and reviewing." Same source.
- Both sides agree on the sizing logic: parallel read-only work, a single writer, and a human-visible plan. They differ mainly on how much to trust model-driven delegation.

**Willison on parallel agents.**
- He is limited by review capacity. He parallelizes research/proofs of concept, "how does that work again" explanations, small maintenance, and carefully specified work. [Oct 2025](https://simonwillison.net/2025/Oct/5/parallel-coding-agents/)
- On subagents, his advice is that their main value is preserving root context and handling token-heavy work. He says not to over-split into many specialist subagents: the root agent can debug or review its own output if it has the tokens. [Subagents chapter](https://simonwillison.net/guides/agentic-engineering-patterns/subagents/)
- He also coins "parallel agent psychosis": losing track of branches, worktrees and checkouts. [post](https://simonwillison.net/tags/parallel-agents/)

**Fresh sessions and handoffs.**
- Anthropic's session guide (April 2026) says to start a new session when you start a new task. Keep the old one when you'd otherwise re-read files you just wrote. [session management](https://claude.com/resources/articles/using-claude-code-session-management-and-1m-context)
- It describes `/clear` with a brief you write, `/rewind` with "summarize from here" as a handoff note, and subagents with the test "will I need this output again, or just the conclusion?" Same source.
- Practitioner blogs recommend having the agent write a short handoff file, which you read and correct before starting a fresh session. [goremy.ai](https://goremy.ai/blog/articles/coding-agent-context-rot-handoff-document.md) This is a single blog post, so it is weak evidence on its own.

**Plans as files.**
- OpenAI's ExecPlan cookbook describes a self-contained, living design document, updated with decisions and progress. OpenAI says it lets you "verify the approach… before it begins a long implementation process." [ExecPlans](https://developers.openai.com/cookbook/articles/codex_exec_plans)
- The page is marked archived for gpt-5.2-codex, and its prompt includes "do not prompt the user for next steps." The plan-as-artifact idea transfers. The autonomy instructions do not.

**Long-running harnesses.**
- Anthropic's long-running-agent work uses progress files, feature lists and git commits as handoff artifacts. [effective harnesses](https://www.anthropic.com/research/effective-harnesses-for-long-running-agents)
- The follow-up uses planner/generator/evaluator and costs more: about $9 and 20 minutes solo vs $200 and 6 hours for the full harness. It states that "every component in a harness encodes an assumption about what the model can't do on its own" and goes stale as models improve. In their case, newer models removed the context resets and then the sprint structure. [harness design](https://www.anthropic.com/research/harness-design-long-running-apps)

**Ralph.** It is a bash loop (`while :; do cat PROMPT.md | claude-code ; done`) that its author describes as "deterministically bad in an undeterministic world." [ghuntley.com/ralph](https://ghuntley.com/ralph/) Anthropic's own docs now list loop-until-done prompts as unnecessary. [best-practices](https://code.claude.com/docs/en/best-practices)

## 3. Classification

(a) suits current models with a person in the loop; (b) older-model scaffolding; (c) fully autonomous.

| Practice | Class | Why (source) |
|---|---|---|
| Plan mode, then a reviewed plan file | (a) | A human checkpoint; VS Code's official workflow ([guide](https://code.visualstudio.com/docs/agents/guides/context-engineering-guide.md)) |
| Build in a fresh chat or nested session from the plan | (a) | Same guide; cuts compaction history |
| Short instructions file, only what the repo can't tell the agent | (a) | [Claude docs](https://code.claude.com/docs/en/best-practices), [VS Code](https://code.visualstudio.com/docs/agents/concepts/context.md) |
| Nested session for related work you steer | (a) | VS Code defines it as user-directed ([subagents](https://code.visualstudio.com/docs/agents/run/subagents.md)) |
| Subagents for noisy or exploratory output | (a) | Willison, Codex, Claude docs all agree; costs tokens |
| Clean-context reviewer | (a) | [Cognition](https://cognition.com/blog/multi-agents-working); Claude docs say a fresh reviewer helps because it hasn't seen your reasoning |
| `/compact` with a focus hint at phase boundaries | (a) | [Anthropic](https://claude.com/resources/articles/using-claude-code-session-management-and-1m-context) |
| Worktrees for parallel edits | (a) | [VS Code](https://code.visualstudio.com/docs/agents/run/agents-window.md); but Willison's "psychosis" warning applies |
| Handoff or decisions file, read and corrected by you | (a) | Anthropic and blog sources above |
| `/rewind` over arguing with the agent | (a) | [Anthropic](https://claude.com/resources/articles/using-claude-code-session-management-and-1m-context) |
| Loops that re-prompt until done (Ralph) | (b) and (c) | Over-work; Anthropic lists it as unnecessary; no human checkpoint |
| ALL-CAPS emphasis, "think hard", long prompt engineering | (b) | [Claude docs](https://code.claude.com/docs/en/best-practices) |
| Context resets as the default | (b) | Dropped once models stopped "context anxiety" ([harness design](https://www.anthropic.com/research/harness-design-long-running-apps)) |
| Many specialist subagents, rigid pipelines | (b) | Willison warns against over-splitting; Cognition says unstructured swarms are "mostly a distraction" |
| Subagents purely to save context | (b)/(a) | Claude docs call it less needed with 1M windows; Codex and Willison still list it as the main benefit. This is a live disagreement. |
| Autopilot, `/goal`, agent merge, `/delegate` as fire-and-forget | (c) | No review until the end |
| Planner/generator/evaluator harnesses, agent teams, software factories | (c) | Hours-long, high cost, no human in the loop |
| Manager agent spawning many children | (c), emerging | Cognition says it works but takes heavy context engineering |

## 4. Compaction: what is known

**Vendor statements (not independent):**
- GitHub says exact wording, full command output and minor early decisions may be lost. [context-management](https://github.com/github/docs/blob/main/content/copilot/concepts/prompting-and-context/context-management.md)
- Anthropic says compaction "doesn't always pass perfectly clear instructions." [effective harnesses](https://www.anthropic.com/research/effective-harnesses-for-long-running-agents) It also warns that "overly aggressive compaction can result in the loss of subtle but critical context whose importance only becomes apparent later." [context engineering](https://www.anthropic.com/research/effective-context-engineering-for-ai-agents)
- Anthropic explains a bad compact this way: it happens when the model can't predict where your work is going, e.g. the summary drops "that other warning" after a debugging session. It adds that the model is at its least intelligent when compacting a rotted context, so compact early with a description of what's next. [session management](https://claude.com/resources/articles/using-claude-code-session-management-and-1m-context)

**Measurement:**
- Factory's probe-based benchmark compared three summarizers on long agent sessions. [Factory](https://factory.com/news/evaluating-compression)
  - Artifact tracking (which files were created, modified or examined) scored only 2.19–2.45 out of 5 for all methods.
  - Their method keeps a persistent summary with explicit sections and merges new spans into it. Anthropic's regenerates the summary each time.
  - Caveats: Factory is a competitor to the others it tested, the grader is an LLM, and I found no replication.
  - Relevance to Max: repeated compaction is the case where merge vs regenerate matters. I could not verify which approach Copilot uses.
- Chroma tested 18 models (mid-2025) on controlled tasks and found performance degrades as input length grows, even on simple tasks. [Chroma](https://www.trychroma.com/research/context-rot) Those were synthetic tasks on earlier models, so the exact effect on current coding agents is unmeasured.
- A separate study found a 39% average drop in multi-turn vs single-turn conversations, mostly from reliability and early assumptions. [arXiv 2505.06120](https://arxiv.org/abs/2505.06120) Those tasks were not coding-agent tasks and the models were older.

**Mitigations the sources agree on:**
- Files over chat. Notes, plan, progress and decision files in the repo, since agents re-read files but not lost chat. [Anthropic](https://www.anthropic.com/research/effective-context-engineering-for-ai-agents), [harnesses](https://www.anthropic.com/research/effective-harnesses-for-long-running-agents)
- Treat git state as ground truth for "which files changed". This is my inference from Factory's artifact-tracking result, not something a source states.
- Durable instructions for commands and conventions rather than earlier chat. [VS Code](https://code.visualstudio.com/docs/agents/concepts/context.md)
- `/compact` with a focus hint before the window fills. [manage-sessions](https://code.visualstudio.com/docs/agents/run/sessions/manage-sessions.md)
- A fresh session per task, or when the session has compacted many times. [GitHub](https://github.com/github/docs/blob/main/content/copilot/concepts/prompting-and-context/context-management.md)
- Subagents for output you won't need again. [Anthropic](https://claude.com/resources/articles/using-claude-code-session-management-and-1m-context)

## Implications for Max's setup (my interpretation)

- Roughly 30 compactions over 6 days is the case GitHub's docs say to start fresh for. Moving that history into a repo decisions or progress file, which you review, is the lightweight fix the sources point to. Whether this changes outcomes for him is untested.
- Nested sessions don't get the parent's history. Handing them a brief (goal, constraints, files, output format, boundaries) is what Anthropic's delegation guidance requires. [multi-agent research system](https://www.anthropic.com/research/multi-agent-research-system)
- Keep writes single-threaded unless the work is clearly independent. Use worktrees if edits must be isolated; Willison's warning about losing track applies.
- The evidence doesn't justify more structure for his human-in-the-loop case. Anthropic's own account is that structure added for weaker models gets removed as models improve. [harness design](https://www.anthropic.com/research/harness-design-long-running-apps)

## Gaps and unverified items

- **Release dates.** I couldn't confirm which VS Code and Copilot CLI release introduced each feature. The GitHub docs pages are mostly undated, and I read `main`.
- **Max's build.** I didn't confirm that nested sessions and session-orchestration tools are enabled in his VS Code. The tool list suggests it, and the orchestration-limits setting is experimental.
- **Copilot summarization.** The docs don't say whether Copilot's summarizer regenerates the whole summary or merges new spans, and they don't give any quantitative loss data.
- **Cognition 2026 figures.** These are vendor self-reports. The Anthropic C-compiler and Cursor browser demos are cited only as described by Cognition and Willison. I didn't read the posts themselves.
- **Cursor provenance.** See the redirect note above.
- **Codex.** I didn't fetch the AGENTS.md or cloud-task docs, so those points rest on the subagents page and the ExecPlans cookbook only.
- **Practitioner coverage.** Beyond Willison and one handoff blog, I didn't find other first-hand, well-known practitioner accounts of session hygiene in time. The evidence on practitioner habits is thin.
