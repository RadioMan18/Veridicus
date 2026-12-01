# Changelog

Notable changes to Veridicus, newest first. Versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.3] — 2026-12-01

A failure in the `/apply` pipeline can no longer be mistaken for a finished letter, and an honest draft is no longer discarded because the retry came back worse.

### Fixed

- **A generation that produced nothing no longer reports success.** With an empty claims ledger, or a reply that came back blank, the skill result used to travel as a finished document: the record said the materials were generated and a PDF was compiled from nothing. The run now stops at the stage that failed, names the reason, and leaves the application in review with no PDFs written.
- **An honest first draft survives a bad retry.** Any honesty defect in the retry — a leftover `[Your Name]`, a copied prompt section — stopped the apply before the selector could fall back to a first draft that was complete and grounded. The selector now decides: an honest draft ships, and the run fails only when neither draft can, naming the defect that actually failed.
- **No letter prints an invented recipient.** `Unknown`, `Unknown Company` and an empty employer now mean "the posting named nobody": the recipient block is omitted and the letter opens `Dear Hiring Team,`, with an advisory finding so the review screen says why the letter is generic.
- **Contact lines reach the letterhead.** A master resume that opens with a bold name instead of a `#` heading no longer loses its e-mail, phone and profile line; up to three contact lines are printed under the name, and a letter gets exactly one greeting however it opens.
- **A template refresh cannot abort a generation.** A read-only or OneDrive-locked template file is skipped rather than fatal, an upgraded template keeps its previous copy and says where it is, and generation continues from the template already on disk.
- **A workspace created before the rename is merged, not ignored.** When `Documents/Veridicus` and `Documents/CareerOS` both exist, applications, the CSV, the daily log, customised templates, the key and the database are copied across where the new workspace lacks them — never overwriting — and the import is recorded in the daily log and listed in Settings.
- **A thinner retry no longer displaces a fuller draft**, and a letter under the template's 330-word floor is reported as thin instead of passing as the full shape.

### Changed

- Fact-check coverage is advisory. A letter can never quote every confirmed claim, so "this claim was not used in this document" was failing every real letter; only the blocking classes fail a report now.
- The provenance line in the application detail describes the document on screen — model, digest and template version from the same record — and a run that stopped reads as an error in the badge and the footer instead of an advisory warning.

## [1.0.2] — 2026-11-17

This release replaces the 1.0.1 installers. The application binary changed, so it is a patch bump rather than a re-upload of 1.0.1.

### Fixed

- **ODT export now writes a valid OpenDocument 1.2 document.** `content.xml` was rooted at `<office:document>` instead of `<office:document-content>`, `mimetype` was deflated along with every other part instead of being the first stored entry, the manifest listed no content parts, and the styles used elements that are not in the ODF schema. Readers that validate the container — odfpy among them — reported a document with zero paragraphs, so a resume exported as ODT opened empty even though the text was in the archive. The package now follows ODF 1.2 §3.2, and an exported ODT round-trips through the importer.
- Reading and writing DOCX and ODT moved from `zip` 0.6 to 9.6.1, which clears the `zip` advisories Dependabot reported, including `GHSA-m665-v7pm-7grj` (patched in 9.0.5). Veridicus never called `extract` or `ZipStreamReader`, so the critical path was unreachable, but the crate is now on a patched line.

### Changed

- Frontend dev tooling: Vite 7.3.8, `@vitejs/plugin-react` 5.2.0 and Vitest 4.1.12, which clears the npm advisories without jumping to Vite 8. Nothing in the shipped UI changes.
- The Rust suite is now 210 tests, including DOCX and ODT export/import round trips and a container test for the ODT package.

## [1.0.1] — 2026-11-11

The GitHub release for this version was withdrawn on 2026-11-17, because 1.0.2 replaces both installers. The tag remains, so the source is still there, but there is no download.

### Fixed

- `/bullets` no longer reads a claim citation as a metric. A draft that cited a claim as `[9abc6037-707e-4531-a654-5947e610666c]` had those digits counted as unbacked numbers, so a correctly grounded bullet was blocked. Citations are now stripped before numbers are compared, and are no longer shown in the rewritten bullet.
- A rewrite must stay on the original bullet's subject. A model that answered a different bullet — replacing a retention achievement with an unrelated, individually grounded claim — used to pass as `rewritten`; it is now refused with `needs_human_input`, because the candidate would be shown a sentence about a different achievement.

### Added

- `src-tauri/eval/demo-bullets.json`, a checked-in model draft used when `VERIDICUS_DEMO_BULLETS` points at it, so the blocked-claim flow can be reproduced for screenshots and recordings without depending on a local model's output. The fixture still passes through every classifier, so it cannot fake a pass the guards would refuse.
- `docs/demo/` with the `/bullets` clip, the blocked-and-rewritten still, the Review claims step and the dashboard, used by the README and the user guide.
- Tests for citation stripping, off-subject rewrites and fixture parsing; the suite is 207 tests.

## [1.0.0] — 2026-11-10

The GitHub release for this version was withdrawn on 2026-11-11, because both installers carried the two `/bullets` defects fixed in 1.0.1. The tag remains, so the source is still there, but there is no download.

### Added

- First public release: Tauri 2 desktop app with a SQLCipher-encrypted claims ledger, the `/apply` pipeline, interview practice, application tracking and the honesty guardrails that ground generated documents in confirmed claims.
- MSI and NSIS installers. Neither is code-signed, so Windows SmartScreen warns on first run.

[1.0.3]: https://github.com/RadioMan18/Veridicus/releases/tag/v1.0.3
[1.0.2]: https://github.com/RadioMan18/Veridicus/releases/tag/v1.0.2
[1.0.1]: https://github.com/RadioMan18/Veridicus/tree/v1.0.1
[1.0.0]: https://github.com/RadioMan18/Veridicus/tree/v1.0.0
