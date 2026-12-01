import { useEffect, useMemo, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type { PersistedGap } from '../components/RoleFit';

/** The ledger columns a prep id resolves to through `list_claims`. */
export interface LedgerClaim {
  id: string;
  statement: string;
  confirmed_wording: string;
  evidence_source: string;
  evidence_type: string;
  scope: string;
  category: string;
  status: string;
  verified_by: string;
  last_confirmed_at: string;
}

export type EvidenceKind = 'claim' | 'gap';

export interface EvidenceLookup {
  claim: (id: string) => LedgerClaim | undefined;
  gap: (id: string) => PersistedGap | undefined;
  /** True until the ledger for the selected application has been read. */
  loading: boolean;
}

/**
 * The chip label for a claim: the wording the candidate confirmed, falling back
 * to the statement they recorded. Only the first line is used, with a markdown
 * bullet or bold lead stripped, so the chip reads as the accomplishment rather
 * than as markup.
 */
export function claimLabel(claim: Pick<LedgerClaim, 'statement' | 'confirmed_wording'>): string {
  const text = (claim.confirmed_wording || claim.statement).trim();
  const line = text
    .split(/\r?\n/)
    .map((part) => part.trim())
    .find(Boolean);
  if (!line) return '';

  const bold = line.match(/^\*\*(.+?)\*\*(.*)$/);
  const parts = bold
    ? [bold[1].trim(), bold[2].replace(/^[:\-—]\s*/, '').trim()]
    : [line.replace(/^[-*•]\s*/, '').trim()];
  return parts.filter(Boolean).join(': ').trim();
}

function byId<T extends { id: string }>(rows: T[]): Map<string, T> {
  return new Map(rows.map((row) => [row.id, row]));
}

/**
 * Resolve the claim and gap ids a generated prep carries. Prep files store bare
 * ids, so labels are read from the ledger at render time: an old prep still
 * shows real text, and an id whose row is gone stays visible as such rather
 * than as a UUID.
 */
export function useEvidenceLabels(applicationId: string): EvidenceLookup {
  const [claims, setClaims] = useState<Map<string, LedgerClaim>>(() => new Map());
  const [gaps, setGaps] = useState<Map<string, PersistedGap>>(() => new Map());
  const [loadedFor, setLoadedFor] = useState<string | null>(null);

  useEffect(() => {
    if (!applicationId) {
      setClaims(new Map());
      setGaps(new Map());
      setLoadedFor(null);
      return;
    }
    let active = true;
    // Settled rather than all: a gap query that fails still leaves claim chips
    // labelled, and the ids it could not resolve say so.
    Promise.allSettled([
      invoke<LedgerClaim[]>('list_claims'),
      invoke<PersistedGap[]>('list_gaps', { applicationId }),
    ]).then(([claimResult, gapResult]) => {
      if (!active) return;
      setClaims(
        claimResult.status === 'fulfilled' && Array.isArray(claimResult.value)
          ? byId(claimResult.value)
          : new Map(),
      );
      setGaps(
        gapResult.status === 'fulfilled' && Array.isArray(gapResult.value)
          ? byId(gapResult.value)
          : new Map(),
      );
      setLoadedFor(applicationId);
    });
    return () => {
      active = false;
    };
  }, [applicationId]);

  return useMemo(
    () => ({
      claim: (id: string) => claims.get(id),
      gap: (id: string) => gaps.get(id),
      loading: applicationId !== '' && loadedFor !== applicationId,
    }),
    [claims, gaps, applicationId, loadedFor],
  );
}
