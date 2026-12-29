# Origin of translations

The project owner simplified these rules on 2026-12-29 (ADR-066). Before, separate approvals of safety, rights, and quality
with a hash for every version of a file were needed.

- `docs/translating.md` has the rules for translators and AI agents, and the table with the origin of each shipped language
- The tests check every file in `crates/lumenark-app/src/locales/`
- The project owner accepts a language by merging it
- A review by somebody who speaks the language well only changes its label. An AI agent never sets it

Translations are distributed under the license of the project. They are made from the English texts, without data of users.
