import {
  Bookmark,
  Film,
  LayoutGrid,
  LogOut,
  MessageSquare,
  Moon,
  Phone,
  Radio,
  Settings,
  ShieldCheck,
  Sun,
  X,
} from 'lucide-react';
import appIcon from '../assets/app-icon.png';
import type { PrivacySnapshot, StoredSession } from '../types';

interface Props {
  open: boolean;
  session: StoredSession;
  privacy: PrivacySnapshot | null;
  theme: 'light' | 'dark';
  section: 'messenger' | 'rubino' | 'vitrin';
  onClose: () => void;
  onToggleTheme: () => void;
  onSelectSection: (s: 'messenger' | 'rubino' | 'vitrin') => void;
  onOpenSaved: () => void;
  onOpenCalls: () => void;
  onOpenSettings: () => void;
  onOpenPrivacy: () => void;
  onServiceToast: (msg: string) => void;
  onLogout: () => void;
}

export function NavDrawer({
  open,
  session,
  privacy,
  theme,
  section,
  onClose,
  onToggleTheme,
  onSelectSection,
  onOpenSaved,
  onOpenCalls,
  onOpenSettings,
  onOpenPrivacy,
  onServiceToast,
  onLogout,
}: Props) {
  if (!open) return null;

  const words = (session.display_name || 'روبیکا').trim().split(/\s+/).filter(Boolean);
  const initials =
    words.length >= 2
      ? `${words[0][0] ?? ''}${words[1][0] ?? ''}`
      : (words[0]?.[0] ?? 'ر').toUpperCase();

  return (
    <div className="tg-drawer-backdrop" onClick={onClose}>
      <aside className="tg-nav-drawer" onClick={(e) => e.stopPropagation()}>
        <div className="tg-nav-hero">
          <div className="tg-nav-hero-top">
            <div className="tg-nav-avatar">{initials}</div>
            <div style={{ display: 'flex', gap: 6 }}>
              <button className="tg-hero-icon-btn" onClick={onToggleTheme} title="تغییر تم روز/شب">
                {theme === 'light' ? <Moon size={17} /> : <Sun size={17} />}
              </button>
              <button className="tg-hero-icon-btn" onClick={onClose} title="بستن">
                <X size={17} />
              </button>
            </div>
          </div>
          <div className="tg-nav-name">{session.display_name || 'کاربر روبیکا'}</div>
          <div className="tg-nav-sub">
            {session.phone ? `+${session.phone.replace(/^\+/, '')}` : 'نشست رمزنگاری‌شده AES-256'}
          </div>
        </div>

        <div className="tg-nav-list">
          <button
            className="tg-nav-item"
            onClick={() => {
              onSelectSection('messenger');
              onOpenSaved();
              onClose();
            }}
          >
            <Bookmark size={19} />
            <span>پیام‌های ذخیره‌شده</span>
          </button>

          <button
            className={`tg-nav-item ${section === 'messenger' ? 'active-row' : ''}`}
            onClick={() => {
              onSelectSection('messenger');
              onClose();
            }}
          >
            <MessageSquare size={19} />
            <span>پیام‌رسان روبیکا</span>
          </button>

          <button
            className="tg-nav-item"
            onClick={() => {
              onClose();
              onOpenCalls();
            }}
          >
            <Phone size={19} />
            <span>تماس‌ها، ویس‌چت و پخش زنده</span>
            <Radio size={14} style={{ marginRight: 'auto', opacity: 0.7 }} />
          </button>

          <button
            className={`tg-nav-item ${section === 'rubino' ? 'active-row' : ''}`}
            onClick={() => {
              onSelectSection('rubino');
              onServiceToast('روبینو بدون الگوریتم ردیابی و تبلیغات');
              onClose();
            }}
          >
            <Film size={19} />
            <span>روبینو</span>
          </button>

          <button
            className={`tg-nav-item ${section === 'vitrin' ? 'active-row' : ''}`}
            onClick={() => {
              onSelectSection('vitrin');
              onServiceToast('سرویس‌های امن روبیکا');
              onClose();
            }}
          >
            <LayoutGrid size={19} />
            <span>ویترین و خدمات</span>
          </button>

          <div className="tg-nav-divider" />

          <button
            className="tg-nav-item"
            onClick={() => {
              onClose();
              onOpenPrivacy();
            }}
          >
            <ShieldCheck size={19} />
            <span>سپر حریم خصوصی</span>
            <span className="tg-nav-badge">{privacy?.blocked_count ?? 0}</span>
          </button>

          <button
            className="tg-nav-item"
            onClick={() => {
              onClose();
              onOpenSettings();
            }}
          >
            <Settings size={19} />
            <span>تنظیمات</span>
          </button>

          <div className="tg-nav-divider" />

          <button
            className="tg-nav-item danger"
            onClick={() => {
              onClose();
              onLogout();
            }}
          >
            <LogOut size={19} />
            <span>خروج امن و پاک‌سازی</span>
          </button>
        </div>

        <div className="tg-nav-foot">
          <img src={appIcon} alt="Rubika" style={{ width: 20, height: 20, borderRadius: 6 }} />
          <span>روبیکا دسکتاپ غیررسمی • ضدتله‌متری</span>
        </div>
      </aside>
    </div>
  );
}
