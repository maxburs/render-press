# Research: organizing agent sessions

How should agent sessions be organized, so that an agent keeps the whole
picture of a piece of work and Max stays in the loop, without holding back what
current models can do? render-press was built mostly in one long session in
VS Code's Agents window, and this looks at how that went. The questions are in
[prompt.md](./prompt.md).

The evidence comes from three places:

- **Max's session logs:** the 14 sessions stored on this Mac, from October to
  December 2026, mined by an agent. Details are in
  [reports/session-history.md](./reports/session-history.md). Work sessions
  from another machine weren't available.
- **Docs and practitioners:** the Copilot CLI and VS Code docs, and what the
  labs and well-known developers wrote in 2025 and 2026. Details are in
  [reports/practices.md](./reports/practices.md). The cost of the
  long-context tier comes from GitHub's
  [supported models](https://docs.github.com/copilot/reference/ai-models/supported-models#models-with-extended-capabilities)
  docs, found after that report.
- **A brainstorm** of the options by GPT 6.3 Astra and Gemini 4 Carbon, given
  the evidence above.

Copilot CLI 1.0.122 ran the sessions, in VS Code's Agents window, with Claude
Opus 5.5 as the main model.

## Summary

- **Most of the forgetting came from an accident:** when the main session was
  resumed, it lost its long-context tier, and its limit fell from 952,000
  tokens to 200,000. It then compacted 31 times. Checking the model choice
  after resuming would have prevented most of that, though letting the
  context grow that large uses more credits.
- **Compaction lost less than expected.** No decision was contradicted. The
  costs were re-reading files, and facts that lived only in chat. Writing
  down what must last covers both.
- **Background subagents worked.** They built v0.1's charts without Max, and
  their failures were mechanical and easy to prevent.
- **The bigger gap is what reaches Max.** He fell behind on topics that
  nothing summarized for him, though the agent knew them.
- **Nested chats weren't used here,** so the logs can't test Max's idea that
  they help. The docs describe them as work a person directs, and Cognition,
  which built a manager agent that directs others, found it needed heavy
  context engineering.
- **Recommendation:** trying the long-context tier for a coordinator; three
  small standing instructions; a new coordinator for each arc of work; nested
  chats for work Max wants to steer himself; and an experiment on the next
  piece of work with several pull requests.

**Later, 2026-12-19:** the lost tier is a known bug,
[microsoft/vscode#354323](https://github.com/microsoft/vscode/issues/354323).
The turn that resumed this session compacted at once, and the model picker
still showed 1M days later. A comment on the issue reports that choosing the 1M
window again doesn't bring it back. So once the loss is noticed, the workaround
is a fresh session.

## What went wrong

The main render-press session ran for about 20 active hours over 6 days. Max
sent 50 messages and answered 22 questions asked in forms; the agent took 1,992 turns, made 2,783
tool calls and started 62 subagents. It used no nested chats.

- **The session lost its long context by accident.** For its first 5.7 hours
  it ran on the long-context tier, with a limit of 952,000 tokens, and never
  compacted. Then the session was resumed, VS Code chose the model again
  without the long-context tier, and the limit fell to 200,000. From then on
  it compacted 31 times, a median of every 14 active minutes. Two other long
  sessions that kept the long-context tier compacted only 1–3 times over
  several weeks. So the rate came from the limit, not from the session's
  length.
- **Compaction lost less than expected.** No decision was contradicted and no
  question asked twice. The checkpoints kept conventions, todos and the ids of
  running agents well. What went:
  - **Re-reads:** 44% of the files read just after a compaction had been read
    just before it, about 4 per compaction.
  - **Facts that only lived in chat:** a caveat from a report Max was reading
    had left the agent's context when he asked about it an hour later. A search
    of the session history found it in 20 seconds.
  - **Older history:** by checkpoint 25, everything before it is one line. The
    agent searched old checkpoint files at least 6 times.
- **Background subagents worked, and what went wrong with them was
  mechanical.** Background Opus agents built v0.1's three chart types in about
  two hours without Max, and the result shipped. 25 prose reviews by Gemini,
  almost all without tools, used about 1% of the subagents' tokens and found
  real problems. The failures:
  - 4 review prompts went out with placeholder text, or cut off, instead of
    the draft or diff;
  - 3 subagents renamed Max's main session, which is why it's called
    "Terminal query review";
  - 3 research agents run synchronously returned 26–28 KB reports into the
    main context, until Max suggested running them as subagents to save the
    agent's own context;
  - 1 brief to an implementer left out a rule, sent afterwards.
- **Waiting took about 10% of the active time:** 113 minutes, of which watching
  CI was 62, waiting on background agents (mostly reviews) 40, synchronous
  agents 8 and sleeps 4. Max waited 15
  minutes or more for 13 replies, but most of that was work; only about 15%
  was waiting. The agent no longer waits for CI, and Max's writing
  instruction now says to carry on while a review runs, so most of this is
  already gone.
- **Max fell out of the loop where nothing summarized a topic for him,** such
  as the testing approach, and a finding in an old research doc. He keeps up
  through lists to review, summaries of what changed, and commits he reads
  later. Numbered options in questions were twice answered ambiguously.
- **Long sessions outgrow their names.** One kept the name of its first task
  after moving from dotfiles to a Home Assistant repo, and a subagent renamed
  the main one.

The logs don't test Max's idea that nested chats help a coordinating agent: no
local session used one. The closest case is a session Max started himself in
his Home Assistant repo. He talked to it directly, it stayed on one task and
never compacted, and the render-press session read its transcript and found 7
improvements, all accepted. After that review, only Max followed up on it.
Elsewhere, Max has asked for one nested chat per pull request, which he talks
to directly, while the main chat keeps the shared todo list; those sessions
ran on another machine, so their logs aren't here.

## What the tools offer

The Agents window and Copilot CLI give several ways to split work. They differ
in what context the new work starts with, who directs it, and where its output
goes.

| Way | Starts with | Who talks to it | Its output goes | Good for |
|---|---|---|---|---|
| Subagent, synchronous | Only its prompt | The agent; Max can only watch | Into the coordinator's context, which waits | Short lookups the next step depends on |
| Subagent, background | Only its prompt | The agent, over several turns | Into the coordinator's context when read; a notification says it finished | Implementing, researching or reviewing while the coordinator keeps working |
| Nested chat | Only its prompt; same folder or worktree | Max directly, and the coordinator by message | Stays in the chat, unless it messages the coordinator or the coordinator reads its transcript | Work Max wants to steer himself, alongside the rest |
| Fork (`/fork`) | The whole history up to the fork | Max | Stays in the fork | Trying a direction without losing the current one |
| Independent session | Only its prompt | Max | Stays in the session | Unrelated work |
| Compaction | A summary of the session so far | — | A checkpoint file the agent can search | Carrying on in one session |
| Repo files | Whatever was written down | Anyone who reads them | Git, reviewed by Max | Decisions, plans and findings that must last |

Some details matter for choosing:

- **A nested chat is its own conversation.** It starts with no history from
  the other chats, and Max opens and talks to it like any chat. VS Code's docs
  put the difference from a subagent as "who directs the work".
- **A nested chat doesn't report back by itself.** In a test, the coordinator
  wasn't told when a nested chat finished. The nested chat sent the
  coordinator a message with `send_message`. It waited about 9 minutes while
  the coordinator was busy, then arrived 8 seconds after the coordinator
  finished its turn, as a new turn. To the coordinator it looked like a
  message from Max; only the session's event log said which chat sent it. So
  a nested chat can report back once the coordinator is idle, if it's asked
  to and names itself in the message. Otherwise the coordinator has to look:
  read the chat's transcript with `get_session_context`, or ask Max.
- **Compaction keeps the plan and todos, and loses exact wording, full
  command output and minor early decisions,** according to the Copilot CLI
  docs. `/compact` can take a hint about what to keep, and `/context` shows
  what's using the window.
- **The session history is searchable** across sessions, so a fact that only
  lived in chat can be found again, if the agent thinks to look.
- **The context window is part of the model choice.** Supported models offer
  their default window or a long-context tier of about a million tokens.
  GitHub's docs say the larger window uses more credits, since more tokens are
  consumed, and that some models price it higher; they recommend it only for
  complex tasks. Until the context outgrows the default window, requests are
  the same size either way. When this session was resumed, it went back to
  the default window without any warning; only the session's event log shows
  it.

## What others do

The labs and practitioners mostly agree, with one live disagreement. All of
this is vendor docs and first-hand accounts, not controlled studies; sources
are in [reports/practices.md](./reports/practices.md).

**Practices that suit current models with a person in the loop:**

- **One writer, many readers.** Cognition, which argued in 2025 against
  multi-agent systems, wrote in 2026 that what works is several agents
  contributing thinking, such as a reviewer with a clean context, while one
  agent makes the changes. Swarms of agents writing in parallel "still don't
  see meaningful adoption."
- **Plans and decisions in files.** VS Code's recommended workflow has a plan
  agent write a plan file, then a fresh chat build from it. Anthropic's
  long-running agents hand over through progress files and commits. Every
  source's answer to lossy compaction is to write down what must last.
- **A new session for a new task.** The Copilot CLI docs and Anthropic both
  say so, and to start fresh after many compactions. Anthropic's test for
  handing work to a subagent: "will I need this output again, or just the
  conclusion?"
- **Review capacity is the limit.** Simon Willison runs agents in parallel for
  research, explanations and small, well-specified changes, and warns about
  losing track of branches and worktrees. He sees a subagent's main value as
  keeping the root context small, and warns against splitting work among many
  specialists.
- **Compact early, with a hint** about what comes next, rather than waiting
  for the window to fill.

**Scaffolding for older models,** which the sources now call unnecessary:
loops that prompt an agent again until it's done, emphatic prompts such as
ALL-CAPS rules or "think hard", and context resets as a matter of course.
Anthropic notes that "every component in a harness encodes an assumption about
what the model can't do on its own", and dropped parts of its own harness as
models improved.

**Fully autonomous setups,** out of scope here: autopilot modes,
planner–generator–evaluator harnesses that run for hours, and teams of agents
that coordinate among themselves.

**The disagreement** is about a manager agent that starts and directs child
agents. Cognition found it can work, but needed heavy context engineering:
managers over-prescribe, children assume shared state they don't have, and
agents don't message each other unless told to. And Anthropic's docs say
subagents are less needed to save context now that windows reach a million
tokens, while Codex and Willison still call that their main benefit.

## Options

From the lightest to the most structured. The first four are a model choice
and small changes to standing instructions; the rest change how work is split.

| Option | Fixes | Costs | Max in the loop |
|---|---|---|---|
| 1. **Choose the long-context tier for a coordinator,** and check it's still chosen after resuming a session. | The 31 compactions | More credits once the context grows large; a check after each resume | Unchanged |
| 2. **Close each topic with a summary for Max:** what was decided, found and changed, and what needs his approval, with links. | Max falling behind on topics nobody summarized | A little writing and reading | More than now |
| 3. **Keep subagent output out of the coordinator.** Background subagents write long reports to files and return conclusions; prompts are checked for placeholders before sending; subagents don't rename the chat. | Reports flooding the context, placeholder prompts, renamed sessions | Little; the placeholder check is already in Max's writing instruction | Unchanged |
| 4. **Write what must last to files:** decisions, known problems, and a plan for work with several steps. | Facts that only lived in chat; re-reads after compaction | Keeping the files current | More: Max reviews the files |
| 5. **Start a new coordinator for each arc of work,** such as a release, from those files and a short handoff note. | Collapsed history; names that no longer fit | Anything not written down is lost | Max decides when an arc ends |
| 6. **A nested chat for work Max wants to steer himself,** such as one per pull request. The coordinator keeps the todo list and reads each chat's transcript and diff when it's done. | A coordinator cluttered with each pull request's detail; Max relaying feedback through the coordinator | Max's attention is split; each chat must be told to report back, or be checked; chats share the folder unless given a worktree | Most, for that work |
| 7. **A coordinator that starts and directs nested chats itself.** | Work waiting on one coordinator | Heavy briefing; more for Max to review; parallel writers can conflict | Less |

Option 7 is the manager pattern that Cognition found needs heavy context
engineering, and it puts more in parallel than Max can review. The
brainstorms both left it out of their recommendations.

## Recommendation

Make options 2–4 standing instructions. Option 1 is Max's choice when he
starts or resumes a coordinator, and one to test rather than a settled win:
losing the long-context tier caused most of the compactions here, but it uses
more credits, and options 3–6 may make compaction rarer and cheaper anyway.
Use option 5 at natural boundaries, and option 6 when Max wants to talk to the
agent doing a piece of work. Keep background subagents for work whose
conclusion is all that matters.

This keeps one coordinator with the whole picture, as Max wanted, but gets it
there mainly by keeping its context large and uncluttered, rather than by
moving work out of it. Nested chats are for the work Max directs, which is how
VS Code describes them and how he has used them.

**Experiment:** on the next piece of work with two or three pull requests,

- choose the long-context tier for the coordinator, and check it after each
  resume;
- give each pull request a nested chat in its own worktree for Max to steer,
  which messages the coordinator, naming itself, when it's done; have the
  coordinator keep the todo list and summarize each chat for Max;
- run research and reviews as background subagents that write to files.

Then look at:

- how often the coordinator compacted, against 31 here, whether its context
  grew past 200,000 tokens at all, and the credits it used;
- how often Max had to carry context between chats himself, by pasting or
  explaining again;
- anything found in a nested chat that didn't reach Max or the coordinator.

## Open question

- **Is the long-context tier worth its cost?** It saves compactions and
  re-reads, but once the context outgrows the default window, every request
  carries far more tokens. Nothing here measures both for the same work.
