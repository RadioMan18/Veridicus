# Cover-Letter Path — Hardening & Bug-Fix Plan

Tracks the fixes for the QA review of the `/apply` cover-letter pipeline (findings 1–17).
Baseline at time of review: `cargo test --bin veridicus` → **210 passed, 0 failed**, i.e. every
item below is currently uncovered by the suite.

- **Scope:** `src-tauri/src/skills.rs`, `orchestrator.rs`, `workspace.rs`, `fact_check.rs`,
  `src/components/ApplicationDetail.tsx`. No schema changes, one new read-only command
  (`skill_context_requirement`, for the context-setting hint), no UI redesign.
- **Out of scope:** prompt/voice tuning of the letter template, model selection, recruiter
  review, packaging (`pack.rs`), ODT/DOCX export.
- **Line references** are from the review and will drift as edits land — treat them as
  anchors, re-locate by symbol name.

**Status (Batches A–C):** WP-1 to WP-6 are implemented and everything is green:
`cargo test --bin veridicus` → **235 passed, 0 failed** (210 baseline + 25 new),
`cargo clippy --bin veridicus -- -D warnings` exits 0, `npm run build` succeeds and
`npx vitest run` → 34 passed. The finding-by-finding review is done: all 17 findings are closed,
none deferred (see Final closeout). Only the manual `/apply` smoke run is still open.

---

## How the work is grouped

Findings share code paths, so they are bundled into **6 work packages** delivered in **3 build
batches**. Each batch compiles and tests once.

| Batch | Work packages | Findings closed | Primary files | Verify once with |
| --- | --- | --- | --- | --- |
| **A** | WP-1 Generation contract · WP-2 Draft-selection gate · WP-3 Prompt budget | 1, 2, 6, 10, 12, 13, 14, 15, 16 | `skills.rs`, `orchestrator.rs` | `cargo test --bin veridicus` |
| **B** | WP-4 Letter furniture · WP-5 Template & workspace robustness | 3, 5, 7, 8, 9 | `skills.rs`, `workspace.rs` | `cargo test --bin veridicus` + one manual `/apply` |
| **C** | WP-6 Reporting & UI accuracy | 11, 17 | `fact_check.rs`, `ApplicationDetail.tsx` | `cargo test` + `npm run build` + `npx vitest run` |

Batch A and B both edit `skills.rs`; if they are done back to back, only run the Rust suite
once at the end of B (note it in the PR). Batch C is independent and can run in parallel by a
second contributor.

**Ordering rationale**

1. WP-1 first: it turns silent failures into visible ones, so every later fix is verifiable.
2. WP-2 next: it is the change most likely to remove the user-reported error, and its tests
   depend on WP-1's error plumbing.
3. WP-3 rides along (same function, same prompt assembly) at no extra compile cost.
4. WP-4/WP-5 are output-quality and environment robustness — they cannot fail the apply once
   WP-1/WP-2 are in, so they are safe to ship after.
5. WP-6 is cosmetic/telemetry accuracy and touches no generation logic.

---

## Progress dashboard

| Work package | Findings | Status | Tests added |
| --- | --- | --- | --- |
| WP-1 Generation contract & failure surfacing | 1, 12, 15 | ✅ Done (Batch A) | 4 |
| WP-2 Draft-selection gate | 2, 6, 10, 13, 14, 16 | ✅ Done (Batch A) | 7 |
| WP-3 Prompt budget vs `num_ctx` | 4 | ✅ Done (Batch A) | 4 |
| WP-4 Letter furniture & recipient | 3, 5, 9 | ✅ Done (Batch B) | 5 |
| WP-5 Template & workspace robustness | 7, 8 | ✅ Done (Batch B) | 3 |
| WP-6 Reporting & UI accuracy | 11, 17 | ✅ Done (Batch C) | 2 |

---

## Batch A — Rust generation core

> Files: `src-tauri/src/skills.rs`, `src-tauri/src/orchestrator.rs`. Compile once at the end.

### WP-1 · Generation contract & failure surfacing  *(closes 1, 12, 15)*

**Why first:** `execute_skill` can return `Ok(success: false)` with an empty document, the
orchestrator stores it as a result, compiles a blank PDF and reports `success = true`. Until
that is fixed, no other letter bug can be distinguished from "the model was bad".

