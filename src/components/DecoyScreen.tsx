import { useState } from 'react';
import { FileText, RotateCcw } from 'lucide-react';

interface Props {
  open: boolean;
  onExit: () => void;
}

export function DecoyScreen({ open, onExit }: Props) {
  const [note, setNote] = useState(
    'Quarterly Architecture Checklist\n' +
      '--------------------------------\n' +
      '- [x] Audit local DNS & TLS pinning policies\n' +
      '- [x] Review Rust async runtime worker pool sizing\n' +
      '- [ ] Benchmark WebSocket reconnection jitter\n' +
      '- [ ] Prepare sprint release notes for v0.2\n',
  );

  if (!open) return null;

  return (
    <div className="decoy-overlay" dir="ltr">
      <div className="decoy-bar">
        <div style={{ display: 'flex', alignItems: 'center', gap: 8, fontWeight: 700, fontSize: '0.84rem' }}>
          <FileText size={15} />
          <span>scratchpad-notes.md — Local Workspace</span>
        </div>
        <button type="button" className="decoy-exit-btn" onClick={onExit} title="بازگشت به پیام‌رسان (Alt+X)">
          <RotateCcw size={13} />
          <span>Alt+X</span>
        </button>
      </div>
      <textarea
        className="decoy-editor"
        value={note}
        onChange={(e) => setNote(e.target.value)}
        spellCheck={false}
      />
    </div>
  );
}
