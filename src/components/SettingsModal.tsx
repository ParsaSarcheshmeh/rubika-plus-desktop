import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Bell, LogOut, Palette, ShieldCheck, Sliders, User, X } from 'lucide-react';
import type { AppPreferences, PrivacySnapshot, StoredSession } from '../types';

interface Props {
  session: StoredSession;
  privacy: PrivacySnapshot;
  theme: 'light' | 'dark';
  onClose: () => void;
  onToggleTheme: () => void;
  onUpdateSession: (s: StoredSession) => void;
  onUpdatePrivacy: (p: PrivacySnapshot) => void;
  onOpenPrivacyDrawer: () => void;
  onLogout: () => void;
}

const ACCENTS = [
  { name: 'آبی روبیکا', value: '#1e88e5' },
  { name: 'فیروزه‌ای', value: '#00a896' },
  { name: 'نیلی', value: '#4f46e5' },
  { name: 'یاقوتی', value: '#e11d48' },
  { name: 'کهربایی', value: '#d97706' },
];

const WALLPAPERS = [
  { id: 'clean', label: 'ساده و خلوت' },
  { id: 'lines', label: 'خطوط مورب نرم' },
  { id: 'grid', label: 'شبکه هندسی' },
  { id: 'sky', label: 'آبی ملایم' },
];