- [x] Make the failure contract explicit: either return `Err(error_message)` from
      `execute_skill` for the no-claims case, or add a coarse `SkillExecutionResult::is_failure()`
      helper and check it at every call site. Prefer `Err` + a non-fatal caller policy (see next
      item) so `success:false` can no longer be mistaken for output.
- [x] In `execute_apply_workflow`, stop treating `Ok(r)` as automatically usable:
      - [x] resume stage (`orchestrator.rs:584`) — on failure, emit the `resume` stage as
            `failed` with the real reason and abort **before** the letter stage.
      - [x] letter stage (`orchestrator.rs:613`) — on failure, emit the `letter` stage as
            `failed`, set `result.error_message`, and keep the application record in
            `PENDING_REVIEW` (do not skip the record or the CSV row).
- [x] Never compile a document whose `markdown_output` is empty: guard inside
      `compile_document` (`orchestrator.rs:~1180`) so a blank PDF cannot be produced, and treat
      it as a stage failure with a readable message.
- [x] Re-read `SkillExecutionResult.error_message` in the UI/result path so the user sees the
      reason instead of "Materials generated" over an empty letter.
      (`ApplicationDetail.tsx:400-410` footer + the success badge.)
      *No component change was needed:* the footer already renders `error_message`, and the stage
      now reports `success = false`, which flips the badge — so the reason is visible without a
      second place to drift.
- [x] Rename the error prefix: `{skill.name} generation failed validation…` renders as
      *"Cover Letter Generator generation failed…"* (`skills.rs:1806`, `1863`). Use the skill
      id with a stable label, e.g. `cover-letter generation failed validation…`, so support can
      grep the log.
- [x] Fix `attempts[kept_attempt].kept` inference (`skills.rs:~1851`): compare indices from
      `letter_draft_to_keep`/`resume_draft_to_keep` (return `(draft, index)` or a small enum)
      instead of `draft == retried_output`, which mislabels the kept attempt when both drafts
      are identical.

**Acceptance criteria**

- Empty ledger + `/apply` → stage `resume` shows failed with *"No confirmed claims found in
  ledger. Complete setup wizard first."*, no PDFs are written, `success = false`.
- No code path can reach `compile_document("")`.
- Audit `generation_usage` marks the attempt that was actually used.

**Tests**

- [x] `empty_ledger_problem_is_an_error_not_an_empty_document` and
      `a_skill_result_without_a_document_fails_the_stage` (skills level: the no-claims branch is
      an error; orchestrator level: `success == false`). *Planned as one test,
      `an_empty_ledger_fails_the_stage_instead_of_succeeding`; split across the two layers.*
- [x] `a_blank_document_is_never_compiled`.
- [x] `the_kept_attempt_matches_the_draft_that_shipped` (two identical drafts). *Planned as
      `the_kept_attempt_is_the_one_that_was_returned`.*

### WP-2 · Draft-selection gate  *(closes 2, 6, 10, 13, 14, 16)*

**Why second:** the single most likely cause of the reported error. `skills.rs:1800-1813`
hard-fails on any honesty defect in the retry **before** `letter_draft_to_keep` can fall back to
a shippable first draft, so an honest letter is discarded and the apply stops.

- [x] Move the retry's `honesty_problem_with(…, false)` check **into**
      `letter_draft_to_keep` / `resume_draft_to_keep` instead of returning `Err` first
      (`skills.rs:1800-1813`). Both selectors already model "which draft can ship"; make them
      the single decision point:
      - [x] an honest first draft is returned even when the retry has placeholders or echoes;
      - [x] only when **neither** draft is shippable does `execute_skill` return `Err`;
      - [x] `resume-tailor` keeps its current behaviour (structure repairs still apply).
- [x] Keep the truncation rule as-is (a truncated retry with a finished first draft keeps the
      first draft), and keep `limit_problem` as the reason when both are truncated.
- [x] Enforce a floor length on the **kept** draft, not just the first: a 50-329 word letter
      currently ships (`skills.rs:814-822` with `enforce_length = false`). Minimum: keep the
      existing 50-word hard floor for survival, but do not silently accept a retry that is
      shorter than the draft it replaces, and add an advisory guardrail finding
      (`letter_under_length`, non-blocking) so the review screen states the letter is thin.
      *Landed as:* `COVER_LETTER_MIN_WORDS = 330` (shared by the retry gate), a non-blocking
      `letter_under_length` finding in `guardrails::evaluate_document_with_base`, and
      `a_thin_letter_is_reported_without_blocking`. This surfaced a stale fixture the review
      missed: `eval/guardrails.json`'s "clean letter" was 10 words long.
