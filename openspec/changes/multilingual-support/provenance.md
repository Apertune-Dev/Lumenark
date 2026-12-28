# Translation catalog provenance

## Provider and agent instructions

The AI catalog provider is **the AI agent that produces the new text needing translation**. This is a provenance identity, not a blanket approval of output rights, quality, native review, or technical validation.

Every AI agent asked to create or modify translation text or catalog metadata MUST include the following in its final report so the parent session can record the batch and artifact version below:

- a unique batch ID and the producing agent's name and role;
- its model and version, or an explicit `not exposed by the runtime` marker;
- the generation date;
- the immutable source-message revision (Git commit and registry/catalog hash);
- the artifact version, catalogs, and message IDs produced or changed, with a new SHA-256 hash for every changed `.ftl` file;
- confirmation that no private user data, secrets, photos, catalogs, or other confidential input was sent to or used by a provider;
- the authoritative output-terms document and version, plus the redistribution/commercial-output rights actually reviewed.

The producing agent MAY create only `ai-assisted + unreviewed + unvalidated` output. It MUST NOT mark its own output as native-reviewed, technically validated, or licensing-approved. An independent safety validator records technical validation, an independent rights reviewer approves distribution, and a native reviewer changes review status; each records identity and date. A missing model/version or unclear output/redistribution rights leaves the batch **blocked from bundling**.

Every content or status transition, including changing `review` or `technical` in a file header, creates a new artifact version and a new SHA-256 for every changed file. Approvals never carry over implicitly to different bytes. After the last status edit, independent safety validation and rights approval MUST reference the exact final artifact-version hashes before those bytes are promoted or replaced in the bundled directory. The version log records the prior hash, new hash, reason, actor, and date for every transition.

Unapproved producer output SHALL remain outside `crates/lumenark-app/src/locales/` and outside source archives. Only an artifact version with recorded rights approval and independent safety validation of its exact final hash may be promoted into the bundled catalog directory. Catalogs remain labeled **AI draft — unreviewed** until the independent gates explicitly change their status.

All catalog files are untrusted input, including AI-produced files. They must pass the validation in `design.md` and `specs/ui-framework/spec.md` before integration. An agent must not bypass validation, silently clean malicious text, or represent rejected content as safe.

## Batch record

| Field | Required record |
|---|---|
| Batch ID / catalogs / message IDs | Unique batch identity and exact scope of the produced text |
| Producer | Producing AI agent name and role |
| Model / version | Exact identity, or `not exposed by the runtime` (bundling blocked until resolved) |
| Generation date | UTC date of the batch |
| Source revision | Immutable Git commit and registry/catalog hash used as the translation source |
| Artifact versions | Every `.ftl` path, artifact version, and SHA-256 linked to the batch ID; each transition records prior hash, new hash, reason, actor, and date |
| Privacy | Confirmation and review that no private/confidential data was used or sent |
| Output terms | Authoritative terms document, version, and source for the producing model/provider |
| Rights review | Independent reviewer, date, exact final artifact hashes, and redistribution/commercial-output result; unclear rights block bundling |
| Distribution license | License under which the draft catalog is distributed |
| Safety validation | Independent validator, date, exact final artifact hashes, and safety/registry/argument/plural/select/script/direction/fallback results after the last status edit |
| Native review | Independent native reviewer and date, or `pending`; never self-approved |
| Status | `blocked`, `producer output — unvalidated`, `validated — not bundled`, `bundled — AI draft`, or later independently reviewed state |

## Current batches

No production non-English translation batch has been generated or bundled yet. The English source catalog and UI-message migration are still in progress. Consequently there is no AI catalog output rights approval to record, and the production-catalog tasks in `tasks.md` remain open.

The provider policy above was supplied by the user on 2026-12-28. It governs every later batch; it does not itself approve any model's output terms or any catalog for bundling.
