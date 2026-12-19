# Research brief: organizing agent sessions

This is the request behind the findings in [README.md](./README.md).

render-press has been built mostly in one long agent session in VS Code's
Agents window: 30 checkpoints over 6 days. That session planned the work,
wrote the RFCs and code, and coordinated subagents, nested chats and reviews.
Find out how to organize sessions so that an agent keeps the whole picture and
Max stays in the loop, without holding back what current models can do.

## Constraints

- **Don't anchor on scaffolding built for older models**, such as loops that
  re-prompt an agent until it finishes, or elaborate prompt engineering.
  Current models handle long tasks without help.
- **Keep Max in the loop.** He reviews plans, accepts RFCs and looks at
  results. Approaches that take him out of the loop entirely are out of scope.
- **Prefer something light:** a small change to the current setup that fixes
  the problems we see. Say so if the evidence shows something more structured
  is needed.
- Max has had good results from using nested sessions more, so that a
  coordinating agent keeps the whole picture. Test that idea rather than
  assume it.
- Recommendations must work in any repository, not only this one.

## Questions

1. **What goes wrong now?** Use this session's history and Max's other
   sessions: what was lost when context was compacted, what was repeated,
   where the agent or Max waited, and where a subagent or nested chat helped
   or hurt. Count where you can.
2. **What can the tools do?** For each way to split work in the Agents window
   and Copilot CLI, such as subagents (sync or background, one turn or
   several), nested chats, independent sessions, worktrees, checkpoints, the
   session store and memories: what does it cost, what context does it keep or
   lose, and can Max talk to it directly?
3. **What do others do?** How do people who work with current models on long
   tasks organize sessions in 2026? Keep practices that suit recent models and
   keep a person in the loop apart from older scaffolding and fully autonomous
   setups.
4. **What are the options?** From small changes, such as when to start a new
   session, what to hand to a nested chat, and how a coordinator keeps track
   of them, to more structured setups. Give the trade-offs of each.
5. **What do you recommend?** One recommendation, and a small experiment to
   try it on the next piece of work.