- [x] Report the *actual* rejected defect at `skills.rs:1860-1870`: build the message from the
      first draft's problem **and** the retry's problem (or from the selector's reason), never
      defaulting to "does not cite specific confirmed evidence" when the retry was grounded.
- [x] Extend `PLACEHOLDERS` (`skills.rs:761-780`) with the variants models actually emit:
      `[your name]`, `[name]`, `[role]`, `[title]`, `[company]`, `[recipient]`, `[address]`,
      `[phone number]`, `[email address]`, `[linkedin profile]`. Derive the list from a small
      regex over `\[[^\]\n]{2,40}\]` instead of literal strings so new variants are caught, and
      exempt the bracketed *claim id* form the ledger itself uses.
- [x] Replace `has_prompt_section`'s exact-line equality (`skills.rs:746-760`) with a
      ratio/prefix test over the same markers, to stop false positives on a legitimate line
      that is exactly `Output` or `Quality standards` while still catching real prompt echoes.
- [x] Drop the unused `output` parameter from `claim_is_cited` (`skills.rs:990`) — compiler
      warning today, latent slicing hazard tomorrow.

**Acceptance criteria**

- A run whose first draft is honest and grounded, and whose retry came back with `[Company
  Name]`, ships the first draft and **does not** error.
- Both-draft failure still errors, with a message naming the defect(s) that actually failed.
- No letter under 330 words can be marked as meeting the template shape without an advisory
  finding in the guardrail report.

**Tests** (extend `skills::grounding_tests` / `skills::tests`)

- [x] `a_placeholder_bearing_retry_falls_back_to_the_honest_first_draft`
- [x] `an_echoing_retry_falls_back_to_the_honest_first_draft`
- [x] `two_unshippable_drafts_report_both_reasons`
- [x] `a_short_retry_does_not_replace_a_longer_grounded_draft`
- [x] `bracketed_claim_ids_are_not_placeholders`
- [x] `a_letter_line_naming_output_is_not_a_prompt_echo` (false-positive regression)

### WP-3 · Prompt budget vs `num_ctx`  *(closes 4)*

**Why here:** same function (`execute_skill` prompt assembly) and no extra compile — but it is a
behaviour change for users who lowered the context setting, so it needs its own test.

- [x] Add a prompt-size guard before the model call: estimate bytes→tokens for
      `system_prompt + source_material` and compare against
      `num_ctx - reply_tokens` with headroom. Reuse the approach in
      `recruiter_review::prompt_caps` (`recruiter_review.rs:500`) rather than inventing a second
      policy. *Landed as* `prompt_byte_budget` / `fit_prompt_caps` in `skills.rs`, with the same
      `BYTES_PER_TOKEN = 3` and 10% headroom the recruiter review uses.
- [x] When the prompt would overrun: trim the **job description** first (already capped at
      `MAX_JD_PROMPT_BYTES`), then the master resume, never the system prompt; carry the
      omission into `SkillExecutionResult` (`jd_truncated` already exists — add
      `prompt_trimmed` / a note) and into the guardrail findings. *Landed as*
      `assemble_source_material_capped`, `SkillExecutionResult.prompt_trimmed`, and a
      non-blocking `prompt_trimmed` finding beside `posting_truncated` in the orchestrator.
- [x] Fail loudly when even the template + claims cannot fit: an explicit `Err` naming the
      required context ("raise the context setting to at least N") instead of a silent
      head-truncated prompt that fails validation three stages later. *Landed as*
      `context_problem`, which rounds the requirement up to a 1,024-token step the user can type
      into the setting.
- [x] Add a settings hint in `OllamaSettings` when the configured `num_ctx` is below the
      computed minimum for the current resume + ledger (read-only warning, no auto-change).
      *Landed as* `skills::context_need` plus the `skill_context_requirement` command, which
      ask `fit_prompt_caps` itself rather than estimating again, and report both the failing
      threshold and the size that keeps the resume whole; `OllamaSettings` compares the value
      being typed against them and only warns — nothing is rewritten. The command reads the
      skill templates already on disk and returns no hint when they are missing, so opening
      settings never creates or upgrades a template either.

**Acceptance criteria**

- Lowering `num_ctx` to 8192 with a 30 KB resume produces an explicit, actionable error — not
  "generation failed validation after retry".
- At the default 24,576 the behaviour for letter and resume is unchanged.

*Deviation, stated rather than assumed:* at the default the prompt is unchanged only while it
fits. With a 12 KB posting, a 20 KB resume and a 12 KB ledger the reference material is still
shortened, because the reply budget cannot leave room for the maximum of every section at once.
That case reports `prompt_trimmed` instead of failing, which is the honest outcome, but the
"unchanged" criterion holds for realistic sizes, not for the maximum of all three.

**Tests**

- [x] `a_prompt_that_cannot_fit_names_the_required_context`
- [x] `the_job_description_is_trimmed_before_the_master_resume`
- [x] `the_default_context_keeps_the_full_prompt`
- [x] `the_settings_hint_needs_the_same_context_the_guard_demands`

**Batch A build**

- [x] `cd src-tauri && cargo test --bin veridicus` → **225 passed, 0 failed** (210 baseline +
      15 new). One fixture had to be rewritten first: `eval/guardrails.json`'s "clean letter" was
      a 10-word draft, which legitimately earns the new `letter_under_length` advisory.
- [x] `cargo clippy --bin veridicus -- -D warnings` for the touched modules (at minimum: no new
      warnings from `skills.rs`). **Result: the crate is not clippy-clean** — 68 denied lints
      remain, all pre-existing and outside the Batch A hunks (`guardrails.rs` char comparisons and
      dead code, `orchestrator.rs` `&PathBuf`, `claims.rs`, `mock_interview.rs`, …). Batch A added
      exactly one (`assemble_source_material` never used); it is fixed by gating the now test-only
      wrapper on `#[cfg(test)]`, and `skills.rs` reports no diagnostics at all. The stated criterion
      is met. The crate-wide cleanup tracked in Final closeout has since landed, so a clean
      `-D warnings` run now passes over the whole crate.

---

## Batch B — Output quality and environment robustness

> Files: `src-tauri/src/skills.rs`, `src-tauri/src/workspace.rs`. Run the suite once at the end.

### WP-4 · Letter furniture & recipient  *(closes 3, 5, 9)*

**Why here:** these never *fail* the apply, so they are safe to land after the gate is fixed —
but they are the defects most likely to embarrass a user who actually sends the letter.

- [x] Never render an unknown recipient (`skills.rs:1523-1535` + `orchestrator.rs:1108-1116`):
      treat `Unknown`, `Unknown Company`, empty, and the scraper sentinel as "no employer".
      When absent: omit the `**role**` / `**employer**` block and use `Dear Hiring Team,` —
      matching the template's own "omit it instead of guessing" rule. Do not let the guardrail
      keep silently skipping `unknown`; make it a non-blocking finding
      (`employer_not_identified`) so the review screen says why the letter is generic.
- [x] Collect contact lines independently of the `# Name` heading
      (`skills.rs:1371-1419`): scan the first non-empty block for e-mail / phone / profile
      lines regardless of whether the name came from an H1 or the bold fallback, and cap at
      three lines as today. Add the e-mail/phone to the composer's letterhead when found.
- [x] Accept more salutation shapes in `take_salutation` (`skills.rs:1472-1484`): `Dear …`,
      `Hello …`, `Hi …`, `To the …`, trailing `,` or `:`, and up to 120 chars. Keep the
      existing "names the employer" validation — a recognised greeting is still replaced when
      it names the wrong company.
- [x] Add a composer unit test for the "no employer" and "bold resume, contact present" shapes.

*Landed as* `identified_value` (normalises `Unknown` / `Unknown Company` / whitespace at
composition time, for employer **and** role) plus a non-blocking `employer_not_identified`
advisory in `guardrails::evaluate_document_with_base`; `candidate_identity` now reads the
first block through `plain_name`, so a bold or plain name keeps the contact lines under it;
`looks_like_salutation` accepts `Dear` / `Hello` / `Hi` / `To the …` to 120 characters, and a
first *sentence* that merely opens with one of those words (`Hi there, I am writing…`) is kept
as the model's own opening rather than prefixed with a second greeting.

**Acceptance criteria**

- A posting with no parseable company produces a letter with no invented recipient block.
- A resume starting with `**Jane Q. Public**` yields a letterhead containing name **and** the
  contact lines from the master resume.
- No letter contains two greetings.

**Tests** (extend `skills::document_shape_tests`)

- [x] `an_unknown_employer_is_not_printed_as_the_recipient`
- [x] `a_bold_named_master_resume_keeps_its_contact_lines`
- [x] `a_hello_salutation_is_not_duplicated`
- [x] `a_long_dear_salutation_is_still_recognised`
- [x] `a_prose_opening_that_starts_with_a_greeting_word_is_not_greeted_twice` (added after
      review: the earlier version of the long-Dear test asserted the duplicate greeting the
      acceptance criterion forbids)

### WP-5 · Template & workspace robustness  *(closes 7, 8)*

- [x] Make the template refresh best-effort in `execute_skill` (`skills.rs:1673`): a failed
      `ensure_default_skill_templates` must not abort generation when a loadable template is
      already on disk. Downgrade to a warning carried into the result/audit (this is the
      OneDrive/locked-file path: `Documents\Veridicus\.veridicus\skills\*.md` on Windows).
- [x] Preserve user customization: only overwrite when the on-disk `template_version` is
      **older** (current behaviour is fine) and make the backup path surface in the UI/audit
      ("your edited template was upgraded; previous copy at `cover-letter.md.v6.bak`").
      Explicitly skip the rewrite when the file is read-only — refresh on next launch instead.
- [x] Fix the legacy migration guard (`workspace.rs:29-45`): when `Documents/Veridicus`
      **and** `Documents/CareerOS` both exist, merge the legacy workspace instead of returning
      early — copy `applications/`, `applications.csv`, `daily-log.md`, `.careeros/skills/*`
      and the `.db_key` + `careeros.db` pair only when the destination lacks them, then record
      what was imported in the daily log. Never overwrite an existing new-workspace file.
- [x] Report the outcome of that merge in `get_workspace_status` / the setup wizard so a user
      whose ledger came back empty knows why.

*Landed as* `TemplateRefresh` (`written` / `upgraded` with the backup name /
`skipped_read_only`), `refresh_templates_best_effort` feeding
`SkillExecutionResult.template_notice`, and `merge_legacy_into` + `record_legacy_import` in
`workspace.rs`, with `WorkspaceStatus.imported_from_legacy` naming what this launch imported.
The workspace card in `SettingsView` renders the import list, so a user whose claims came back
from the old folder reads why instead of guessing. One honest limit remains: the read-only skip
is covered by inspection only — the suite cannot rely on making a fixture read-only on Windows.

**Acceptance criteria**

- A read-only template file no longer stops `/apply`.
- Installed-before-rename users keep their applications and claims after upgrading to this
  build, and the migration is idempotent.

**Tests**

- [x] `a_template_refresh_failure_still_loads_the_existing_template`
- [x] `both_workspaces_present_merges_instead_of_skipping`
- [x] `merging_twice_is_idempotent`

**Batch B build**

- [x] `cd src-tauri && cargo test --bin veridicus` → **`TEST_EXIT:0`, 234 passed, 0 failed**
      (226 after Batch A + 8 new). `cargo clippy --bin veridicus -- -D warnings` →
      **`CLIPPY_EXIT:0`**. The guardrail eval fixtures still pass: every cover-letter fixture
      names an employer, so the new `employer_not_identified` advisory fires only where the
      posting named nobody.
- [ ] Manual: one `/apply` against a posting with no company in the HTML, spot-check
      `cover-letter.md` for recipient block, contact lines and single greeting.
      **Not run** — this machine has no live posting and no model call to drive it.

---

## Batch C — Reporting and UI accuracy

> Files: `src-tauri/src/fact_check.rs`, `src/components/ApplicationDetail.tsx`. Independent of
> Batch A/B; can run in parallel.

### WP-6 · Reporting & UI accuracy  *(closes 11, 17)*

- [x] Stop treating "not every supported claim appears verbatim" as a **failure**
      (`fact_check.rs:98-111`): keep the coverage list, but compute `passed` from the blocking
      classes only, and rename the field semantics in the UI copy. A 400-word letter can never
      contain every claim, so the current `passed` value is always false and therefore useless.
- [x] Reword the coverage warning to what it actually measures ("this claim was not used in
      this document") and mark it advisory (it already is blocking-free).
- [x] Fix the provenance line (`ApplicationDetail.tsx:455-459`): show the version, model and
      digest of the document actually present instead of falling back from the resume to the
      letter and printing a mismatched template version, and show `unavailable` only when both
      are missing.
- [x] Ensure stage failures from WP-1 render as a distinct error state (badge + footer detail)
      rather than the generic warning colour used for advisory `error_message` text.

*Landed as* `fact_check::evaluate_draft` (the pass over one draft, split out of the command so
it is testable) with `passed = !blocking`; the coverage note now reads "this claim was not used
in this document (scope: …)" and the clarifications line calls itself advisory. The provenance
line comes from `documentProvenance` in `src/lib/documentProvenance.ts`, which labels the
document (`Resume` / `Letter`) and takes model, digest and template version from that one
record, printing nothing when neither exists. In the footer, an `error_message` on a run that
still produced materials stays warning-coloured, while a run that stopped renders error-red
with an icon and `role="alert"`.

**Acceptance criteria**

- A generated letter with advisory coverage warnings still shows "No blocking issues".
- The provenance line reports the same document it sits above.

**Tests**

- [x] `coverage_warnings_do_not_fail_the_report` (Rust)
- [x] component test or manual check for the provenance line when only a letter exists. Done as
      a unit test of the pure helper (`src/lib/documentProvenance.test.ts`, 4 cases: letter only,
      both documents, a field the chosen document lacks, neither) rather than a mounted-component
      test: the repo has no DOM test environment and this needs no new dependencies.

**Batch C build**

- [x] `cd src-tauri && cargo test --bin veridicus` → **`CARGO_TEST_EXIT:0`, 235 passed, 0 failed**
      (234 after Batch B + 1 new). `cargo clippy --bin veridicus -- -D warnings` → exit 0.
- [x] `npm run build` → **`BUILD_EXIT:0`** (regenerated `dist/`, which this repo tracks).
- [x] `npx vitest run` → **`VITEST_EXIT:0`, 34 passed** across 4 files (30 before + 4 new).

---

## Final closeout

- [ ] Full Rust suite green: `cd src-tauri && cargo test --bin veridicus` (210 + ~20 new tests)
- [ ] Frontend build + unit tests green: `npm run build && npx vitest run`
- [ ] Manual `/apply` smoke run recorded: happy path, no-company posting, empty ledger,
      retry-with-placeholder (expect first draft kept), low `num_ctx` (expect actionable error)
- [x] `CHANGELOG.md`: new `## [1.0.3]` section listing the user-visible fixes — blank-letter
      success, discarded honest first draft, unknown-recipient letterhead, missing contact
      lines, template-refresh abort, legacy-workspace merge. It also records the 330-word floor
      and the two Batch C reporting fixes (advisory coverage, provenance/error state), because
      they ship in the same release.
- [x] Version bump in `package.json` and `src-tauri/Cargo.toml` to `1.0.3` — bumped together with
      every other file carrying the same number, so nothing disagrees: `package-lock.json` (root
      and the workspace entry) and `src-tauri/tauri.conf.json`, which is the version the bundle
      and about box report. No built asset embeds the version, so the dist output needs no
      rebuild; `src-tauri/Cargo.lock` is gitignored in this repo but was updated locally, so
      `cargo test --locked` still resolves. `README.md`,
      `USER_GUIDE.md` and `docs/AI-SYSTEM-CARD.md` still say 1.0.2: they describe a published
      release, so they move when 1.0.3 is actually released.
- [x] Re-run the QA review checklist against the findings list and confirm 1–17 are closed or
      explicitly deferred (with a note on which and why). **Result: 17 closed, 0 deferred** — two
      closed with a stated limit (4, 7). The review's numbered list is not in this repo, so each
      row names the defect in this plan's own wording, pairing numbers to defects through the
      grouping table above and the order in which each work package lists its items.

| # | Finding | Status | Note |
| --- | --- | --- | --- |
| 1 | A failed generation still read as success: `Ok` with an empty document reached `compile_document` and the UI said "Materials generated". | **Closed** (WP-1) | `execute_skill` errors when there is nothing to write; the resume stage (`orchestrator.rs:585`) and the letter stage (`:614`) emit `failed` with the real reason and return before rendering; `blank_document_problem` guards `compile_document`; the footer already printed `error_message` and the badge now flips. Tests: `empty_ledger_problem_is_an_error_not_an_empty_document`, `a_skill_result_without_a_document_fails_the_stage`, `a_blank_document_is_never_compiled`. |
| 2 | Any honesty defect in the retry aborted the run before the selector could keep an honest first draft. | **Closed** (WP-2) | The check moved inside `letter_draft_to_keep` / `resume_draft_to_keep`; only "neither draft ships" is an error, and resume structure is still repaired. Tests: `a_placeholder_bearing_retry_falls_back_to_the_honest_first_draft`, `an_echoing_retry_falls_back_to_the_honest_first_draft`. |
| 3 | `Unknown`, `Unknown Company` or an empty employer was printed as the recipient block. | **Closed** (WP-4) | `identified_value` normalises those sentinels for employer and role, the block is omitted instead of guessed, and the greeting falls back to `Dear Hiring Team,`; `employer_not_identified` explains the generic letter in the review screen without blocking. Test: `an_unknown_employer_is_not_printed_as_the_recipient`. |
| 4 | A prompt larger than `num_ctx` was sent anyway and failed validation three stages later. | **Closed** (WP-3), stated limit | `fit_prompt_caps` reuses the recruiter review's 3 bytes per token and 10% headroom, trims the posting then the resume, records `prompt_trimmed`, and `context_problem` names the setting to raise; `OllamaSettings` warns from `context_need` / `skill_context_requirement` and changes nothing. Limit: "unchanged at the default 24,576" holds for realistic sizes — with the maximum of posting, resume and ledger at once the prompt is still shortened, and that is reported as `prompt_trimmed` rather than failing. |
| 5 | Contact lines were only found under an `# Name` heading, so a bold-named resume lost its e-mail and phone from the letterhead. | **Closed** (WP-4) | `candidate_identity` reads the first non-empty block through `plain_name` for both name shapes, keeps the three-line cap, and the composer prints those lines under the name. Test: `a_bold_named_master_resume_keeps_its_contact_lines`. |
| 6 | A retry shorter than the draft it replaced was accepted, and a 50–329 word letter counted as meeting the template shape. | **Closed** (WP-2) | `COVER_LETTER_MIN_WORDS = 330` is shared by the retry gate, and `letter_under_length` is advisory (non-blocking) so review still proceeds. Tests: `a_short_retry_does_not_replace_a_longer_grounded_draft`, `a_thin_letter_is_reported_without_blocking`. |
| 7 | A failed template refresh (read-only or OneDrive-locked file) aborted generation although a loadable template was on disk. | **Closed** (WP-5), test gap stated | `refresh_templates_best_effort` downgrades the failure to `SkillExecutionResult.template_notice`; read-only files are skipped and named, and an upgrade keeps its `.vN.bak`. Test: `a_template_refresh_failure_still_loads_the_existing_template`. Gap: the read-only skip itself is verified by inspection only — the suite cannot make a fixture read-only on Windows. |
| 8 | With both `Documents/Veridicus` and the pre-rename `CareerOS` folder present, migration returned early, so applications and claims disappeared. | **Closed** (WP-5) | `merge_legacy_into` copies only what the new workspace lacks, records the import in the daily log, and is idempotent; `WorkspaceStatus.imported_from_legacy` is rendered by the settings workspace card. Tests: `both_workspaces_present_merges_instead_of_skipping`, `merging_twice_is_idempotent`. |
| 9 | Only `Dear …` was recognised, so a legitimate `Hello …` or `Hi …` letter got a second greeting. | **Closed** (WP-4) | `looks_like_salutation` accepts `Dear`, `Hello`, `Hi` and `To the …` up to 120 characters with a trailing comma or colon; a prose opening that merely starts with a greeting word is left alone; a greeting naming the wrong company is still replaced. Tests: `a_hello_salutation_is_not_duplicated`, `a_long_dear_salutation_is_still_recognised`, `a_prose_opening_that_starts_with_a_greeting_word_is_not_greeted_twice`. |
| 10 | The retry rejection message always blamed "does not cite specific confirmed evidence", even when the retry was grounded. | **Closed** (WP-2) | `DraftRejection::new` lists both drafts' actual defects, tagged by attempt and de-duplicated. Test: `two_unshippable_drafts_report_both_reasons`. |
| 11 | `fact_check` reported `passed: false` for every real letter, because "not every claim appears verbatim" counted as a failure. | **Closed** (WP-6) | `evaluate_draft` computes `passed = !blocking` from the never-claim, unverified-metric and qualifier classes only; the coverage list stays, worded "this claim was not used in this document (scope: …)" and labelled advisory. Test: `coverage_warnings_do_not_fail_the_report`. |
| 12 | The error prefix printed the skill *name* — "Cover Letter Generator generation failed validation…" — so the log could not be grepped. | **Closed** (WP-1) | Messages are built from `input.skill_id`, e.g. `cover-letter generation failed validation after retry: …`. |
| 13 | The literal `PLACEHOLDERS` list missed the variants models actually emit (`[Your Name]`, `[Role]`, `[Company Name]`, …). | **Closed** (WP-2) | `unfilled_placeholder` matches bracketed text by shape (1–60 characters) and exempts claim citations, bullet-review markers and link labels. Test: `bracketed_claim_ids_are_not_placeholders`. |
| 14 | `has_prompt_section`'s exact-line equality flagged legitimate letter lines such as `Output`. | **Closed** (WP-2) | `prompt_section_echo` strips heading, bold and colon markers and compares lowercased, so a genuine prompt echo is still caught. Test: `a_letter_line_naming_output_is_not_a_prompt_echo`. |
| 15 | `attempts[kept_attempt].kept` inferred the kept attempt from text equality, mislabelling it when both drafts were identical. | **Closed** (WP-1) | The selectors return a `DraftSelection` carrying `DraftAttempt::First` or `Retried`, and `kept_attempt` is derived from it. Test: `the_kept_attempt_matches_the_draft_that_shipped`. |
| 16 | `claim_is_cited` kept an unused `output` parameter (warning today, slicing hazard later). | **Closed** (WP-2) | The signature is `claim_is_cited(claim, output_words)`; no diagnostic remains. |
| 17 | The detail panel's provenance line and failure colouring misreported the run: fields were merged from both documents, and a stopped run looked like an advisory warning. | **Closed** (WP-6) | `documentProvenance` takes model, digest and template version from the one document present and labels it `Resume` or `Letter` (nothing when neither exists); a stopped run renders error-red with an icon and `role="alert"`, while an advisory `error_message` on a run that still produced materials stays warning-coloured. Tests: `src/lib/documentProvenance.test.ts` (4 cases). |

Nothing in the review list was deferred. What remains unverified is behavioural rather than a finding: no
live `/apply` was run on this machine (no posting, no model call), so the manual smoke run — happy
path, no-company posting, empty ledger, placeholder retry, low `num_ctx` — is still an open Final
closeout item, and finding 7's read-only branch rests on inspection.

- [x] Clear the crate-wide clippy debt so `cargo clippy --bin veridicus -- -D warnings` passes
      (68 denied lints as of Batch A, none from this work). **Result: `CLIPPY_EXIT:0`**, suite still
      **226 passed, 0 failed**. Mechanical only — no behaviour change: split/prefix closures
      replaced with the function or array form, `map_or(true, ..)` → `is_none_or`, `push_str("\n")`
      → `push('\n')`, `&PathBuf` → `&Path`, `match { Ok(_) => true, Err(_) => false }` → `.is_ok()`,
      `starts_with(..)` + slice → `strip_prefix`, two manual checked divisions → `checked_div`,
      one collapsible `if` and one collapsible match arm. Four dead items were removed rather than
      hidden: `OllamaPullRequest`, `OllamaPullResponse`, `generate_with_ollama_async`, and the
      three never-read `ExtractedMetric` fields. Two test-only helpers are now `#[cfg(test)]`
      (`guardrails::evaluate_document`, `bullet_review::read_approved_wording`), matching the
      earlier `assemble_source_material` fix. Five `#[allow]`s remain, each with a stated reason:
      `setup_wizard::LedgerRebuild` and `rebuild_claims_from_master` (called only by the
      `smoke_apply` bin target), and `clippy::too_many_arguments` on the three assembly functions
      (`evaluate_document_with_base`, `review_documents`, `assemble_pack`).
