import { describe, expect, it } from 'vitest'
import { documentProvenance } from './documentProvenance'

describe('documentProvenance', () => {
  it('describes the letter when only a letter exists', () => {
    const line = documentProvenance(null, {
      model: 'llama3.1:8b',
      model_digest: 'abcdef1234567890',
      template_version: 7,
    })
    expect(line).toBe('Letter · Model llama3.1:8b · digest abcdef123456 · template v7')
  })

  it('takes every field from the resume when one was generated', () => {
    const line = documentProvenance(
      { model: 'llama3.1:8b', model_digest: 'resume-digest-1', template_version: 6 },
      { model: 'other-model', model_digest: 'letter-digest', template_version: 7 },
    )
    expect(line).toBe('Resume · Model llama3.1:8b · digest resume-diges · template v6')
  })

  it('does not borrow a field from the other document', () => {
    const line = documentProvenance(
      { model: null, model_digest: null, template_version: 6 },
      { model: 'llama3.1:8b', model_digest: 'letter-digest', template_version: 7 },
    )
    expect(line).toBe('Resume · Model unavailable · digest unavailable · template v6')
  })

  it('says nothing when no document exists', () => {
    expect(documentProvenance(undefined, null)).toBeNull()
  })
})
