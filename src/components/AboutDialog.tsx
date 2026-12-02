import { useEffect, useState } from 'react';
import { getVersion } from '@tauri-apps/api/app';
import Dialog from './Dialog';
import { isTauriRuntime } from '../lib/desktopNotify';

/** The house mark: a solid bar with three notches cut from its right edge. */
function ThreeNotchMark() {
  return (
    <svg
      viewBox="0 0 100 100"
      width={40}
      height={40}
      role="img"
      aria-label="Three Chopt"
      className="shrink-0 text-aether-text"
    >
      <path
        fill="currentColor"
        d="M18 8 H62 V23 L45 30 L62 37 V43 L45 50 L62 57 V63 L45 70 L62 77 V92 H18 Z"
      />
    </svg>
  );
}

interface AboutDialogProps {
  isOpen: boolean;
  onClose: () => void;
}

export default function AboutDialog({ isOpen, onClose }: AboutDialogProps) {
  const [version, setVersion] = useState<string | null>(null);

  useEffect(() => {
    if (!isOpen || !isTauriRuntime()) return;
    let active = true;
    void getVersion()
      .then((next) => {
        if (active) setVersion(next);
      })
      .catch(() => {
        // The version is informational; a failed read should not surface as an error.
      });
    return () => {
      active = false;
    };
  }, [isOpen]);

  return (
    <Dialog isOpen={isOpen} onClose={onClose} title="About Veridicus" size="sm">
      <div className="space-y-4">
        <div className="flex items-center gap-3">
          <ThreeNotchMark />
          <div>
            <p className="text-section font-semibold text-aether-text">Veridicus</p>
            <p className="text-meta text-aether-text-muted">
              {version ? `Version ${version} — a Three Chopt instrument` : 'A Three Chopt instrument'}
            </p>
          </div>
        </div>
        <p className="text-sm leading-6 text-aether-text-muted">
          Local-first job search, with honesty guardrails. Every generated sentence is traced to a
          claim you confirmed, and nothing leaves this machine.
        </p>
        <div className="border-t border-aether-border pt-3 text-meta text-aether-text-muted">
          <p>Three Chopt makes local-first instruments for work that gets reviewed.</p>
          <p className="mt-1">© 2026 Three Chopt. All rights reserved.</p>
        </div>
      </div>
    </Dialog>
  );
}
