import {
  ArchiveRestore,
  CameraOff,
  EyeOff,
  Ghost,
  Lock,
  MonitorOff,
  ShieldAlert,
  ShieldCheck,
  Sparkles,
  VenetianMask,
  X,
} from 'lucide-react';
import type { PrivacySnapshot } from '../types';
import type { ClientPowerSettings } from '../utils/clientFeatures';

interface Props {
  open: boolean;
  privacy: PrivacySnapshot | null;
  power: ClientPowerSettings;
  screenProtected: boolean;
  hasPin: boolean;
  onClose: () => void;
  onToggleGhost: () => void;
  onUpdatePower: (next: ClientPowerSettings) => void;
  onToggleScreenProtection: () => void;
  onActivateDecoy: () => void;
  onQuickLock: () => void;
  onOpenFirewallLog: () => void;
}

export function MobileSecuritySheet({
  open,
  privacy,
  power,
  screenProtected,
  hasPin,
  onClose,
  onToggleGhost,
  onUpdatePower,
  onToggleScreenProtection,
  onActivateDecoy,
  onQuickLock,
  onOpenFirewallLog,
}: Props) {
  if (!open) return null;

  const activeCount =
    Number(Boolean(privacy?.ghost_mode)) +
    Number(power.stripExif) +
    Number(power.antiDeleteEnabled) +
    Number(power.streamerMode) +
    Number(power.spoilerMedia) +
    Number(screenProtected);

  return (
    <div className="modal-backdrop mob-sheet-backdrop" onClick={onClose}>
      <div className="mob-security-sheet" onClick={(e) => e.stopPropagation()}>
        <div className="mob-sheet-handle" />

        <div className="mob-sec-header">
          <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
            <div className="mob-sec-orb">
              <ShieldCheck size={20} />
            </div>
            <div>
              <div style={{ fontWeight: 800, fontSize: '0.98rem' }}>مرکز امنیت موبایل</div>
              <div style={{ fontSize: '0.73rem', color: 'var(--text-secondary)' }}>
                {activeCount} سپر فعال • {privacy?.blocked_count ?? 0} ردیاب مسدودشده
              </div>
            </div>
          </div>
          <button type="button" className="icon-btn" onClick={onClose}>
            <X size={18} />
          </button>
        </div>

        <div className="mob-sec-grid">
          <button
            type="button"
            className={`mob-sec-tile ${privacy?.ghost_mode ? 'on' : ''}`}
            onClick={onToggleGhost}
          >
            <Ghost size={19} />
            <span className="mob-sec-tile-title">حالت روح</span>
            <span className="mob-sec-tile-sub">{privacy?.ghost_mode ? 'فعال' : 'خاموش'}</span>
          </button>

          <button
            type="button"
            className={`mob-sec-tile ${power.stripExif ? 'on' : ''}`}
            onClick={() => onUpdatePower({ ...power, stripExif: !power.stripExif })}
          >
            <CameraOff size={19} />
            <span className="mob-sec-tile-title">پاک‌سازی EXIF</span>
            <span className="mob-sec-tile-sub">{power.exifStrippedCount} تصویر</span>
          </button>

          <button
            type="button"
            className={`mob-sec-tile ${power.antiDeleteEnabled ? 'on' : ''}`}
            onClick={() => onUpdatePower({ ...power, antiDeleteEnabled: !power.antiDeleteEnabled })}
          >
            <ArchiveRestore size={19} />
            <span className="mob-sec-tile-title">آرشیو ضدحذف</span>
            <span className="mob-sec-tile-sub">{power.antiDeleteEnabled ? 'فعال' : 'خاموش'}</span>
          </button>

          <button
            type="button"
            className={`mob-sec-tile ${power.streamerMode ? 'on' : ''}`}
            onClick={() => onUpdatePower({ ...power, streamerMode: !power.streamerMode })}
          >
            <VenetianMask size={19} />
            <span className="mob-sec-tile-title">حالت استریمر</span>
            <span className="mob-sec-tile-sub">{power.streamerMode ? 'محو پیش‌نمایش' : 'عادی'}</span>
          </button>

          <button
            type="button"
            className={`mob-sec-tile ${power.spoilerMedia ? 'on' : ''}`}
            onClick={() => onUpdatePower({ ...power, spoilerMedia: !power.spoilerMedia })}
          >
            <EyeOff size={19} />
            <span className="mob-sec-tile-title">اسپویلر رسانه</span>
            <span className="mob-sec-tile-sub">{power.spoilerMedia ? 'تار تا لمس' : 'عادی'}</span>
          </button>

          <button
            type="button"
            className={`mob-sec-tile ${screenProtected ? 'on' : ''}`}
            onClick={onToggleScreenProtection}
          >
            <ShieldAlert size={19} />
            <span className="mob-sec-tile-title">ضد اسکرین‌شات</span>
            <span className="mob-sec-tile-sub">{screenProtected ? 'محافظت‌شده' : 'خاموش'}</span>
          </button>
        </div>

        <div className="mob-sec-actions">
          <button
            type="button"
            className="mob-sec-action-btn"
            onClick={() => {
              onClose();
              onActivateDecoy();
            }}
          >
            <MonitorOff size={15} />
            <span>پرده اضطراری</span>
          </button>
          <button
            type="button"
            className="mob-sec-action-btn"
            onClick={() => {
              onClose();
              onQuickLock();
            }}
          >
            <Lock size={15} />
            <span>{hasPin ? 'قفل فوری' : 'تنظیم PIN'}</span>
          </button>
          <button
            type="button"
            className="mob-sec-action-btn primary"
            onClick={() => {
              onClose();
              onOpenFirewallLog();
            }}
          >
            <Sparkles size={15} />
            <span>گزارش فایروال</span>
          </button>
        </div>
      </div>
    </div>
  );
}
