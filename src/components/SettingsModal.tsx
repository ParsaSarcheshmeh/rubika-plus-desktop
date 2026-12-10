import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  Bell,
  Dices,
  FileJson,
  HardDrive,
  KeyRound,
  LogOut,
  Palette,
  RefreshCw,
  RotateCcw,
  ShieldCheck,
  Sliders,
  Sparkles,
  Trash2,
  User,
  X,
} from 'lucide-react';
import {
  computeWallpaperStyle,
  CURATED_THEMES,
  PROCEDURAL_WALLPAPERS,
  type CuratedThemePreset,
} from '../utils/proceduralWallpaper';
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
  onLockNow: () => void;
  onToast: (msg: string) => void;
  onLogout: () => void;
}

const ACCENTS = [
  { name: 'آبی روبیکا', value: '#1e88e5' },
  { name: 'آبی تلگرامی', value: '#2aabee' },
  { name: 'فیروزه‌ای', value: '#06b6d4' },
  { name: 'بنفش کیهانی', value: '#8b5cf6' },
  { name: 'نیلی', value: '#5e35b1' },
  { name: 'زرشکی', value: '#e11d48' },
  { name: 'کهربایی', value: '#f59e0b' },
];

const BUBBLE_THEMES = [
  { id: 'brand', label: 'هماهنگ برند' },
  { id: 'classic', label: 'کلاسیک' },
  { id: 'nebula', label: 'سحابی کیهانی' },
  { id: 'glass', label: 'شیشه‌ای مات' },
  { id: 'slate', label: 'اسلیت سرد' },
  { id: 'sepia', label: 'سپیا گرم' },
  { id: 'forest', label: 'سبز جنگلی' },
];

const WALLPAPER_INKS = ['auto', '#ffffff', '#0f172a', '#1e88e5', '#8b5cf6', '#38bdf8', '#f59e0b'];
const WALLPAPER_CANVAS_TINTS = [
  { id: '', label: 'خودکار' },
  { id: '#080a1a', label: 'فضای کهکشانی' },
  { id: '#071622', label: 'اقیانوس شب' },
  { id: '#130f1e', label: 'سحابی بنفش' },
  { id: '#d9ebff', label: 'آبی روشن' },
  { id: '#e1f2ef', label: 'فیروزه‌ای' },
  { id: '#f5ebd8', label: 'کاغذی' },
];