export function SettingsModal({
  session,
  privacy,
  theme,
  onClose,
  onToggleTheme,
  onUpdateSession,
  onUpdatePrivacy,
  onOpenPrivacyDrawer,
  onLogout,
}: Props) {
  const [tab, setTab] = useState<'account' | 'appearance' | 'privacy' | 'behavior'>('appearance');
  const [prefs, setPrefs] = useState<AppPreferences>(session.prefs);

  const commitPrefs = async (next: AppPreferences) => {
    setPrefs(next);
    const updated = await invoke<StoredSession>('save_preferences', { prefs: next });
    onUpdateSession(updated);
  };

  const toggleGhost = async () => {
    const next = await invoke<PrivacySnapshot>('set_privacy_options', {
      ghostMode: !privacy.ghost_mode,
      stripFingerprints: privacy.strip_fingerprints,
    });
    onUpdatePrivacy(next);
  };

  const toggleFingerprints = async () => {
    const next = await invoke<PrivacySnapshot>('set_privacy_options', {
      ghostMode: privacy.ghost_mode,
      stripFingerprints: !privacy.strip_fingerprints,
    });
    onUpdatePrivacy(next);
  };

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="settings-modal" onClick={(e) => e.stopPropagation()}>
        <div className="settings-nav">
          <div style={{ fontWeight: 800, fontSize: '1.05rem', marginBottom: 14 }}>تنظیمات روبیکا</div>
          <button className={`settings-nav-btn ${tab === 'appearance' ? 'active' : ''}`} onClick={() => setTab('appearance')}>
            <Palette size={16} />
            <span>ظاهر و شخصی‌سازی</span>
          </button>
          <button className={`settings-nav-btn ${tab === 'privacy' ? 'active' : ''}`} onClick={() => setTab('privacy')}>
            <ShieldCheck size={16} />
            <span>حریم خصوصی</span>
          </button>
          <button className={`settings-nav-btn ${tab === 'behavior' ? 'active' : ''}`} onClick={() => setTab('behavior')}>
            <Bell size={16} />
            <span>رفتار و صدا</span>
          </button>
          <button className={`settings-nav-btn ${tab === 'account' ? 'active' : ''}`} onClick={() => setTab('account')}>
            <User size={16} />
            <span>حساب کاربری</span>
          </button>
        </div>

        <div className="settings-body">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 18 }}>
            <div style={{ fontWeight: 800, fontSize: '1rem', display: 'flex', alignItems: 'center', gap: 8 }}>
              <Sliders size={17} color="var(--rubika-primary)" />
              <span>
                {tab === 'appearance' && 'ظاهر و شخصی‌سازی'}
                {tab === 'privacy' && 'حریم خصوصی و کلیدها'}
                {tab === 'behavior' && 'رفتار گفتگو و صدا'}
                {tab === 'account' && 'حساب کاربری و نشست'}
              </span>
            </div>
            <button className="icon-btn" onClick={onClose}>
              <X size={18} />
            </button>
          </div>

          {tab === 'appearance' && (
            <div className="settings-section">
              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>پوسته تاریک (Dark Mode)</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>مناسب استفاده طولانی‌مدت در شب</div>
                </div>
                <input type="checkbox" checked={theme === 'dark'} onChange={onToggleTheme} className="app-check" />
              </div>

              <div className="setting-block">
                <div className="setting-title">رنگ اصلی برنامه</div>
                <div className="swatch-row">
                  {ACCENTS.map((a) => (
                    <button
                      key={a.value}
                      className={`swatch-btn ${prefs.accent_color === a.value ? 'active' : ''}`}
                      style={{ background: a.value }}
                      onClick={() => void commitPrefs({ ...prefs, accent_color: a.value })}
                      title={a.name}
                    />
                  ))}
                </div>
              </div>

              <div className="setting-block">
                <div className="setting-title">طرح پس‌زمینه گفتگو</div>
                <div className="chip-grid">
                  {WALLPAPERS.map((w) => (
                    <button
                      key={w.id}
                      className={`choice-chip ${prefs.wallpaper === w.id ? 'active' : ''}`}
                      onClick={() => void commitPrefs({ ...prefs, wallpaper: w.id })}
                    >
                      {w.label}
                    </button>
                  ))}
                </div>
              </div>

              <div className="setting-block">
                <div className="setting-title">اندازه متن پیام‌ها ({prefs.font_size}px)</div>
                <input
                  type="range"
                  min={12}
                  max={18}
                  value={prefs.font_size}
                  onChange={(e) => void commitPrefs({ ...prefs, font_size: Number(e.target.value) })}
                  style={{ width: '100%', accentColor: 'var(--rubika-primary)' }}
                />
              </div>

              <div className="setting-block">
                <div className="setting-title">گردی گوشه حباب‌ها ({prefs.bubble_radius}px)</div>
                <input
                  type="range"
                  min={8}
                  max={22}
                  value={prefs.bubble_radius}
                  onChange={(e) => void commitPrefs({ ...prefs, bubble_radius: Number(e.target.value) })}
                  style={{ width: '100%', accentColor: 'var(--rubika-primary)' }}
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>نمای فشرده لیست گفتگوها</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>فاصله کمتر بین ردیف‌ها</div>
                </div>
                <input
                  type="checkbox"
                  checked={prefs.compact_mode}
                  onChange={() => void commitPrefs({ ...prefs, compact_mode: !prefs.compact_mode })}
                  className="app-check"
                />
              </div>
            </div>
          )}

          {tab === 'privacy' && (
            <div className="settings-section">
              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>حالت روح (Ghost Mode)</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>مسدودسازی seenChats، sendTyping و setStatus</div>
                </div>
                <input type="checkbox" checked={privacy.ghost_mode} onChange={toggleGhost} className="app-check" />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>حذف اثرانگشت سخت‌افزاری</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>عدم ارسال مدل و مشخصات سیستم واقعی</div>
                </div>
                <input type="checkbox" checked={privacy.strip_fingerprints} onChange={toggleFingerprints} className="app-check" />
              </div>

              <button
                className="btn-ghost"
                onClick={() => {
                  onClose();
                  onOpenPrivacyDrawer();
                }}
              >
                گزارش کامل سپر حریم خصوصی ({privacy.blocked_count} مسدودشده)
              </button>
            </div>
          )}

          {tab === 'behavior' && (
            <div className="settings-section">
              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>ارسال با کلید Enter</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>برای خط جدید Shift + Enter بزنید</div>
                </div>
                <input
                  type="checkbox"
                  checked={prefs.send_on_enter}
                  onChange={() => void commitPrefs({ ...prefs, send_on_enter: !prefs.send_on_enter })}
                  className="app-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>صدای نرم ارسال پیام</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>پخش افکت کوتاه هنگام ارسال</div>
                </div>
                <input
                  type="checkbox"
                  checked={prefs.sound_enabled}
                  onChange={() => void commitPrefs({ ...prefs, sound_enabled: !prefs.sound_enabled })}
                  className="app-check"
                />
              </div>
            </div>
          )}

          {tab === 'account' && (
            <div className="settings-section">
              <div className="setting-block">
                <div style={{ fontWeight: 800, fontSize: '0.98rem' }}>{session.display_name || 'کاربر روبیکا'}</div>
                <div style={{ fontSize: '0.8rem', color: 'var(--text-secondary)', marginTop: 4 }}>
                  شماره: {session.phone || 'ثبت‌نشده'} • حالت: {session.mode}
                </div>
              </div>
              <button
                className="btn-ghost"
                style={{ color: '#d63031', borderColor: 'rgba(214,48,49,0.3)', display: 'flex', alignItems: 'center', justifyContent: 'center', gap: 6 }}
                onClick={onLogout}
              >
                <LogOut size={15} />
                خروج و پاک‌سازی کلیدهای RSA و نشست محلی
              </button>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
