import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  Bell,
  Bolt,
  Dices,
  FileJson,
  Folder,
  HardDrive,
  ImagePlus,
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
import { AppIconBadge } from './BrandArt';
import { LivingWallpaper } from './LivingWallpaper';
import {
  computeWallpaperStyle,
  CURATED_THEMES,
  normalizePatternId,
  PROCEDURAL_WALLPAPERS,
  type CuratedThemePreset,
} from '../utils/proceduralWallpaper';
import {
  compressCustomWallpaper,
  loadSnippets,
  saveSnippets,
  type ClientPowerSettings,
  type QuickSnippet,
} from '../utils/clientFeatures';
import {
  APP_ICONS,
  applyRuntimeWindowIcon,
  THEME_SKINS,
  type BrandId,
} from '../utils/themeSkins';
import type { AppPreferences, PrivacySnapshot, StoredSession } from '../types';

interface Props {
  brand?: BrandId;
  session: StoredSession;
  privacy: PrivacySnapshot;
  power: ClientPowerSettings;
  theme: 'light' | 'dark';
  onClose: () => void;
  onToggleTheme: () => void;
  onUpdateSession: (s: StoredSession) => void;
  onUpdatePrivacy: (p: PrivacySnapshot) => void;
  onUpdatePower: (p: ClientPowerSettings) => void;
  onOpenPrivacyDrawer: () => void;
  onLockNow: () => void;
  onToast: (msg: string) => void;
  onLogout: () => void;
}

