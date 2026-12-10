import { useMemo } from 'react';
import { AlertTriangle, Copy, ExternalLink, ShieldAlert, ShieldCheck, X } from 'lucide-react';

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
  'ref_src',
  's',
]);

const SHORTENERS = new Set([
  'bit.ly',
  't.co',
  'tinyurl.com',
  'goo.gl',
  'ow.ly',
  'is.gd',
  'buff.ly',
  'rb.gy',
  'yun.ir',
  'b2n.ir',
  'zil.ink',
  'cutt.ly',
  'shorturl.at',
]);

export interface UrlSecurityReport {
  cleanUrl: string;
  strippedCount: number;
  host: string;
  protocol: string;
  warnings: string[];
  risk: 'safe' | 'caution' | 'high';
}

export function inspectAndSanitizeUrl(rawUrl: string): UrlSecurityReport {
  try {
    const parsed = new URL(rawUrl);
    let stripped = 0;
    for (const key of [...parsed.searchParams.keys()]) {
      if (TRACKING_PARAMS.has(key.toLowerCase()) || key.toLowerCase().startsWith('utm_')) {
        parsed.searchParams.delete(key);
        stripped += 1;
      }
    }

    const host = parsed.hostname.toLowerCase();
    const warnings: string[] = [];
    let risk: 'safe' | 'caution' | 'high' = 'safe';

    if (parsed.protocol !== 'https:') {
      warnings.push('اتصال بدون رمزنگاری HTTPS است (HTTP ناامن).');
      risk = 'caution';
    }
    if (host.includes('xn--')) {
      warnings.push('دامنه دارای کدگذاری Punycode است — احتمال حمله فیشینگ با حروف مشابه وجود دارد!');
      risk = 'high';
    }
    if (/^\d{1,3}(\.\d{1,3}){3}$/.test(host) || host.startsWith('[')) {
      warnings.push('نشانی مستقیماً به یک آدرس IP اشاره می‌کند (بدون دامنه معتبر).');
      risk = 'high';
    }
    if (SHORTENERS.has(host)) {
      warnings.push('این پیوند از کوتاه‌کننده لینک استفاده می‌کند؛ مقصد واقعی پنهان است.');
      if (risk === 'safe') risk = 'caution';
    }
    if (parsed.username || parsed.password) {
      warnings.push('نشانی شامل اطلاعات کاربری قبل از @ است — الگوی رایج فیشینگ!');
      risk = 'high';
    }

    return {
      cleanUrl: parsed.toString(),
      strippedCount: stripped,
      host,
      protocol: parsed.protocol,
      warnings,
      risk,
    };
  } catch {
    return {
      cleanUrl: rawUrl,
      strippedCount: 0,
      host: rawUrl,
      protocol: '',
      warnings: ['ساختار نشانی غیرعادی است.'],
      risk: 'caution',
    };
  }
}

export function sanitizeExternalUrl(rawUrl: string): { cleanUrl: string; strippedCount: number } {
  const rep = inspectAndSanitizeUrl(rawUrl);
  return { cleanUrl: rep.cleanUrl, strippedCount: rep.strippedCount };
}

interface Props {
  rawUrl: string;
  onClose: () => void;
  onToast: (msg: string) => void;
}

export function LinkGuardModal({ rawUrl, onClose, onToast }: Props) {
  const report = useMemo(() => inspectAndSanitizeUrl(rawUrl), [rawUrl]);

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="tg-forward-modal" style={{ maxWidth: 480 }} onClick={(e) => e.stopPropagation()}>
        <div className="tg-forward-header">
          <div style={{ display: 'flex', alignItems: 'center', gap: 8, fontWeight: 800 }}>
            {report.risk === 'high' ? (
              <ShieldAlert size={18} color="#ef4444" />
            ) : report.risk === 'caution' ? (
              <AlertTriangle size={18} color="#f59e0b" />
            ) : (
              <ShieldCheck size={18} color="var(--tg-accent)" />
            )}
            <span>بازبینی امن و ضد‌فیشینگ لینک</span>
          </div>
          <button className="icon-btn" onClick={onClose}>
            <X size={18} />
          </button>
        </div>

        <div style={{ padding: 18, display: 'flex', flexDirection: 'column', gap: 12 }}>
          <div className="lg-host-row">
            <span className={`lg-risk-pill risk-${report.risk}`}>
              {report.risk === 'high' ? 'هشدار بالا' : report.risk === 'caution' ? 'نیازمند احتیاط' : 'دامنه استاندارد'}
            </span>
            <span className="lg-host-domain" dir="ltr">{report.host}</span>
          </div>

          {report.strippedCount > 0 && (
            <div className="lg-stripped-note">
              🛡️ {report.strippedCount} پارامتر ردیابی (UTM / Click-ID) پیش از باز شدن حذف شد.
            </div>
          )}

          {report.warnings.length > 0 && (
            <div className={`lg-warn-box risk-${report.risk}`}>
              {report.warnings.map((w, i) => (
                <div key={i}>• {w}</div>
              ))}
            </div>
          )}

          <div
            dir="ltr"
            style={{
              padding: '10px 12px',
              borderRadius: 10,
              background: 'var(--bg-panel-alt)',
              border: '1px solid var(--border-subtle)',
              fontSize: '0.79rem',
              wordBreak: 'break-all',
              userSelect: 'text',
            }}
          >
            {report.cleanUrl}
          </div>

          <div style={{ display: 'flex', gap: 8, marginTop: 4 }}>
            <button
              type="button"
              className="btn-primary"
              style={{ flex: 1, background: report.risk === 'high' ? '#dc2626' : undefined }}
              onClick={() => {
                window.open(report.cleanUrl, '_blank', 'noopener,noreferrer');
                onClose();
              }}
            >
              <ExternalLink size={16} />
              <span>{report.risk === 'high' ? 'باز کردن با مسئولیت خودم' : 'باز کردن پیوند تمیز'}</span>
            </button>

            <button
              type="button"
              className="btn-ghost"
              style={{ width: 'auto', marginTop: 0, display: 'inline-flex', alignItems: 'center', gap: 6 }}
              onClick={() => {
                void navigator.clipboard.writeText(report.cleanUrl);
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
