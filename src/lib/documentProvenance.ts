/**
 * The identity of one generated document, as `SkillExecutionResult` carries it in
 * `src-tauri/src/skills.rs`.
 */
export interface DocumentIdentity {
  skill_id?: string | null;
  model?: string | null;
  model_digest?: string | null;
  template_version?: number | null;
}

/**
 * Describe the document actually on screen. Reading the model from one document and
 * the template version from the other produced a line that described neither, so every
 * field here comes from the same record: the resume when one was generated, otherwise
 * the letter. A field that record does not carry reads `unavailable`, and nothing is
 * printed when there is no document at all.
 */
export function documentProvenance(
  resume: DocumentIdentity | null | undefined,
  letter: DocumentIdentity | null | undefined,
): string | null {
  const document = resume ?? letter;
  if (!document) return null;

  const label = resume ? 'Resume' : 'Letter';
  const model = document.model?.trim() || 'unavailable';
  const digest = document.model_digest?.trim();
  const version =
    typeof document.template_version === 'number' ? document.template_version : 'unavailable';

  return `${label} · Model ${model} · digest ${digest ? digest.slice(0, 12) : 'unavailable'} · template v${version}`;
}