const ACCENTS = [
  { name: 'آبی روبیکا', value: '#4f6ef7' },
  { name: 'آبی تلگرامی', value: '#2aabee' },
  { name: 'آبی اقیانوسی', value: '#06b6d4' },
  { name: 'بنفش کیهانی', value: '#8b5cf6' },
  { name: 'بنفش عمیق', value: '#7c3aed' },
  { name: 'یاقوتی', value: '#e11d48' },
  { name: 'کهربایی', value: '#d97706' },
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

const WALLPAPER_INKS = ['auto', '#ffffff', '#0f172a', '#4f6ef7', '#8b5cf6', '#38bdf8', '#d97706'];
const WALLPAPER_CANVAS_TINTS = [
  { id: '', label: 'خودکار' },
  { id: '#08242b', label: 'فیروزه شب' },
  { id: '#061a23', label: 'شفق عمیق' },
  { id: '#0b1024', label: 'کویر شب' },
  { id: '#d7f0e5', label: 'باغ زمرد' },
  { id: '#d6ebfa', label: 'آسمانی' },
  { id: '#f5ebd8', label: 'کاغذ کاهی' },
];

const FONTS = [
  { id: 'vazirmatn', label: 'وزیرمتن (پیش‌فرض)' },
  { id: 'system', label: 'فونت سیستم' },
  { id: 'rounded', label: 'گرد و نرم' },
  { id: 'mono', label: 'کدنویسی خوانا' },
];

export function SettingsModal({
  brand = 'rubika',
  session,
  privacy,
  power,
  theme,
  onClose,
  onToggleTheme,
  onUpdateSession,
  onUpdatePrivacy,
  onUpdatePower,
  onOpenPrivacyDrawer,
  onLockNow,
  onToast,
  onLogout,
}: Props) {
  const [tab, setTab] = useState<'appearance' | 'privacy' | 'behavior' | 'folders' | 'snippets' | 'storage' | 'account'>('appearance');
  const [prefs, setPrefs] = useState<AppPreferences>(session.prefs);
  const [pinInput, setPinInput] = useState('');
  const [cacheBytes, setCacheBytes] = useState<number>(0);
  const wpFileRef = useRef<HTMLInputElement>(null);

  // Local v1.0.3 granular QoL state
  const storageKeyPrefix = `plus_v2_${brand}`;
  const [ghostFlags, setGhostFlags] = useState<{ read: boolean; typing: boolean; online: boolean }>(() => {
    try {
      const raw = localStorage.getItem(`${storageKeyPrefix}_ghost`);
      return raw ? (JSON.parse(raw) as { read: boolean; typing: boolean; online: boolean }) : { read: privacy.ghost_mode, typing: privacy.ghost_mode, online: privacy.ghost_mode };
    } catch {
      return { read: true, typing: true, online: true };
    }
  });
  const [confirmBeforeCall, setConfirmBeforeCall] = useState<boolean>(() => localStorage.getItem(`${storageKeyPrefix}_confirm_call`) !== 'false');
  const [doubleTapEmoji, setDoubleTapEmoji] = useState<string>(() => localStorage.getItem(`${storageKeyPrefix}_dt_emoji`) || '❤️');
  const [mutedKeywords, setMutedKeywords] = useState<string[]>(() => {
    try {
      const raw = localStorage.getItem(`${storageKeyPrefix}_keywords`);
      return raw ? (JSON.parse(raw) as string[]) : ['تبلیغات', 'وام فوری'];
    } catch {
      return ['تبلیغات', 'وام فوری'];
    }
  });
  const [kwInput, setKwInput] = useState('');
  const [snippets, setSnippets] = useState<QuickSnippet[]>(() => loadSnippets(brand));
  const [snipTrigger, setSnipTrigger] = useState('');
  const [snipBody, setSnipBody] = useState('');

  const updateGhostFlags = async (next: { read: boolean; typing: boolean; online: boolean }) => {
    setGhostFlags(next);
    localStorage.setItem(`${storageKeyPrefix}_ghost`, JSON.stringify(next));
    const anyGhost = next.read || next.typing || next.online;
    if (anyGhost !== privacy.ghost_mode) {
      const res = await invoke<PrivacySnapshot>('set_privacy_options', {
        ghostMode: anyGhost,
        stripFingerprints: privacy.strip_fingerprints,
      });
      onUpdatePrivacy(res);
    }
  };

  useEffect(() => {
    void invoke<number>('get_media_cache_size').then(setCacheBytes).catch(() => {});
  }, []);

  const commitPrefs = async (next: AppPreferences) => {
    setPrefs(next);
    const updated = await invoke<StoredSession>('save_preferences', { prefs: next });
    onUpdateSession(updated);
  };

  const handleUploadWallpaper = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = '';
    if (!file) return;
    try {
      const dataUrl = await compressCustomWallpaper(file);
      onUpdatePower({ ...power, customWallpaperUrl: dataUrl });
      onToast('تصویر پس‌زمینه دلخواه اعمال شد');
    } catch (err) {
      onToast(String(err));
    }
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
    const updated = await invoke<StoredSession>('set_app_pin', {
      pin: null,
      autoLockMins: 0,
    });
    setPrefs(updated.prefs);
    onUpdateSession(updated);
    onToast('قفل رمز عبور غیرفعال شد');
  };

  const handleRotateFingerprint = async () => {
    const updated = await invoke<StoredSession>('rotate_device_fingerprint');
    onUpdateSession(updated);
    onToast('شناسه دستگاه تصادفی جدید ساخته شد');
  };

  const handleClearCache = async () => {
    const freed = await invoke<number>('clear_media_cache');
    setCacheBytes(0);
    onToast(`${(freed / 1024).toFixed(1)} KB حافظه رسانه پاک‌سازی شد`);
  };

  const handleExportAudit = async () => {
    const report = await invoke<string>('export_privacy_report');
    await navigator.clipboard.writeText(report);
    onToast('گزارش امنیتی JSON در کلیپ‌بورد کپی شد');
  };

  const activePattern = normalizePatternId(prefs.wallpaper);

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="settings-modal" onClick={(e) => e.stopPropagation()}>
        <div className="settings-nav">
          <div style={{ fontWeight: 800, fontSize: '1.05rem', marginBottom: 14 }}>تنظیمات روبیکا</div>
          <button className={`settings-nav-btn ${tab === 'appearance' ? 'active' : ''}`} onClick={() => setTab('appearance')}>
            <Palette size={16} />
            <span>ظاهر و پس‌زمینه زنده</span>
          </button>
          <button className={`settings-nav-btn ${tab === 'privacy' ? 'active' : ''}`} onClick={() => setTab('privacy')}>
            <ShieldCheck size={16} />
            <span>حریم خصوصی پیشرفته</span>
          </button>
          <button className={`settings-nav-btn ${tab === 'behavior' ? 'active' : ''}`} onClick={() => setTab('behavior')}>
            <Bell size={16} />
            <span>رفتار و میانبرها</span>
          </button>
          <button className={`settings-nav-btn ${tab === 'folders' ? 'active' : ''}`} onClick={() => setTab('folders')}>
            <Folder size={16} />
            <span>پوشه‌ها و فیلتر تبلیغات</span>
          </button>
          <button className={`settings-nav-btn ${tab === 'snippets' ? 'active' : ''}`} onClick={() => setTab('snippets')}>
            <Bolt size={16} />
            <span>پاسخ‌های آماده (/)</span>
          </button>
          <button className={`settings-nav-btn ${tab === 'storage' ? 'active' : ''}`} onClick={() => setTab('storage')}>
            <HardDrive size={16} />
            <span>حافظه و پشتیبان</span>
          </button>
          <button className={`settings-nav-btn ${tab === 'account' ? 'active' : ''}`} onClick={() => setTab('account')}>
            <User size={16} />
            <span>حساب کاربری</span>
          </button>
          <div style={{ marginTop: 'auto', fontSize: '0.72rem', color: 'var(--text-muted)' }}>
            نسخه 1.0.3 • هسته Rust
          </div>
        </div>

        <div className="settings-body">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 18 }}>
            <div style={{ fontWeight: 800, fontSize: '1rem', display: 'flex', alignItems: 'center', gap: 8 }}>
              <Sliders size={17} color="var(--tg-accent)" />
              <span>
                {tab === 'appearance' && 'استودیو ظاهر و پس‌زمینه زنده'}
                {tab === 'privacy' && 'سپر حریم خصوصی، حالت روح و قفل'}
                {tab === 'behavior' && 'رفتار گفتگو و کلیدهای میانبر'}
                {tab === 'folders' && 'پوشه‌ها و مسدودسازی کلیدواژه‌های تبلیغاتی'}
                {tab === 'snippets' && 'مدیریت پاسخ‌های آماده (/اسنیپت)'}
                {tab === 'storage' && 'حافظه پنهان و پشتیبان‌گیری JSON'}
                {tab === 'account' && 'حساب کاربری و نشست'}
              </span>
            </div>
            <button className="icon-btn" onClick={onClose}>
              <X size={18} />
            </button>
          </div>

          {tab === 'appearance' && (
            <div className="settings-section">
              <div className="setting-block">
                <div className="setting-title" style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                  <Sparkles size={15} color="var(--tg-accent)" />
                  <span>پوسته طراحی کامل (Native Design Skins)</span>
                </div>
                <div className="skin-grid">
                  {THEME_SKINS.map((sk) => (
                    <button
                      key={sk.id}
                      type="button"
                      className={`skin-card ${(power.themeSkin || 'atelier') === sk.id ? 'active' : ''}`}
                      onClick={() => {
                        onUpdatePower({ ...power, themeSkin: sk.id });
                        if (sk.suggestedTheme && sk.suggestedTheme !== theme) {
                          onToggleTheme();
                        }
                        onToast(`پوسته «${sk.label}» فعال شد`);
                      }}
                    >
                      <div className="skin-swatches">
                        {sk.preview.map((c, idx) => (
                          <span key={idx} className="skin-swatch" style={{ background: c }} />
                        ))}
                      </div>
                      <div className="skin-label">{sk.label}</div>
                      <div className="skin-desc">{sk.desc}</div>
                    </button>
                  ))}
                </div>
              </div>

              <div className="setting-block">
                <div className="setting-title" style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                  <Palette size={15} color="var(--tg-accent)" />
                  <span>انتخاب آیکون اختصاصی برنامه (تغییر آنی نوار وظیفه و پنجره)</span>
                </div>
                <div className="icon-picker-grid">
                  {APP_ICONS.map((ic) => (
                    <button
                      key={ic.id}
                      type="button"
                      className={`icon-pick-card ${(power.appIcon || 'jewel') === ic.id ? 'active' : ''}`}
                      onClick={() => {
                        onUpdatePower({ ...power, appIcon: ic.id });
                        void applyRuntimeWindowIcon(brand, ic.id);
                        onToast(`آیکون «${ic.label}» اعمال شد ✨`);
                      }}
                    >
                      <AppIconBadge brand={brand} iconId={ic.id} size={46} />
                      <span className="icon-pick-name">{ic.label}</span>
                      <span className="icon-pick-sub">{ic.subtitle}</span>
                    </button>
                  ))}
                </div>
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>پوسته تاریک (Dark Mode)</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>کاهش خستگی چشم در محیط کم‌نور</div>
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
                    title="انتخاب رنگ دلخواه"
                    style={{ width: 32, height: 32, border: 'none', background: 'transparent', cursor: 'pointer' }}
                  />
                </div>
              </div>

              <div className="setting-block">
                <div className="setting-title" style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                  <Sparkles size={15} color="var(--tg-accent)" />
                  <span>صحنه‌های زنده و دست‌چین‌شده</span>
                </div>
                <div className="wp-curated-grid">
                  {CURATED_THEMES.map((preset: CuratedThemePreset) => {
                    const isMatch =
                      activePattern === preset.wallpaper &&
                      prefs.accent_color.toLowerCase() === preset.accent_color.toLowerCase() &&
                      !power.customWallpaperUrl;
                    return (
                      <button
                        key={preset.id}
                        className={`wp-curated-card ${isMatch ? 'active' : ''}`}
                        onClick={() => {
                          if (power.customWallpaperUrl) {
                            onUpdatePower({ ...power, customWallpaperUrl: '' });
                          }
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
                          });
                        }}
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
                <div className="setting-title">استودیو پس‌زمینه زنده (Living Mesh & Custom Photo)</div>

                <div className="wp-preview-box wp-preview-living">
                  <LivingWallpaper prefs={prefs} power={power} theme={theme} />
                  <div className="wp-preview-content" style={{ fontSize: `${prefs.font_size}px` }}>
                    <div className="wp-preview-date">امروز</div>
                    <div className="wp-preview-bubble in" style={{ borderRadius: `${prefs.bubble_radius}px` }}>
                      نور زنده، تایپوگرافی وزیرمتن و ظاهر اختصاصی گفتگو
                    </div>
                    <div className="wp-preview-bubble out" style={{ borderRadius: `${prefs.bubble_radius}px` }}>
                      تغییرات اندازه متن و گردی حباب را همین‌جا زنده ببینید ✨
                    </div>
                  </div>
                </div>

                <div className="wp-toolbar-row">
                  <input
                    ref={wpFileRef}
                    type="file"
                    accept="image/*"
                    style={{ display: 'none' }}
                    onChange={(e) => void handleUploadWallpaper(e)}
                  />
                  <button
                    type="button"
                    className="wp-seed-btn"
                    onClick={() => wpFileRef.current?.click()}
                  >
                    <ImagePlus size={14} />
                    <span>انتخاب تصویر دلخواه</span>
                  </button>

                  {power.customWallpaperUrl && (
                    <button
                      type="button"
                      className="wp-seed-btn"
                      style={{ color: '#ef4444' }}
                      onClick={() => onUpdatePower({ ...power, customWallpaperUrl: '' })}
                    >
                      <Trash2 size={13} />
                      <span>حذف تصویر</span>
                    </button>
                  )}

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
                    <span>چیدمان جدید</span>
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
                          wallpaper_opacity: 26,
                        })
                      }
                    >
                      <RotateCcw size={13} />
                      <span>بازنشانی</span>
                    </button>
                  )}
                </div>

                <div className="wp-art-grid">
                  {PROCEDURAL_WALLPAPERS.map((w) => {
                    const isSelected = activePattern === w.id && !power.customWallpaperUrl;
                    return (
                      <button
                        key={w.id}
                        className={`wp-art-card ${isSelected ? 'active' : ''}`}
                        onClick={() => {
                          if (power.customWallpaperUrl) {
                            onUpdatePower({ ...power, customWallpaperUrl: '' });
                          }
                          void commitPrefs({
                            ...prefs,
                            wallpaper: w.id,
                            wallpaper_bg: '',
                          });
                        }}
                        title={w.desc}
                      >
                        <div
                          className="wp-art-thumb"
                          style={computeWallpaperStyle(
                            {
                              ...prefs,
                              wallpaper: w.id,
                              wallpaper_bg: '',
                              wallpaper_opacity: Math.max(32, prefs.wallpaper_opacity),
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

                <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 12, marginBottom: 10 }}>
                  <div>
                    <div className="setting-sub" style={{ fontSize: '0.75rem', marginBottom: 4 }}>
                      وضوح نقش ({prefs.wallpaper_opacity}%)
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
                  <div>
                    <div className="setting-sub" style={{ fontSize: '0.75rem', marginBottom: 4 }}>
                      تار کردن پس‌زمینه ({power.wallpaperBlur}px)
                    </div>
                    <input
                      type="range"
                      min={0}
                      max={14}
                      value={power.wallpaperBlur}
                      onChange={(e) => onUpdatePower({ ...power, wallpaperBlur: Number(e.target.value) })}
                      style={{ width: '100%', accentColor: 'var(--tg-accent)' }}
                    />
                  </div>
                  <div>
                    <div className="setting-sub" style={{ fontSize: '0.75rem', marginBottom: 4 }}>
                      تیرگی محافظ چشم ({power.wallpaperDim}%)
                    </div>
                    <input
                      type="range"
                      min={0}
                      max={55}
                      value={power.wallpaperDim}
                      onChange={(e) => onUpdatePower({ ...power, wallpaperDim: Number(e.target.value) })}
                      style={{ width: '100%', accentColor: 'var(--tg-accent)' }}
                    />
                  </div>
                </div>

                <div className="toggle-row" style={{ marginBottom: 10 }}>
                  <div>
                    <div style={{ fontWeight: 700, fontSize: '0.82rem' }}>حرکت ملایم نور پس‌زمینه (Ambient Motion)</div>
                    <div style={{ fontSize: '0.71rem', color: 'var(--text-secondary)' }}>تنفس آرام و کم‌مصرف طیف رنگی GPU</div>
                  </div>
                  <input
                    type="checkbox"
                    checked={power.wallpaperMotion}
                    onChange={() => onUpdatePower({ ...power, wallpaperMotion: !power.wallpaperMotion })}
                    className="rubika-check"
                  />
                </div>

                <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8, flexWrap: 'wrap' }}>
                    <span style={{ fontSize: '0.76rem', color: 'var(--text-secondary)', fontWeight: 700 }}>رنگ نقش:</span>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                      {WALLPAPER_INKS.map((ink) => (
                        <button
                          key={ink}
                          className={`wp-mini-swatch ${(prefs.wallpaper_color || 'auto') === ink ? 'active' : ''}`}
                          style={{ background: ink === 'auto' ? 'var(--tg-accent)' : ink, color: '#fff' }}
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
                          style={{ background: t.id || 'var(--bg-chat-canvas)', color: 'var(--text-primary)' }}
                          onClick={() => void commitPrefs({ ...prefs, wallpaper_bg: t.id })}
                          title={t.label}
                        >
                          {t.id === '' ? 'ت' : ''}
                        </button>
                      ))}
                      <input
                        type="color"
                        value={prefs.wallpaper_bg || '#dbe7e1'}
                        onChange={(e) => void commitPrefs({ ...prefs, wallpaper_bg: e.target.value })}
                        title="رنگ دلخواه بوم گفتگو"
                        style={{ width: 26, height: 26, border: 'none', background: 'transparent', cursor: 'pointer' }}
                      />
                    </div>
                  </div>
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
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>نمایش گفتگوهای بیشتر در ارتفاع صفحه</div>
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
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>خاموش کردن برای کاهش حرکت و مصرف کمتر</div>
                </div>
                <input
                  type="checkbox"
                  checked={prefs.animations_enabled}
                  onChange={() => void commitPrefs({ ...prefs, animations_enabled: !prefs.animations_enabled })}
                  className="rubika-check"
                />
              </div>
            </div>
          )}

          {tab === 'privacy' && (
            <div className="settings-section">
              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>
                    حذف خودکار EXIF و موقعیت GPS تصاویر ارسالی
                  </div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>
                    بازکدگذاری امن تصاویر در کلاینت پیش از آپلود ({power.exifStrippedCount} تصویر پاک‌سازی شده)
                  </div>
                </div>
                <input
                  type="checkbox"
                  checked={power.stripExif}
                  onChange={() => onUpdatePower({ ...power, stripExif: !power.stripExif })}
                  className="rubika-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>آرشیو محلی ضدحذف و تاریخچه ویرایش</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>
                    نگهداری نسخه محلی پیام‌هایی که فرستنده پس از ارسال حذف یا ویرایش می‌کند
                  </div>
                </div>
                <input
                  type="checkbox"
                  checked={power.antiDeleteEnabled}
                  onChange={() => onUpdatePower({ ...power, antiDeleteEnabled: !power.antiDeleteEnabled })}
                  className="rubika-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>محافظ اسپویلر رسانه‌ها (Spoiler Shield)</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>
                    تار کردن خودکار تصاویر و ویدیوها تا زمان رفتن ماوس روی آن‌ها
                  </div>
                </div>
                <input
                  type="checkbox"
                  checked={power.spoilerMedia}
                  onChange={() => onUpdatePower({ ...power, spoilerMedia: !power.spoilerMedia })}
                  className="rubika-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>حالت استریمر / اشتراک صفحه (Alt+S)</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>
                    محو کردن پیش‌نمایش پیام‌ها و شناسه‌ها هنگام اشتراک‌گذاری نمایشگر
                  </div>
                </div>
                <input
                  type="checkbox"
                  checked={power.streamerMode}
                  onChange={() => onUpdatePower({ ...power, streamerMode: !power.streamerMode })}
                  className="rubika-check"
                />
              </div>

              <div className="setting-block">
                <div className="setting-title" style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                  <KeyRound size={15} color="var(--tg-accent)" />
                  <span>قفل رمز عبور محلی ({session.has_pin ? 'فعال' : 'غیرفعال'})</span>
                </div>
                <div style={{ display: 'flex', gap: 8, marginBottom: 8 }}>
                  <input
                    type="password"
                    className="bale-input"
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
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>محافظت در برابر دید زدن صفحه در محیط عمومی</div>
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
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>پاک‌سازی ردیاب لینک‌ها و ضد‌فیشینگ (Link Guard)</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>حذف پارامترهای ردیابی و بررسی Punycode / IP پیش از باز شدن</div>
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
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>حالت روح: عدم ارسال تیک خوانده‌شدن</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>خواندن پیام‌ها بدون اطلاع فرستنده</div>
                </div>
                <input
                  type="checkbox"
                  checked={ghostFlags.read}
                  onChange={() => void updateGhostFlags({ ...ghostFlags, read: !ghostFlags.read })}
                  className="rubika-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>حالت روح: مخفی‌سازی «در حال نوشتن...»</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>عدم ارسال وضعیت تایپ در گفتگوها</div>
                </div>
                <input
                  type="checkbox"
                  checked={ghostFlags.typing}
                  onChange={() => void updateGhostFlags({ ...ghostFlags, typing: !ghostFlags.typing })}
                  className="rubika-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>حالت روح: مخفی‌سازی وضعیت آنلاین</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>کاهش افشای زمان حضور آنلاین</div>
                </div>
                <input
                  type="checkbox"
                  checked={ghostFlags.online}
                  onChange={() => void updateGhostFlags({ ...ghostFlags, online: !ghostFlags.online })}
                  className="rubika-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>تایید قبل از برقراری تماس</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>جلوگیری از تماس صوتی یا تصویری تصادفی</div>
                </div>
                <input
                  type="checkbox"
                  checked={confirmBeforeCall}
                  onChange={() => {
                    const next = !confirmBeforeCall;
                    setConfirmBeforeCall(next);
                    localStorage.setItem(`${storageKeyPrefix}_confirm_call`, String(next));
                  }}
                  className="rubika-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>ناشناس‌سازی شناسه دستگاه</div>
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
                  checked={prefs.auto_load_media}
                  onChange={() => void commitPrefs({ ...prefs, auto_load_media: !prefs.auto_load_media })}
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
                <button type="button" className="choice-chip" onClick={() => void handleClearCache()}>
                  پاک‌سازی کش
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
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>ارسال با کلید Enter</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>برای خط جدید از Shift + Enter استفاده کنید</div>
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
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>صدای نرم ارسال و دریافت پیام</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>پخش افکت صوتی ملایم هنگام ارسال پیام</div>
                </div>
                <input
                  type="checkbox"
                  checked={prefs.sound_enabled}
                  onChange={() => void commitPrefs({ ...prefs, sound_enabled: !prefs.sound_enabled })}
                  className="rubika-check"
                />
              </div>

              <div className="toggle-row">
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>ابزارک سریع روی حباب پیام‌ها</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>نمایش دکمه‌های پاسخ/نشانک/هدایت هنگام حرکت ماوس</div>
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
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>نشان دادن وضعیت سپر در نوار بالای پنجره</div>
                </div>
                <input
                  type="checkbox"
                  checked={prefs.show_titlebar_status}
                  onChange={() => void commitPrefs({ ...prefs, show_titlebar_status: !prefs.show_titlebar_status })}
                  className="rubika-check"
                />
              </div>

              <div className="setting-block">
                <div className="setting-title">واکنش سریع با دوبار کلیک روی پیام</div>
                <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap' }}>
                  {['❤️', '🔥', '👍', '😂', '👏', 'خاموش'].map((em) => (
                    <button
                      key={em}
                      type="button"
                      className={`choice-chip ${doubleTapEmoji === em ? 'active' : ''}`}
                      onClick={() => {
                        setDoubleTapEmoji(em);
                        localStorage.setItem(`${storageKeyPrefix}_dt_emoji`, em);
                        onToast(`واکنش سریع روی «${em}» تنظیم شد`);
                      }}
                    >
                      {em}
                    </button>
                  ))}
                </div>
              </div>

              <div className="setting-block">
                <div className="setting-title">کلیدهای میانبر حرفه‌ای</div>
                <div className="shortcut-grid">
                  <div><span>منوی دستورات سریع</span><kbd>Ctrl + K</kbd></div>
                  <div><span>پرده اضطراری (Boss Key)</span><kbd>Alt + X</kbd></div>
                  <div><span>حالت استریمر</span><kbd>Alt + S</kbd></div>
                  <div><span>جستجو در گفتگو</span><kbd>Ctrl + F</kbd></div>
                  <div><span>جابجایی بین گفتگوها</span><kbd>Alt + ↑ / ↓</kbd></div>
                  <div><span>پاسخ‌های آماده در کادر پیام</span><kbd>/trigger</kbd></div>
                </div>
              </div>
            </div>
          )}

          {tab === 'folders' && (
            <div className="settings-section">
              <div className="setting-block">
                <div className="setting-title">مسدودسازی کلیدواژه‌های تبلیغاتی کانال‌ها</div>
                <div style={{ display: 'flex', gap: 8, marginBottom: 10 }}>
                  <input
                    className="bale-input"
                    style={{ marginBottom: 0, flex: 1 }}
                    placeholder="مثلاً: تبلیغات، قرعه‌کشی..."
                    value={kwInput}
                    onChange={(e) => setKwInput(e.target.value)}
                  />
                  <button
                    type="button"
                    className="btn-primary"
                    style={{ width: 'auto', padding: '0 14px' }}
                    onClick={() => {
                      const w = kwInput.trim();
                      if (w && !mutedKeywords.includes(w)) {
                        const next = [...mutedKeywords, w];
                        setMutedKeywords(next);
                        localStorage.setItem(`${storageKeyPrefix}_keywords`, JSON.stringify(next));
                        setKwInput('');
                        onToast('کلیدواژه فیلتر اضافه شد');
                      }
                    }}
                  >
                    افزودن
                  </button>
                </div>
                <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap' }}>
                  {mutedKeywords.map((kw) => (
                    <button
                      key={kw}
                      type="button"
                      className="choice-chip"
                      onClick={() => {
                        const next = mutedKeywords.filter((x) => x !== kw);
                        setMutedKeywords(next);
                        localStorage.setItem(`${storageKeyPrefix}_keywords`, JSON.stringify(next));
                      }}
                    >
                      {kw} ✕
                    </button>
                  ))}
                </div>
              </div>
            </div>
          )}

          {tab === 'snippets' && (
            <div className="settings-section">
              <div className="setting-block">
                <div className="setting-title">افزودن پاسخ سریع با اسلش (/)</div>
                <div style={{ display: 'flex', gap: 8, marginBottom: 8 }}>
                  <input
                    className="bale-input"
                    style={{ marginBottom: 0, width: 140 }}
                    placeholder="کلید (مثلاً آدرس)"
                    value={snipTrigger}
                    onChange={(e) => setSnipTrigger(e.target.value)}
                  />
                  <input
                    className="bale-input"
                    style={{ marginBottom: 0, flex: 1 }}
                    placeholder="متن کامل پاسخ..."
                    value={snipBody}
                    onChange={(e) => setSnipBody(e.target.value)}
                  />
                  <button
                    type="button"
                    className="btn-primary"
                    style={{ width: 'auto', padding: '0 14px' }}
                    onClick={() => {
                      if (snipTrigger.trim() && snipBody.trim()) {
                        const trig = snipTrigger.trim().replace(/^\/+/, '');
                        const next = [
                          ...snippets,
                          { id: `snip-${Date.now()}`, trigger: trig, title: trig, body: snipBody.trim() },
                        ];
                        setSnippets(next);
                        saveSnippets(brand, next);
                        setSnipTrigger('');
                        setSnipBody('');
                        onToast('پاسخ سریع ذخیره شد ✓');
                      }
                    }}
                  >
                    ذخیره
                  </button>
                </div>
              </div>
              {snippets.map((sn) => (
                <div key={sn.id} className="setting-block" style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 10 }}>
                  <div>
                    <div style={{ fontWeight: 700, fontSize: '0.84rem', color: 'var(--tg-accent)' }}>/{sn.trigger}</div>
                    <div style={{ fontSize: '0.78rem', color: 'var(--text-secondary)' }}>{sn.body}</div>
                  </div>
                  <button
                    type="button"
                    className="choice-chip"
                    style={{ color: '#e53935' }}
                    onClick={() => {
                      const next = snippets.filter((x) => x.id !== sn.id);
                      setSnippets(next);
                      saveSnippets(brand, next);
                    }}
                  >
                    حذف
                  </button>
                </div>
              ))}
            </div>
          )}

          {tab === 'storage' && (
            <div className="settings-section">
              <div className="setting-block" style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                  <HardDrive size={16} color="var(--tg-accent)" />
                  <div>
                    <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>حافظه پنهان رسانه‌ها</div>
                    <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>
                      حجم فعلی: {(cacheBytes / (1024 * 1024)).toFixed(2)} MB
                    </div>
                  </div>
                </div>
                <button type="button" className="choice-chip" onClick={() => void handleClearCache()}>
                  پاک‌سازی کش
                </button>
              </div>
              <div className="setting-block" style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                <div>
                  <div style={{ fontWeight: 700, fontSize: '0.86rem' }}>پشتیبان‌گیری امن JSON (بدون توکن محرمانه)</div>
                  <div style={{ fontSize: '0.74rem', color: 'var(--text-secondary)' }}>کپی گزارش حریم خصوصی و تنظیمات در کلیپ‌بورد</div>
                </div>
                <button type="button" className="choice-chip" onClick={() => void handleExportAudit()}>
                  کپی JSON
                </button>
              </div>
            </div>
          )}

          {tab === 'account' && (
            <div className="settings-section">
              <div className="setting-block">
                <div style={{ fontWeight: 800, fontSize: '0.98rem' }}>{session.display_name || 'کاربر روبیکا'}</div>
                <div style={{ fontSize: '0.8rem', color: 'var(--text-secondary)', marginTop: 4 }}>
                  شماره: <span className="streamer-redact">{session.phone || 'ثبت‌نشده'}</span> • حالت: {session.mode}
                </div>
                <div style={{ fontSize: '0.76rem', color: 'var(--text-muted)', marginTop: 4, direction: 'ltr', textAlign: 'right' }}>
                  User GUID: {session.user_guid ?? '—'}
                </div>
              </div>

              <button
                className="btn-ghost"
                style={{ color: '#d63031', borderColor: 'rgba(214,48,49,0.3)', display: 'flex', alignItems: 'center', justifyContent: 'center', gap: 6 }}
                onClick={onLogout}
              >
                <LogOut size={15} />
                خروج از حساب و پاک‌سازی کامل داده‌ها
              </button>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
