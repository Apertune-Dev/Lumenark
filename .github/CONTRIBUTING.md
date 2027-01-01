# Contributing to Lumenark

Thank you for helping improve Lumenark. We welcome testers, coders, documentation
writers, designers, and community support volunteers. You do not need to write Rust
code to make a useful contribution.

## Ways to contribute

### Test the application and report bugs

- Build and run Lumenark with `cargo run -p lumenark-app`, or test a development
  package using the [manual release checklist](../docs/release-checklist.md).
- Help cover Linux, Windows, and macOS, different GPUs, RAW and other image
  formats, cameras, import/export workflows, and accessibility or keyboard use.
- Report reproducible problems with the [bug report template](https://github.com/Apertune-Dev/Lumenark/issues/new?template=bug_report.md).
  **Report a problem…** in the menu of Lumenark collects the version, system, GPU,
  and log for it. Add the installation method, exact steps, and expected and
  actual behavior.
- Use copies of photos and catalogs for data-safety testing. Never use your only
  copy of irreplaceable files for a potentially destructive test.

For more details in the log, start Lumenark with `RUST_LOG=debug`, for example
`RUST_LOG=debug cargo run -p lumenark-app`. The logs of the last sessions are in the
folder `logs` of its local data (Linux: `~/.local/share/lumenark/logs`).

### Write code and tests

- Pick an unassigned issue, or discuss a larger idea before starting work.
- Read [the architecture](../docs/architecture.md), the
  [architectural decisions](../docs/decisions/README.md), and the
  [repository conventions](../AGENTS.md).
- Follow the spec-driven workflow for features: an approved specification or
  active [OpenSpec](https://openspec.dev) change is required before implementation.
- Create a dedicated branch from an up-to-date `main`, keep the change focused,
  and add or update tests for behavior you change.
- Open a pull request that explains what changed, why, and how you verified it.

### Create and improve documentation

- Correct inaccurate or outdated material, clarify installation and usage,
  write tutorials, improve examples, or suggest better issue and PR guidance.
- Open an issue describing the page and suggested improvement, or submit a
  documentation pull request directly. Small, focused corrections are welcome.
- Documentation, examples, templates, and mockups are contributions too; the
  license grant below applies to them.

### Support other users and help with triage

- Answer questions in [Discussions Q&A](https://github.com/Apertune-Dev/Lumenark/discussions/categories/q-a)
  and link to relevant documentation when possible.
- Reproduce bug reports, add missing environment details, identify duplicates,
  and help keep issue discussions constructive.
- Improve FAQs, troubleshooting guides, and onboarding material based on
  questions you see.
- Welcome newcomers, but do not promise that a feature or fix will be accepted
  or scheduled. Direction and priority questions belong to the maintainers.

### Contribute design and UX ideas

- Propose workflow and interface improvements in
  [Discussions → Ideas](https://github.com/Apertune-Dev/Lumenark/discussions/categories/ideas).
- Use the HTML sources in [`mockups/`](../mockups/) for interface proposals when
  useful, and include screenshots or a mockup in the pull request.
- Explain the user problem and workflow, not only the desired visual treatment.

## Create issues and join discussions

Before posting, search existing issues and discussions and check the
[roadmap](../docs/roadmap.md) and [specifications](../openspec/specs/) to avoid
duplicates.

| What you need | Where to go |
|---|---|
| Report a suspected security vulnerability | [GitHub private vulnerability reporting](https://github.com/Apertune-Dev/Lumenark/security/advisories/new), following the [security policy](../SECURITY.md) |
| Report a crash, incorrect behavior, or data-safety problem | [New bug report](https://github.com/Apertune-Dev/Lumenark/issues/new?template=bug_report.md) |
| Propose a feature or improvement | [New feature request](https://github.com/Apertune-Dev/Lumenark/issues/new?template=feature_request.md) |
| Ask for help using Lumenark | [Discussions Q&A](https://github.com/Apertune-Dev/Lumenark/discussions/categories/q-a) |
| Discuss a possible feature before writing a formal request | [Discussions → Ideas](https://github.com/Apertune-Dev/Lumenark/discussions/categories/ideas) |
| Chat about the project or community | [Discussions → General](https://github.com/Apertune-Dev/Lumenark/discussions/categories/general) |
| Share a workflow, script, plugin, or other thing you made | [Discussions → Show and tell](https://github.com/Apertune-Dev/Lumenark/discussions/categories/show-and-tell) |

For feature requests, describe the user problem and workflow first, then the
proposed solution and alternatives. For bugs, include reproduction steps and
environment details rather than only a screenshot.

Do not post API keys, tokens, passwords, private photographs, catalogs, or other
personal data. Remove private paths and identifying information from logs. If a
report needs sensitive material, wait for a maintainer to arrange a safe handoff.

## Project direction and decisions

Lumenark is developed in the open, and maintainer decisions should be explained
and documented. Community discussion is valuable, but the project is not governed
by majority vote.

The **repository owner has final authority** over project direction, roadmap
priorities, specifications, architectural decisions, and whether contributions
are accepted and merged. Maintainers may delegate reviews and day-to-day triage.
Discussions, comments, and polls advise those decisions; they do not override
them. Significant decisions should be recorded in the relevant OpenSpec change,
architectural decision record, or roadmap entry.

## Contribution workflow

1. **Coordinate.** For a feature or significant redesign, discuss it first and
   create or update the required OpenSpec change. Small fixes, tests, and
   documentation corrections can usually go directly to a focused pull request.
2. **Branch.** Create a dedicated `<type>/<description>` branch from an
   up-to-date `main`, following [the branch naming rules](../AGENTS.md). Never
   commit directly to `main`.
3. **Implement.** Follow the existing architecture and ADRs. Keep original photo
   files unchanged, protect user privacy, and identify any third-party material.
   If you change the structure of the database, follow
   [Changing the database](../docs/architecture.md#changing-the-database), because
   repairing a damaged catalog depends on it.
4. **Verify.** Run the applicable checks and any useful hand testing. Repository
   changes are expected to pass:

   ```bash
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace --all-targets
   python3 scripts/check_docs.py
   ```

   If users can see or touch the change, use the app as they would, with the rows of the
   [feature map](../docs/feature-map.md) that it concerns. AI agents follow
   [Done means proven](../AGENTS.md#done-means-proven). If you cannot run a check, say so in the pull request rather than claiming it
   passed.
5. **Submit a pull request.** Link the issue or specification, summarize the
   change, list the checks and hand testing performed, and include screenshots
   for user-interface changes. Update `docs/dependencies.md` and the generated
   `NOTICE` when dependencies or bundled assets require it.

Maintainers may request changes or decline a contribution. Feedback on the code
or proposal is intended to improve the project, not to judge the contributor.

## Contribution license grant

Lumenark is distributed under the [Apache License, Version 2.0](../LICENSE).

By committing your original material to this repository or offering it through a
pull request, **you agree that your contribution is licensed under Apache-2.0**.
You grant the project and its users the rights to use, reproduce, modify,
distribute, and sublicense that contribution under those terms. This applies to
code, tests, documentation, templates, images, and other original material in the
commit or pull request. No separate CLA signature is required.

You confirm that you own the material or have permission to submit it and grant
these rights. This is a license grant, **not a transfer of copyright ownership**.
Third-party material remains under its original license; identify its source and
license, ensure that you may redistribute it, and follow the project's
[dependency policy](../docs/dependencies.md) and [notice rules](../docs/licensing.md).

## Community expectations

Be respectful, constructive, and welcoming. Critique ideas rather than people,
assume good faith, and help keep discussions useful for others. Harassment,
private-data exposure, and deliberately unsafe instructions are not acceptable.
