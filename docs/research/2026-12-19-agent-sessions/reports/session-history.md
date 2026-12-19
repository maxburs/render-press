# Session history: how Max's agent sessions went

This report mines Max's local Copilot CLI session logs for evidence on how to organize agent sessions. It covers the 14 local sessions that have event logs, from 2026-10-01 to 2026-12-19, and looks most closely at the long render-press session.

- **Main session:** `255ef218` (Agents window `c26df5cd`), render-press, 2026-12-13 to 2026-12-19.
- **Other sessions:** dotfiles, a Home Assistant repo, and a blog. Section 6 lists them.
- **Work sessions:** these ran on another machine. The cloud store has only metadata for them: 10 sessions in a work repository, 2026-12-07 to 2026-12-10, spanning 0 to 48 hours each. It has no turns, tool calls or checkpoints for them, so they aren't analyzed here.

Times are UTC. Session ids are shortened to 8 characters. "Active hours" leaves out gaps where nothing happened. Counts come from the event logs. Numbers marked "~" are estimates. I read Max's messages and the checkpoints in full, but not all ~2,000 of the agent's turns, so "I didn't find" means I searched and found nothing, not that it never happened.

**The main session at a glance:**

- **Activity:** about 19–20 active hours in two stretches, 12-13 22:44 to 12-14 ~09:30 and 12-19 04:25 to 23:00, with 4.5 idle days between them.
- **Size:** 50 messages from Max and 22 `ask_user` answers, against 1,992 agent turns and 2,783 tool calls on the main thread.
- **Context:** 31 compactions, so 31 checkpoints.
- **Delegation:** 62 subagents, 29 follow-up messages to running agents (`write_agent`), and no nested chats.

## 1. Compaction losses

**How often.** For its first ~5.7 hours, the main session ran on the long-context tier, with a 952k-token limit. It made 473 tool calls without compacting. At a resume at 12-14T04:28, the tier became unset and the limit dropped to 200k. The next turn compacted while blocking the turn, from 867k tokens down to 51k. I couldn't tell whether the tier change was deliberate.

After that, the session compacted in the background each time it reached 164k–183k tokens, which is every 40–96 tool calls. The active time between compactions had a median of 14 minutes and a mean of 25 (n = 28). Each compaction replaced ~110k tokens of conversation with a summary of ~22k tokens, leaving ~61k, of which ~38k is the system prompt and tool definitions. Single requests often spanned several compactions. For example, "RFC looks great! Let's start implementing" (12-14T06:38) ran across checkpoints 006–009.

For comparison, two other long sessions stayed on long-context. The dotfiles/Home Assistant session `56b2cb3c` had 87 messages from Max and compacted 3 times, at 222k, 797k and 762k tokens. The blog session `41057de7` compacted once, at 765k. So the compaction rate came from the 200k limit, not from the length of the session.

**Detail that was lost:**

- **Its own report.** At 12-19T08:25:00, Max quoted a bullet from the agent's time-zone report, written ~07:18: "Times past roughly the year 2255 lose some precision". After five compactions (07:17, 07:26, 07:53, 08:04, 08:15), the agent no longer had the bullet. It grepped the repo, then grepped the checkpoints ("Not in the checkpoints either"). A cloud history query failed on SQL syntax. A local history query found the bullet at 08:25:16. This cost only ~20 seconds, but it shows that a report Max is reading can leave the agent's context within an hour.
- **Re-reads after compaction.** In the first 25 tool calls after each compaction, 272 were file reads. 121 of them (44%) were files the agent had read in the 60 tool calls before the compaction. That's ~4 re-reads per compaction, across 31 compactions. Most were short, targeted reads, and none led to a wrong answer, but it's the most consistent cost.
- **The VS Code blur.** At 12-19T07:18, Max asked about blurry charts in VS Code: "Did we never figure out how to avoid this?" The cause was already recorded in the 12-13 research ("VS Code blurs every protocol for now", with the reason), and the agent checked that first (07:18:06). It then ran a fresh ~4-minute experiment (07:18–07:22) to confirm that no image sizing fixes the blur, and asked Max (07:34), who chose to wait for an upstream fix. Here Max had lost the context, not the agent. The finding lived in a research doc that Max doesn't routinely read. Later that day, `docs/ideas.md` gained a "Known problems" list (12-19T21:20).
- **What I didn't find:** any case where the agent contradicted an accepted decision, re-asked a question Max had already answered, or redid finished work because of a compaction. Max's 72 messages and answers contain no "you forgot" corrections aimed at the agent.