const FONTS = [
  { id: 'vazirmatn', label: 'وزیرمتن (پیش‌فرض)' },
  { id: 'system', label: 'فونت سیستم' },
  { id: 'rounded', label: 'گرد و نرم' },
  { id: 'mono', label: 'کدنویسی خوانا' },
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
  onLockNow,
  onToast,
  onLogout,
}: Props) {
  const [tab, setTab] = useState<'appearance' | 'privacy' | 'behavior' | 'account'>('appearance');
  const [prefs, setPrefs] = useState<AppPreferences>(session.prefs);
  const [pinInput, setPinInput] = useState('');
  const [cacheBytes, setCacheBytes] = useState(0);

  useEffect(() => {
    void invoke<number>('get_media_cache_size')
      .then(setCacheBytes)
      .catch(() => {});
  }, []);

  const commitPrefs = async (next: AppPreferences) => {
    setPrefs(next);
    const updated = await invoke<StoredSession>('save_preferences', { prefs: next });
    onUpdateSession(updated);
  };

  const handleClearCache = async () => {
    const freed = await invoke<number>('clear_media_cache');
    setCacheBytes(0);
    onToast(`کش رسانه‌ها پاک شد (${(freed / (1024 * 1024)).toFixed(2)} MB)`);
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

  const handleSavePin = async () => {
    try {
      const updated = await invoke<StoredSession>('set_app_pin', {
        pin: pinInput.trim(),
        autoLockMins: prefs.auto_lock_mins || 5,
      });
      setPinInput('');
      setPrefs(updated.prefs);
      onUpdateSession(updated);
      onToast('رمز عبور محلی با SHA-256 ذخیره شد');
    } catch (e) {
      onToast(String(e));
    }
  };

  const handleRemovePin = async () => {
    const updated = await invoke<StoredSession>('set_app_pin', { pin: null, autoLockMins: 0 });
    setPrefs(updated.prefs);
    onUpdateSession(updated);
    onToast('قفل رمز عبور غیرفعال شد');
  };

  const handleRotateFingerprint = async () => {
    const updated = await invoke<StoredSession>('rotate_device_fingerprint');
    onUpdateSession(updated);
    onToast('شناسه دستگاه تصادفی جدید ساخته شد');
  };

  const handleExportAudit = async () => {
    const report = await invoke<string>('export_privacy_report');
    await navigator.clipboard.writeText(report);
    onToast('گزارش امنیتی JSON در کلیپ‌بورد کپی شد');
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
            <span>حریم خصوصی و امنیت</span>
          </button>
          <button className={`settings-nav-btn ${tab === 'behavior' ? 'active' : ''}`} onClick={() => setTab('behavior')}>
            <Bell size={16} />
            <span>رفتار گفتگوها</span>
          </button>
          <button className={`settings-nav-btn ${tab === 'account' ? 'active' : ''}`} onClick={() => setTab('account')}>
            <User size={16} />
            <span>حساب کاربری</span>
          </button>
          <div style={{ marginTop: 'auto', fontSize: '0.72rem', color: 'var(--text-muted)' }}>
            نسخه ۰.۱.۰ • Cross-Platform
          </div>
        </div>

        <div className="settings-body">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 18 }}>
            <div style={{ fontWeight: 800, fontSize: '1rem', display: 'flex', alignItems: 'center', gap: 8 }}>
              <Sliders size={17} color="var(--tg-accent)" />
              <span>
                {tab === 'appearance' && 'ظاهر و شخصی‌سازی پیشرفته'}
                {tab === 'privacy' && 'امنیت، قفل برنامه و حریم خصوصی'}
                {tab === 'behavior' && 'رفتار گفتگو و ارسال'}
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
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>محیط شب برای استفاده راحت‌تر</div>
                </div>
                <input type="checkbox" checked={theme === 'dark'} onChange={onToggleTheme} className="rubika-check" />
              </div>

              <div className="setting-block">
                <div className="setting-title">رنگ اصلی و انتخاب دلخواه</div>
                <div className="swatch-row" style={{ alignItems: 'center', flexWrap: 'wrap' }}>
                  {ACCENTS.map((a) => (
                    <button
                      key={a.value}
                      className={`swatch-btn ${prefs.accent_color.toLowerCase() === a.value.toLowerCase() ? 'active' : ''}`}
                      style={{ background: a.value }}
                      onClick={() => void commitPrefs({ ...prefs, accent_color: a.value })}
                      title={a.name}
                    />
                  ))}
                  <input
                    type="color"
                    value={prefs.accent_color}
                    onChange={(e) => void commitPrefs({ ...prefs, accent_color: e.target.value })}
                    style={{ width: 32, height: 32, border: 'none', background: 'transparent', cursor: 'pointer' }}
                  />
                </div>
              </div>

              <div className="setting-block">
                <div className="setting-title" style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                  <Sparkles size={15} color="var(--tg-accent)" />
                  <span>پالت‌ها و صحنه‌های کیهانی آماده</span>
                </div>
                <div className="wp-curated-grid">
                  {CURATED_THEMES.map((preset: CuratedThemePreset) => {
                    const isMatch =
                      prefs.wallpaper === preset.wallpaper &&
                      prefs.accent_color.toLowerCase() === preset.accent_color.toLowerCase();
                    return (
                      <button
                        key={preset.id}
                        className={`wp-curated-card ${isMatch ? 'active' : ''}`}
                        onClick={() =>
                          void commitPrefs({
                            ...prefs,
                            accent_color: preset.accent_color,
                            wallpaper: preset.wallpaper,
                            wallpaper_bg: preset.wallpaper_bg,
                            wallpaper_color: preset.wallpaper_color,
                            wallpaper_opacity: preset.wallpaper_opacity,
                            wallpaper_seed: preset.wallpaper_seed,
                            wallpaper_scale: preset.wallpaper_scale,
                            bubble_theme: preset.bubble_theme,
                          })
                        }
                      >
                        <div className="wp-curated-dots">
                          {preset.swatches.map((sw, idx) => (
                            <span key={idx} className="wp-curated-dot" style={{ background: sw }} />
                          ))}
                        </div>
                        <div style={{ fontWeight: 800, fontSize: '0.78rem' }}>{preset.label}</div>
                        <div style={{ fontSize: '0.67rem', color: 'var(--text-secondary)' }}>{preset.subtitle}</div>
                      </button>
                    );
                  })}
                </div>
              </div>

              <div className="setting-block">
                <div className="setting-title">تم حباب‌های پیام</div>
                <div className="chip-grid" style={{ gridTemplateColumns: 'repeat(4, 1fr)' }}>
                  {BUBBLE_THEMES.map((b) => (
                    <button
                      key={b.id}
                      className={`choice-chip ${prefs.bubble_theme === b.id ? 'active' : ''}`}
                      onClick={() => void commitPrefs({ ...prefs, bubble_theme: b.id })}
                    >
                      {b.label}
                    </button>
                  ))}
                </div>
              </div>

              <div className="setting-block">
                <div className="setting-title">استودیو پس‌زمینه رویه‌محور و کهکشانی</div>

                <div className="wp-preview-box" style={computeWallpaperStyle(prefs, theme)}>
                  <div className="wp-preview-date">امروز</div>
                  <div className="wp-preview-bubble in">طرح کهکشانی و اشکال رنگی کاملاً محلی تولید شد</div>
                  <div className="wp-preview-bubble out">زیبا و بدون نیاز به اینترنت ✨</div>
                </div>

                <div className="wp-toolbar-row">
                  <button
                    className="wp-seed-btn"
                    onClick={() =>
                      void commitPrefs({
                        ...prefs,
                        wallpaper_seed: Math.floor(1 + Math.random() * 99999),
                      })
                    }
                    title="تولید چیدمان جدید برای الگو"
                  >
                    <Dices size={15} />
                    <span>بذر طرح جدید</span>
                    <span dir="ltr" style={{ opacity: 0.72 }}>#{prefs.wallpaper_seed || 42}</span>
                  </button>

                  {(prefs.wallpaper_bg || (prefs.wallpaper_color && prefs.wallpaper_color !== 'auto')) && (
                    <button
                      className="wp-seed-btn"
                      onClick={() =>
                        void commitPrefs({
                          ...prefs,
                          wallpaper_color: 'auto',
                          wallpaper_bg: '',
                          wallpaper_scale: 100,
                          wallpaper_opacity: 28,
                        })
                      }
                    >
                      <RotateCcw size={13} />
                      <span>بازنشانی رنگ‌ها</span>
                    </button>
                  )}
                </div>

                <div className="wp-art-grid">
                  {PROCEDURAL_WALLPAPERS.map((w) => {
                    const normalized =
                      prefs.wallpaper === w.id ||
                      (prefs.wallpaper === 'lines' && w.id === 'doodles') ||
                      (prefs.wallpaper === 'grid' && w.id === 'geo') ||
                      (prefs.wallpaper === 'dots' && w.id === 'constellation') ||
                      (prefs.wallpaper === 'topo' && w.id === 'aurora_waves');
                    const thumbBg =
                      w.cosmic ? '' : prefs.wallpaper_bg && !['#080a1a', '#071622', '#130f1e'].includes(prefs.wallpaper_bg) ? prefs.wallpaper_bg : '';
                    return (
                      <button
                        key={w.id}
                        className={`wp-art-card ${normalized ? 'active' : ''}`}
                        onClick={() =>
                          void commitPrefs({
                            ...prefs,
                            wallpaper: w.id,
                            wallpaper_bg: '',
                            wallpaper_opacity: w.cosmic && prefs.wallpaper_opacity < 24 ? 36 : prefs.wallpaper_opacity,
                          })
                        }
                        title={w.desc}
                      >
                        <div
                          className="wp-art-thumb"
                          style={computeWallpaperStyle(
                            {
                              ...prefs,
                              wallpaper: w.id,
                              wallpaper_bg: thumbBg,
                              wallpaper_opacity: Math.max(30, prefs.wallpaper_opacity),
                            },
                            theme,
                            { compact: true },
                          )}
                        />
                        <div className="wp-art-label">{w.label}</div>
                      </button>
                    );
                  })}
                </div>

                <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 12, marginBottom: 12 }}>
                  <div>
                    <div className="setting-sub" style={{ fontSize: '0.75rem', marginBottom: 4 }}>
                      درخشش و شدت نقش ({prefs.wallpaper_opacity}%)
                    </div>
                    <input
                      type="range"
                      min={2}
                      max={75}
                      value={Math.min(75, prefs.wallpaper_opacity)}
                      onChange={(e) => void commitPrefs({ ...prefs, wallpaper_opacity: Number(e.target.value) })}
                      style={{ width: '100%', accentColor: 'var(--tg-accent)' }}
                    />
                  </div>
                  <div>
                    <div className="setting-sub" style={{ fontSize: '0.75rem', marginBottom: 4 }}>
                      مقیاس الگو ({prefs.wallpaper_scale || 100}%)
                    </div>
                    <input
                      type="range"
                      min={60}
                      max={180}
                      step={5}
                      value={prefs.wallpaper_scale || 100}
                      onChange={(e) => void commitPrefs({ ...prefs, wallpaper_scale: Number(e.target.value) })}
                      style={{ width: '100%', accentColor: 'var(--tg-accent)' }}
                    />
                  </div>
                </div>

                <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8, flexWrap: 'wrap' }}>
                    <span style={{ fontSize: '0.76rem', color: 'var(--text-secondary)', fontWeight: 700 }}>رنگ نقش:</span>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                      {WALLPAPER_INKS.map((ink) => (
                        <button
                          key={ink}
                          className={`wp-mini-swatch ${(prefs.wallpaper_color || 'auto') === ink ? 'active' : ''}`}
                          style={{
                            background: ink === 'auto' ? 'var(--tg-accent)' : ink,
                            color: '#fff',
                          }}
                          onClick={() => void commitPrefs({ ...prefs, wallpaper_color: ink })}
                          title={ink === 'auto' ? 'هماهنگ با رنگ اصلی' : ink}
                        >
                          {ink === 'auto' ? 'ت' : ''}
                        </button>
                      ))}
                      <input
                        type="color"
                        value={prefs.wallpaper_color && prefs.wallpaper_color !== 'auto' ? prefs.wallpaper_color : prefs.accent_color}
                        onChange={(e) => void commitPrefs({ ...prefs, wallpaper_color: e.target.value })}
                        title="رنگ دلخواه نقش"
                        style={{ width: 26, height: 26, border: 'none', background: 'transparent', cursor: 'pointer' }}
                      />
                    </div>
                  </div>

                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8, flexWrap: 'wrap' }}>
                    <span style={{ fontSize: '0.76rem', color: 'var(--text-secondary)', fontWeight: 700 }}>رنگ بوم:</span>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                      {WALLPAPER_CANVAS_TINTS.map((t) => (
                        <button
                          key={t.id || 'auto'}
                          className={`wp-mini-swatch ${(prefs.wallpaper_bg || '') === t.id ? 'active' : ''}`}
                          style={{
                            background: t.id || 'var(--bg-chat-canvas)',
                            color: 'var(--text-primary)',
                          }}
                          onClick={() => void commitPrefs({ ...prefs, wallpaper_bg: t.id })}
                          title={t.label}
                        >
                          {t.id === '' ? 'ت' : ''}
                        </button>
                      ))}
                      <input
                        type="color"
                        value={prefs.wallpaper_bg || '#d9ebff'}
                        onChange={(e) => void commitPrefs({ ...prefs, wallpaper_bg: e.target.value })}
                        title="رنگ دلخواه بوم گفتگو"
                        style={{ width: 26, height: 26, border: 'none', background: 'transparent', cursor: 'pointer' }}
                      />
                    </div>
                  </div>
                </div>
              </div>

              <div className="setting-block">
                <div className="setting-title">نوع قلم (Font Family)</div>
                <div className="chip-grid">
                  {FONTS.map((f) => (
                    <button
                      key={f.id}
                      className={`choice-chip ${prefs.font_family === f.id ? 'active' : ''}`}
                      onClick={() => void commitPrefs({ ...prefs, font_family: f.id })}
                    >
                      {f.label}
                    </button>
                  ))}
                </div>
              </div>

              <div className="setting-block">
                <div className="setting-title">اندازه متن پیام‌ها ({prefs.font_size}px)</div>
                <input
                  type="range"
                  min={12}
                  max={19}
                  value={prefs.font_size}
                  onChange={(e) => void commitPrefs({ ...prefs, font_size: Number(e.target.value) })}
                  style={{ width: '100%', accentColor: 'var(--tg-accent)' }}
                />
              </div>

              <div className="setting-block">
                <div className="setting-title">گردی گوشه حباب پیام‌ها ({prefs.bubble_radius}px)</div>
                <input
                  type="range"
                  min={4}
                  max={24}
                  value={prefs.bubble_radius}
                  onChange={(e) => void commitPrefs({ ...prefs, bubble_radius: Number(e.target.value) })}
                  style={{ width: '100%', accentColor: 'var(--tg-accent)' }}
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
                  className="rubika-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>انیمیشن‌های اسپرینگ و حرکتی</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>حالت کاهش حرکت در صورت خاموش بودن</div>
                </div>
                <input
                  type="checkbox"
                  checked={prefs.animations_enabled}
                  onChange={() => void commitPrefs({ ...prefs, animations_enabled: !prefs.animations_enabled })}
                  className="rubika-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>ابزارک سریع روی حباب پیام‌ها</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>نمایش پاسخ و هدایت هنگام حرکت ماوس</div>
                </div>
                <input
                  type="checkbox"
                  checked={prefs.show_hover_tools}
                  onChange={() => void commitPrefs({ ...prefs, show_hover_tools: !prefs.show_hover_tools })}
                  className="rubika-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>نمایش شمارنده مسدودسازی در نوار عنوان</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>نشانگر امنیتی بالای پنجره</div>
                </div>
                <input
                  type="checkbox"
                  checked={prefs.show_titlebar_status}
                  onChange={() => void commitPrefs({ ...prefs, show_titlebar_status: !prefs.show_titlebar_status })}
                  className="rubika-check"
                />
              </div>
            </div>
          )}

          {tab === 'privacy' && (
            <div className="settings-section">
              <div className="setting-block">
                <div className="setting-title" style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                  <KeyRound size={15} color="var(--tg-accent)" />
                  <span>قفل رمز عبور محلی ({session.has_pin ? 'فعال' : 'غیرفعال'})</span>
                </div>
                <div style={{ display: 'flex', gap: 8, marginBottom: 8 }}>
                  <input
                    type="password"
                    className="rubika-input"
                    style={{ marginBottom: 0, flex: 1 }}
                    placeholder={session.has_pin ? 'رمز جدید برای تغییر...' : 'حداقل ۴ کاراکتر...'}
                    value={pinInput}
                    onChange={(e) => setPinInput(e.target.value)}
                    dir="ltr"
                  />
                  <button type="button" className="btn-primary" style={{ width: 'auto', padding: '0 14px' }} onClick={() => void handleSavePin()}>
                    ذخیره رمز
                  </button>
                </div>
                <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8, flexWrap: 'wrap' }}>
                  <div style={{ fontSize: '0.76rem', color: 'var(--text-secondary)' }}>قفل خودکار پس از عدم فعالیت:</div>
                  <div style={{ display: 'flex', gap: 4 }}>
                    {[0, 1, 5, 15].map((mins) => (
                      <button
                        key={mins}
                        type="button"
                        className={`choice-chip ${prefs.auto_lock_mins === mins ? 'active' : ''}`}
                        style={{ padding: '4px 9px' }}
                        onClick={() => void commitPrefs({ ...prefs, auto_lock_mins: mins })}
                      >
                        {mins === 0 ? 'خاموش' : `${mins} دقیقه`}
                      </button>
                    ))}
                  </div>
                </div>
                {session.has_pin && (
                  <div style={{ display: 'flex', gap: 8, marginTop: 10 }}>
                    <button type="button" className="btn-ghost" style={{ marginTop: 0 }} onClick={() => { onClose(); onLockNow(); }}>
                      قفل فوری اکنون
                    </button>
                    <button type="button" className="btn-ghost" style={{ marginTop: 0, color: '#e53935' }} onClick={() => void handleRemovePin()}>
                      حذف رمز عبور
                    </button>
                  </div>
                )}
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>پرده حریم خصوصی (تار کردن سایدبار)</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>جلوگیری از خوانده شدن پیام‌ها توسط اطرافیان</div>
                </div>
                <input
                  type="checkbox"
                  checked={prefs.privacy_blur}
                  onChange={() => void commitPrefs({ ...prefs, privacy_blur: !prefs.privacy_blur })}
                  className="rubika-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>پاک‌سازی ردیاب لینک‌ها (UTM Guard)</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>حذف پارامترهای ردیابی پیش از باز شدن لینک خارجی</div>
                </div>
                <input
                  type="checkbox"
                  checked={prefs.guard_links}
                  onChange={() => void commitPrefs({ ...prefs, guard_links: !prefs.guard_links })}
                  className="rubika-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>حالت روح (Ghost Mode)</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>مسدودسازی متد seenChats و تیک خواندن</div>
                </div>
                <input type="checkbox" checked={privacy.ghost_mode} onChange={toggleGhost} className="rubika-check" />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>حذف مشخصات دستگاه</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>
                    هش فعلی: <span dir="ltr">{session.device_hash_hex.slice(0, 12)}...</span>
                  </div>
                </div>
                <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                  <button type="button" className="icon-btn" onClick={() => void handleRotateFingerprint()} title="ساخت شناسه تصادفی جدید">
                    <RefreshCw size={15} />
                  </button>
                  <input type="checkbox" checked={privacy.strip_fingerprints} onChange={toggleFingerprints} className="rubika-check" />
                </div>
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>بارگذاری خودکار تصاویر و استیکرها</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>خاموش کردن برای کاهش درخواست خودکار به CDN</div>
                </div>
                <input
                  type="checkbox"
                  checked={prefs.auto_load_media ?? true}
                  onChange={() => void commitPrefs({ ...prefs, auto_load_media: !(prefs.auto_load_media ?? true) })}
                  className="rubika-check"
                />
              </div>

              <div className="setting-block" style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                  <HardDrive size={16} color="var(--tg-accent)" />
                  <div>
                    <div style={{ fontWeight: 700, fontSize: '0.84rem' }}>حافظه پنهان رسانه‌ها</div>
                    <div style={{ fontSize: '0.73rem', color: 'var(--text-secondary)' }}>
                      حجم فعلی: {(cacheBytes / (1024 * 1024)).toFixed(2)} MB
                    </div>
                  </div>
                </div>
                <button
                  type="button"
                  className="btn-ghost"
                  style={{ width: 'auto', marginTop: 0, padding: '6px 12px', display: 'inline-flex', alignItems: 'center', gap: 5 }}
                  onClick={() => void handleClearCache()}
                >
                  <Trash2 size={14} />
                  <span>پاک کردن کش</span>
                </button>
              </div>

              <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8 }}>
                <button
                  className="btn-ghost"
                  style={{ marginTop: 0 }}
                  onClick={() => {
                    onClose();
                    onOpenPrivacyDrawer();
                  }}
                >
                  گزارش زنده فایروال ({privacy.blocked_count})
                </button>
                <button
                  className="btn-ghost"
                  style={{ marginTop: 0, display: 'inline-flex', alignItems: 'center', justifyContent: 'center', gap: 6 }}
                  onClick={() => void handleExportAudit()}
                >
                  <FileJson size={14} />
                  <span>کپی ممیزی JSON</span>
                </button>
              </div>
            </div>
          )}

          {tab === 'behavior' && (
            <div className="settings-section">
              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>ارسال پیام با کلید Enter</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>خط جدید با Shift + Enter</div>
                </div>
                <input
                  type="checkbox"
                  checked={prefs.send_on_enter}
                  onChange={() => void commitPrefs({ ...prefs, send_on_enter: !prefs.send_on_enter })}
                  className="rubika-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>افکت صوتی پیام</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>پخش صدای ملایم هنگام ارسال</div>
                </div>
                <input
                  type="checkbox"
                  checked={prefs.sound_enabled}
                  onChange={() => void commitPrefs({ ...prefs, sound_enabled: !prefs.sound_enabled })}
                  className="rubika-check"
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
                خروج از حساب و پاک‌سازی نشست محلی
              </button>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
