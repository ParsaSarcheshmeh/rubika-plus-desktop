import { useMemo } from 'react';
import { Copy, ExternalLink, ShieldCheck, X } from 'lucide-react';

const TRACKING_PARAMS = new Set([
  'utm_source',
  'utm_medium',
  'utm_campaign',
  'utm_term',
  'utm_content',
  'utm_id',
  'fbclid',
  'gclid',
  'dclid',
  'yclid',
  'mc_cid',
  'mc_eid',
  'igshid',
  'si',
  '_hsenc',
  '_hsmi',
  'ref',
  'spm',
]);

export function sanitizeExternalUrl(rawUrl: string): { cleanUrl: string; strippedCount: number } {
  try {
    const parsed = new URL(rawUrl);
    let stripped = 0;
    for (const key of [...parsed.searchParams.keys()]) {
      if (TRACKING_PARAMS.has(key.toLowerCase()) || key.toLowerCase().startsWith('utm_')) {
        parsed.searchParams.delete(key);
        stripped += 1;
      }
    }
    return { cleanUrl: parsed.toString(), strippedCount: stripped };
  } catch {
    return { cleanUrl: rawUrl, strippedCount: 0 };
  }
}

interface Props {
  rawUrl: string;
  onClose: () => void;
  onToast: (msg: string) => void;
}

export function LinkGuardModal({ rawUrl, onClose, onToast }: Props) {
  const { cleanUrl, strippedCount } = useMemo(() => sanitizeExternalUrl(rawUrl), [rawUrl]);

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="tg-forward-modal" style={{ maxWidth: 460 }} onClick={(e) => e.stopPropagation()}>
        <div className="tg-forward-header">
          <div style={{ display: 'flex', alignItems: 'center', gap: 8, fontWeight: 800 }}>
            <ShieldCheck size={18} color="var(--tg-accent)" />
            <span>بازبینی امن لینک خارجی</span>
          </div>
          <button className="icon-btn" onClick={onClose}>
            <X size={18} />
          </button>
        </div>

        <div style={{ padding: 18, display: 'flex', flexDirection: 'column', gap: 12 }}>
          <p style={{ fontSize: '0.82rem', color: 'var(--text-secondary)', lineHeight: 1.65 }}>
            {strippedCount > 0
              ? `${strippedCount} پارامتر ردیابی (UTM / Click-ID) پیش از باز شدن از این نشانی حذف شد.`
              : 'برای جلوگیری از باز شدن ناخواسته پیوندها و افشای IP در مرورگر، نشانی مقصد را تایید کنید.'}
          </p>

          <div
            dir="ltr"
            style={{
              padding: '10px 12px',
              borderRadius: 10,
              background: 'var(--bg-panel-alt)',
              border: '1px solid var(--border-subtle)',
              fontSize: '0.8rem',
              wordBreak: 'break-all',
              userSelect: 'text',
            }}
          >
            {cleanUrl}
          </div>

          <div style={{ display: 'flex', gap: 8, marginTop: 4 }}>
            <button
              type="button"
              className="btn-primary"
              style={{ flex: 1 }}
              onClick={() => {
                window.open(cleanUrl, '_blank', 'noopener,noreferrer');
                onClose();
              }}
            >
              <ExternalLink size={16} />
              <span>باز کردن پیوند تمیز</span>
            </button>

            <button
              type="button"
              className="btn-ghost"
              style={{ width: 'auto', marginTop: 0, display: 'inline-flex', alignItems: 'center', gap: 6 }}
              onClick={() => {
                void navigator.clipboard.writeText(cleanUrl);
                onToast('نشانی تمیز کپی شد');
                onClose();
              }}
            >
              <Copy size={15} />
              <span>کپی</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