**What checkpoints kept well.** Checkpoints have a fixed structure: overview, history, work done, technical details, important files and next steps. They kept conventions (review rules, commit style), agent ids, todo state, open items and their numbers. The agent used old checkpoints as memory it could search at least 6 times:

- **12-14T06:39:** reread checkpoint 002 to start implementing after the RFC was accepted.
- **12-19T08:51:** reread checkpoint 022 to accept the palette RFC.
- **12-19T21:19:** grepped the checkpoints and found the "9999 placeholder" details in checkpoint 018, which it used to write the Known problems list.

Older history does collapse. By checkpoint 025, everything before it is one line ("Earlier checkpoints. Much prior work…"), so older detail is only in the old checkpoint files and the transcript.

## 2. Repeated work

- **The same files, many times.** The main thread made 517 views of 173 files. The most-read files were viewed 17–24 times each: `src/plan/linechart.rs` 24, `README.md` 21, the v0.1 RFC 20, `src/main.rs` 20, `docs/ideas.md` 19 and `docs/vision.md` 17. About a quarter of all reads were re-reads right after a compaction (section 1).
- **Review rounds, by design.** The session ran 25 prose reviews on Gemini 4 Carbon without tools, plus reviews on GPT 6.2/6.3 Astra. About half of the 29 `write_agent` messages (15) were second or third rounds sent to the same reviewer. Those rounds were deliberate, not duplicates. Later the agent capped them itself ("One review round is enough for prose this short", 12-19T07:30).
- **Prompts sent with a placeholder.** Four prompts in three reviews went out with placeholder text instead of the draft: `DIFF_PLACEHOLDER` (12-19T06:08), `DRAFT_BELOW` (06:13), a draft cut off after "DRAFT FOLLOWS" (06:21), and `DOCS_DIFF_PLACEHOLDER` (09:14). The reviewers replied in ~10 seconds asking for the text, and the agent resent it with `write_agent`. Each cost one round trip. In the 09:14 case, the reviewer reviewed what it had while saying the diff was missing.
- **Relaunched subagents.** I found no subagent relaunched for the same objective. Names are unique, except that the generic `prose-review` was reused for different documents.
- **Work carried between sessions by hand.** Max ran the same review prompt in two sessions at the same minute (`2437f012` and `b067363f`, 10-01T20:13), then pasted one session's findings into the other (20:52).

## 3. Waiting

Time the main thread spent blocked:

| What | Calls | Total | Notes |
|---|---|---|---|
| Watching CI (`gh run watch/view/list`) | 37 | 61.5 min | 15 calls over 30 s made up 59.8 min. The longest was a 10.0-min watch (12-14T08:26), then an 8.3-min polling loop (09:11). On 12-19, each push meant waiting 2.9–4.7 min. |
| `read_agent` with `wait: true` | 33 | 40.0 min | At most 3 min each, the timeout. Mostly waiting for a review before committing, such as "Waiting for the Carbon prose review before committing" (12-19T07:00). |
| Synchronous subagents | 3 | 7.6 min | Three research agents at 12-13T23:13. Their reports, ~26–28 KB each, came back into the main context. Every later subagent ran in the background. |
| Other `sleep` calls | 26 | 4.2 min | |
| **Total** | | **~113 min** | About 10% of ~19–20 active hours |

**How long Max waited for answers.** Across Max's 72 messages and answers, the median time until the agent answered or asked a question was ~2.1 minutes, with p75 at ~8 and p90 at ~18.5. Thirteen turns took 15 minutes or more, 461 minutes in all. Inside them, CI watching was 54 minutes, waiting for reviews 14 and sleeps 3, so ~15% was pure waiting.

The longest turn, ~2 hours from 12-14T06:38, was "start implementing". Background Opus implementers fixed a CI flake and built v0.1's three chart types, one after another. Max answered the question that ended the turn 12 minutes after it arrived. Since he had asked for an unattended build, the wait was justified.

Some long turns didn't block Max. At 12-14T03:22, the agent started the prototype agent in the background, replied to Max at once, and picked up again when the agent's notification arrived at 04:05.

**Waiting on Max.** The 22 `ask_user` questions took Max 151 minutes in all to answer, at most 23.9 minutes each, and the agent sat idle during them. The questions ran up to 1,442 characters, with up to 6 fields.

**Max's view.** Max raised the CI waits himself (12-19T20:45): "I noticied you've been waiting for CI sometimes: Is that the right approach during given how early things are?—or, should we just run things locally and not wait for CI."

