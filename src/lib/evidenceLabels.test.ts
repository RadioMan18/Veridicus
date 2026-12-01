import { describe, expect, it } from 'vitest';
import { claimLabel } from './evidenceLabels';

const claim = (confirmed_wording: string, statement = '') => ({ confirmed_wording, statement });

describe('claimLabel', () => {
  it('prefers the wording the candidate confirmed', () => {
    expect(claimLabel(claim('Reduced planning time to thirty minutes.', 'Cut planning.'))).toBe(
      'Reduced planning time to thirty minutes.',
    );
  });

  it('falls back to the recorded statement when no wording was confirmed', () => {
    expect(claimLabel(claim('', 'Led a team of five analysts.'))).toBe(
      'Led a team of five analysts.',
    );
  });

  it('keeps a bold lead and drops the markdown around it', () => {
    expect(
      claimLabel(claim('**AWS AIDLC Rollout**: Rolled out the AI-Driven Development Lifecycle.')),
    ).toBe('AWS AIDLC Rollout: Rolled out the AI-Driven Development Lifecycle.');
  });

  it('reads only the first non-empty line and drops the bullet', () => {
    expect(claimLabel(claim('\n  - Shipped the migration.\n  Second paragraph.'))).toBe(
      'Shipped the migration.',
    );
  });

  it('answers empty when the claim carries no text', () => {
    expect(claimLabel(claim('', '   '))).toBe('');
  });
});
