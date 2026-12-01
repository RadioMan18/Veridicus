import Dialog from './Dialog';
import type { PersistedGap } from './RoleFit';
import { claimLabel, type EvidenceKind, type EvidenceLookup, type LedgerClaim } from '../lib/evidenceLabels';

export interface EvidenceTarget {
  kind: EvidenceKind;
  id: string;
}

const TONE: Record<EvidenceKind, string> = {
  claim: 'border-aether-success/50 text-aether-success',
  gap: 'border-aether-warning/50 text-aether-warning',
};

/**
 * One claim or gap the prep cites, shown as the text it stands for. A chip whose
 * id no longer resolves is not clickable: there is nothing left to open, and
 * saying so is more useful than printing the UUID it was written down as.
 */
export function EvidenceChip({
  kind,
  id,
  labels,
  onOpen,
  prefix,
}: {
  kind: EvidenceKind;
  id: string;
  labels: EvidenceLookup;
  onOpen: (target: EvidenceTarget) => void;
  prefix?: string;
}) {
  const claim = kind === 'claim' ? labels.claim(id) : undefined;
  const gap = kind === 'gap' ? labels.gap(id) : undefined;
  const lead = prefix ?? (kind === 'gap' ? 'gap' : '');

  if (!claim && !gap) {
    if (labels.loading) return null;
    return (
      <span
        title="This id was written into the prep before the ledger changed, and no entry carries it now."
        className="rounded border border-dashed border-aether-border px-1.5 py-0.5 text-meta text-aether-text-muted"
      >
        {kind === 'claim' ? 'Claim' : 'Gap'} no longer in the ledger
      </span>
    );
  }

  const label = claim ? claimLabel(claim) || 'Untitled claim' : (gap as PersistedGap).requirement;

  return (
    <button
      type="button"
      onClick={() => onOpen({ kind, id })}
      title={`${kind === 'claim' ? 'Confirmed claim' : 'Gap'}: ${label}`}
      className={`max-w-[26rem] truncate rounded border bg-aether-bg px-1.5 py-0.5 text-left text-meta transition hover:border-aether-primary hover:text-aether-text focus-visible:outline focus-visible:outline-2 focus-visible:outline-aether-primary ${TONE[kind]}`}
    >
      {lead && <span className="text-aether-text-muted">{lead}: </span>}
      {label}
    </button>
  );
}

function Row({ label, value }: { label: string; value?: string }) {
  if (!value) return null;
  return (
    <>
      <dt className="text-aether-text-muted">{label}</dt>
      <dd className="text-aether-text">{value.replace(/_/g, ' ')}</dd>
    </>
  );
}

function Labelled({ label, text }: { label: string; text?: string | null }) {
  if (!text) return null;
  return (
    <div>
      <p className="text-meta font-medium text-aether-text">{label}</p>
      <p className="text-body text-aether-text">{text}</p>
    </div>
  );
}

function shortDate(value: string) {
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? value : date.toLocaleDateString();
}

function ClaimBody({ claim }: { claim: LedgerClaim }) {
  const statement = claim.statement.trim();
  const wording = claim.confirmed_wording.trim();
  return (
    <div className="space-y-3">
      <p className="text-body text-aether-text">{wording || statement}</p>
      {wording && statement && wording !== statement && (
        <p className="text-meta text-aether-text-muted">Recorded as: {statement}</p>
      )}
      <dl className="grid gap-x-4 gap-y-1 text-meta sm:grid-cols-2">
        <Row label="Category" value={claim.category} />
        <Row label="Scope" value={claim.scope} />
        <Row label="Status" value={claim.status} />
        <Row label="Evidence type" value={claim.evidence_type} />
        <Row label="Verified by" value={claim.verified_by} />
        <Row label="Last confirmed" value={shortDate(claim.last_confirmed_at)} />
      </dl>
      <Labelled label="Evidence" text={claim.evidence_source} />
    </div>
  );
}

function GapBody({ gap }: { gap: PersistedGap }) {
  return (
    <div className="space-y-3">
      <p className="text-body text-aether-text">{gap.requirement}</p>
      <dl className="grid gap-x-4 gap-y-1 text-meta sm:grid-cols-2">
        <Row label="Tier" value={gap.requirement_tier} />
        <Row label="Status" value={gap.status} />
        <Row label="Stories" value={gap.story_ids.length > 0 ? `${gap.story_ids.length} written` : 'None yet'} />
      </dl>
      <Labelled label="Closest strength" text={gap.adjacent_strength} />
      <Labelled label="On the CV" text={gap.cv_focus} />
      <Labelled label="In the letter" text={gap.cover_letter_point || gap.letter_line} />
    </div>
  );
}

/** The ledger entry behind a chip: what the claim was confirmed as, or the requirement no claim covers. */
export function EvidenceDialog({
  target,
  labels,
  onClose,
}: {
  target: EvidenceTarget | null;
  labels: EvidenceLookup;
  onClose: () => void;
}) {
  const claim = target?.kind === 'claim' ? labels.claim(target.id) : undefined;
  const gap = target?.kind === 'gap' ? labels.gap(target.id) : undefined;

  return (
    <Dialog
      isOpen={Boolean(target)}
      onClose={onClose}
      size="md"
      title={claim ? 'Confirmed claim' : 'Gap in this application'}
      description={
        claim ? 'The ledger entry this prep draws on.' : 'The requirement no confirmed claim covers.'
      }
    >
      {claim && <ClaimBody claim={claim} />}
      {gap && <GapBody gap={gap} />}
      {target && !claim && !gap && (
        <p className="text-body text-aether-text-muted">
          Nothing in the ledger carries this id any more. Regenerating the prep drops it.
        </p>
      )}
      {target && (
        <p className="mt-4 border-t border-aether-border pt-2 font-mono text-meta text-aether-text-muted break-all">
          Ledger id: {target.id}
        </p>
      )}
    </Dialog>
  );
}