## 4. Delegation outcomes

**Subagents in the main session.** 62 were started, and 60 had finished when I wrote this (the other two are this research).

| Type / model | Count | Median duration | Total time | Tokens | Tool calls |
|---|---|---|---|---|---|
| general-purpose / Gemini 4 Carbon | 25 | 1.7 min | 50 min | 2.0M | 104 (24 of 25 used none) |
| general-purpose / Claude Opus 5.5 | 14 | 13.4 min | 204 min | 115M | 1,077 |
| research / Claude Sonnet 5.5 | 11 | 7.6 min | 87 min | 84M | 966 |
| general-purpose / GPT 6.2 Astra | 4 | 1.4 min | 12 min | 0.1M | 0 |
| code-review / GPT 6.2 Astra | 3 | 4.3 min | 11 min | 2.4M | 129 |
| rubber-duck / GPT 6.2 Astra, Gemini 4 Carbon | 3 | 2.2 min | 7 min | 1.8M | 102 |
| general-purpose / GPT 6.3 Astra | 2 | 2.5 min | 3 min | 0.9M | 44 |

Roles:

- **Opus implementers:** the line chart prototype (43 min, 40M tokens, 201 tool calls), then the line chart (28 min), timeline (27 min), flame chart (33 min), warnings (16 min), a CI fix and the fixtures.
- **Sonnet researchers:** 5–16M tokens each.
- **Carbon reviewers:** read prose without tools, at 20–40k tokens each.
- **Astra:** code reviews and brainstorms.

7 subagents (the long implementers) compacted their own context, 11 times in all.

**What went well:**

- **The implementers' work shipped.** v0.1's charts were built in one ~2-hour stretch without input from Max (checkpoints 007–009).
- **Research became the record.** The research reports became `docs/research/2026-12-13-charts-in-nushell/reports/`.
- **Brainstorms got used.** The naming brainstorms produced the render-press name.
- **Reviews found real bugs.** For example: "The review found real edge cases" (12-19T07:08).
- **No output was discarded.** I found no subagent whose whole output was thrown away.

**Reusing running agents.** The 29 `write_agent` messages went to more than a dozen agents:

- **Review rounds:** 15 were second or third rounds of reviews.
- **Brainstorms:** 7 extended a brainstorm or passed Max's reactions on to the naming brainstorms (12-14T02:25–05:41).
- **Placeholder fixes:** 4 resent drafts that had been left out (section 2).
- **A missing rule:** an addendum to the line chart implementer: "Addendum to your brief … which I left out" (12-14T06:55).
- **An approval:** go-ahead for a Touch ID prompt (03:11).
- **A change of output:** telling a research agent to write its report to a file instead of returning it (03:00).

Keeping a reviewer across rounds was cheap, and it kept the reviewer's context.

**What went wrong:**

- **Placeholder prompts:** four prompts went out without their draft (section 2).
- **Subagents renamed the main session.** Three GPT 6.2 Astra subagents called `rename_chat` and renamed Max's main session: "Terminal query RFC" (12-19T08:08), "Review chart warnings" (08:41) and "Terminal query review" (09:15). The session is still listed under the last name, which makes it harder to find.
- **Synchronous research filled the main context.** After the three synchronous research agents returned their full reports, Max wrote "consider using it through an agent so you don't pull it all into your context?" (12-14T02:57) and "Consider using sub-agents for these aggressivly to save your own context" (02:59). The agent then told a running research agent to write to a file instead (03:00).
- **A brief that left out a rule:** the addendum above was a rule the agent had left out of the line chart implementer's brief.

**Nested chats.** None of the 14 local logs has a `create_session` or `send_message` call, so these logs don't show the nested-chat (child session) pattern directly. The closest evidence:

- **A second session in a sibling repo.** Max started the Home Assistant session himself (`89b02019`, Agents window `ee9dce91`, 12-19T05:25), in a worktree of the Home Assistant repo. He then asked the main session to review it (12-19T05:45): "Could you look at it's session for ways to improve things?"
  - The main session read the transcript with `get_session_context` (05:45:59) and had two rubber-duck agents review it. That produced 7 changes, all of which Max accepted (checkpoints 012–014).
  - Max talked to the Home Assistant session directly: 6 messages through 23:00. It stayed on one task, never compacted, and ran 3 reviews without tools.
  - Its one hiccup: Max's shell loaded the module from the main checkout rather than the worktree. Max: "Woops, forgot this was in a worktree" (22:57).
  - After the review, the main session didn't follow the Home Assistant session. Max carried the follow-up himself.
