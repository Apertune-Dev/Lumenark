@AGENTS.md

# Claude Code

Project rules live in `AGENTS.md`, imported above, so that every agent shares
them. Add only Claude-specific instructions here.

- `mockups/` and `docs/feature-comparison.md` are large reference files. Read them
  only for UI or feature-parity work.
- On Linux, you can see and use the app with the skill `try-app`, also in the
  cloud. Tell the user what to verify by hand only for what it cannot show.
- Start the agents for "Done means proven" in `AGENTS.md` without asking. Before
  the one for `review-change`, run the skill `/code-review` on the branch, and
  give its findings to that agent to check.