- **History lookups.** In `b2d26e05` (12-06T22:08), Max referred to a patch "the previous chat session mentioned". The agent found it in the other session's files within ~8 seconds and applied it.

When Max says child sessions have worked well for him (12-19T22:35), the experience most likely comes from the work sessions, which aren't stored locally. The local logs neither support nor refute it.

## 5. Max's corrections and frustrations about process

- **Context:** "Consider using sub-agents for these aggressivly to save your own context. I'd like to save your content window from details that aren't directly important" (12-14T02:59).
- **Security prompts:** "I had to resart VSCode: The first command you ran created a 'Screen recording' prompt, and the second one triggered another security warning…" (12-14T00:25).
- **Scope:** "I'm also a little worried that we might have locked-in MVP2 requirements a little too tightly" (12-14T02:49). "Built prototype (stop early if this starts getting large/complex)" and "Don't right code just yet" (from his plan, 12-14).
- **Pace:** "Let's fix that one and then pause" (12-14T08:48). "Commit and push. If I have feedback we can apply it in another commit" (12-14T06:26). "Commit 👍. I'll review when I'm back at my desk" (12-14).
- **Things missed:** "we forgot something important: a skill file!" (12-19T04:25). "Did we never figure out how to avoid this?" (12-19T07:18).
- **Ambiguous answers to numbered options:**
  - "1 + is chrono the right library here? What about jiff?" (12-19T06:35). The agent had to ask what "1" meant (06:44).
  - In `56b2cb3c`, "Let's just go with the simplier option 1" was followed a minute later by "Sorry, I meant option 2 😑" (11-24T20:53–20:54).
- **CI waits and staying in the loop:** the CI quote in section 3. "I'm not in the loop on our current testing approach, so go ahead and make changes as you see fit. For everything else, come up with a list for me to review" (12-19T20:45).
- **Overreach:** "Changes here will need to be broadly applicable—and not hardcode repo-specific things" and "Some of the stuff is pretty speculative?" (12-19T21:16). In other sessions: "This... is too much config 🫠" (`56b2cb3c`, 11-24T09:45) and "The ./scripts/ files seem overengineered?" (12-06T23:09).
- **Keeping track of state:** "Could you summarize the uncommited changes?", asked twice in 13 minutes (`56b2cb3c`, 11-24T20:43 and 20:56).
- **Direction for this research:** "be careful about anchoring on approaches built for older agents… or approaches that fully pull me out of the loop" and "I've had pretty good luck just tweaking my process to use child sessions more aggressivly, to preseve a manager/driver/orchastrator agent's context" (12-19T22:35).

Max often chooses the delegation himself. In 3 sessions he named the reviewer models, for example "Use GPT 6.2 Astra and Gemini 4 Carbon agents for review and brainstorming steps" (main session, 12-13), and "have Opus 5.5, Gemini 4 Carbon, and GPT 6.2 Astra agents do the same in parallel" (`56b2cb3c`, 12-02T06:18). I found no complaints about the agent overwriting his edits, and none about the granularity of its questions.

## 6. Session shapes across local sessions

| Session | Repo | Dates | Max's messages (+ answers) | Agent turns | Compactions | Subagents | Distinct tasks (~) | Agent response p50 / p90 |
|---|---|---|---|---|---|---|---|---|
| `255ef218` | render-press | 12-13 → 12-19 (~20 active h) | 50 (+22) | 1,992 | 31 | 62 | ~18 | 2.1 / 18.5 min |
| `56b2cb3c` | dotfiles → Home Assistant | 11-24 → 12-09 | 87 (+9) | 769 | 3 | 19 | ~10 | 1.1 / 10 min |
| `41057de7` | blog (rewrite) | 11-19 → 11-27 | 11 (+1) | 632 | 1 | 24 | ~4 | 24 min / long |
| `2437f012` | dotfiles (review) | 10-01 → 10-18 | 15 | 234 | 0 | 0 | ~5 | 5.8 / 37 min |
| `ed8281d9` | dotfiles (log script) | 10-18 → 11-15 | 15 | 239 | 0 | 0 | ~4 | 6.4 / 29 min |
| `b2d26e05` | blog (router) | 11-27 → 12-06 | 10 (+1) | 137 | 0 | 1 | ~6 | 1.6 / 11 min |
| `89b02019` | Home Assistant (uptime chart) | 12-19 | 6 | 97 | 0 | 3 | 2 | 1.7 / 10 min |
| `8135e56e` | Home Assistant (button) | 12-13 | 2 (+1) | 27 | 0 | 1 | 1 | |
| `9206943a` | dotfiles (Nushell update) | 12-06 | 1 (+1) | 31 | 0 | 1 | 1 | |
| 5 others | dotfiles, chat | various | 1–2 each | 2–16 | 0 | 0 | 1 | |

Dates run from Max's first message to his last; some logs have later resume events. Response times run from each message from Max to the agent's last reply before his next message.

**Long multi-task sessions compared with short single-task ones:**

- **Forgetting.** The two long sessions on long-context (`56b2cb3c` and `41057de7`) compacted only 1–3 times over weeks, and I found no forgetting-related corrections in them. The main session's slips (section 1) all came after its limit dropped to 200k. The evidence points at the context limit, not at the number of tasks.
- **Staying in the loop.** In the long Q&A-style session (`56b2cb3c`), Max kept up by asking for summaries. In the long autonomous session (the main one), he fell behind on some areas, such as the testing approach, and on old findings, such as the blur.
- **Names stop describing long sessions.** `56b2cb3c` moved its work from dotfiles to a new Home Assistant repo (11-24T21:22) but stayed one session, still named for its first task. The main session carries a name a subagent gave it.
- **Short sessions need Max to carry context.** Max pasted one session's findings into another (`2437f012`), pointed at "the previous chat session" (`b2d26e05`), and asked the main session to review the Home Assistant session. Each handoff worked when there was something concrete to pass, such as a file, a patch or a transcript.
- **Cost.** By its latest snapshot, the main session had used 750 premium requests and `56b2cb3c` 927, against 1–150 for the short sessions.

## 7. Cost signals

- **Main session totals**, cumulative and including subagents: 750 premium requests, and 2.8×10¹³ nano-AIU (the log's unit). That compares with 1.9×10¹³ for `56b2cb3c`, 1.1×10¹³ for `41057de7` and 0.09×10¹³ for the Home Assistant session.
- **Main thread tokens:** 303M cache reads, 13.1M cache writes, 2.2M output and ~4k uncached input.
- **Subagent tokens:** 205M cache reads, 5.7M cache writes, 2.1M output and 1.4M uncached input.
- **Tokens by subagent role:**
  - Opus implementers: 115M (~56%).
  - Sonnet researchers: 84M (~41%).
  - The 25 Carbon prose reviews: 2.0M (~1%), at ~20–40k each.
- **Compaction:** each one read ~162k tokens and wrote ~6k, so the 31 used ~5M input tokens, about 1.5% of the main thread's. Compaction itself is cheap in tokens. Its cost is the lost detail and the ~4 re-reads that follow each one.
- **Context size over time:** the context grew to 867k by 12-14T04:29 on long-context. After that it went up and down between ~55–67k after each compaction and ~164–183k before the next.

## What this suggests

1. **The context limit, more than session length, caused the forgetting.** After the main session dropped to a 200k limit, it compacted about every 14 active minutes. A report Max was reading fell out of the agent's context within about an hour, and ~4 files were re-read after each compaction. Long sessions on the long-context tier compacted only 1–3 times in weeks. A coordinator needs the largest context available, with bulky detail kept out of it.
2. **Background delegation worked, and its failures were mechanical.** Opus implementers built v0.1 unattended in ~2 hours. Reviews without tools cost ~1% of tokens and found real problems. Reusing a reviewer with `write_agent` across rounds was cheap. What went wrong was preventable: four prompts went out with a placeholder, subagents renamed the main session, and synchronous research reports flooded the main context. Nested chats were never used in these logs, so the child-session idea is supported only by analogy, through background subagents and one manual review of a sibling session.
3. **Facts that must last belong in files, not checkpoints.** The cause of the blur survived in a research doc. The year-2255 caveat existed only in the transcript and needed a history search. Checkpoints keep current state and conventions well, but collapse older history to a line. Handoffs between sessions worked whenever there was a file, patch or transcript to point at.
4. **Some waiting could be cut.** About 113 minutes of blocking waits came in ~20 active hours: 62 minutes on CI, 40 on reviews and ~8 on synchronous agents. Pure waiting made up ~15% of Max's long waits for an answer. The turns that returned control at once and resumed on a notification didn't block Max at all.
5. **Max stays in the loop through decisions and summaries, not by watching.** He asks for lists to review, summaries of uncommitted changes, and commits he can review later. He fell out of the loop where nothing summarized a topic for him: the testing approach and the old blur finding. Numbered multiple-choice questions twice produced ambiguous answers.
