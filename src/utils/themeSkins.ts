import { invoke } from '@tauri-apps/api/core';

export type BrandId = 'bale' | 'rubika' | 'eitaa';
export type ThemeSkinId =
  | 'atelier'
  | 'liquid_glass'
  | 'noir_oled'
  | 'editorial_paper'
  | 'cyber_prism'
  | 'nordic_frost';
export type AppIconId = 'jewel' | 'obsidian' | 'gold' | 'glass' | 'aurora' | 'mono';

export interface ThemeSkinMeta {
  id: ThemeSkinId;
  label: string;
  desc: string;
  preview: [string, string, string];
  suggestedTheme?: 'light' | 'dark';
}

export interface AppIconMeta {
  id: AppIconId;
  label: string;
  subtitle: string;
}

export const THEME_SKINS: ThemeSkinMeta[] = [
  {
    id: 'atelier',
    label: 'آتلیه شناور (جزیره‌ای)',
    desc: 'پنل‌های شناور با حاشیه نورانی و عمق نیتیو macOS',
    preview: ['#0f172a', '#00a884', '#e2e8f0'],
  },
  {
    id: 'liquid_glass',
    label: 'شیشه مایع (Liquid Glass)',
    desc: 'سایدبار و هدر کاملاً شیشه‌ای مات روی پس‌زمینه زنده',
    preview: ['#0b2530', '#38bdf8', '#a855f7'],
  },
  {
    id: 'noir_oled',
    label: 'مشکی خالص OLED',
    desc: 'کنتراست مطلق مشکی با خطوط ظریف نقره‌ای و نئون',
    preview: ['#000000', '#18181b', '#22d3ee'],
    suggestedTheme: 'dark',
  },
  {
    id: 'editorial_paper',
    label: 'کاغذ تحریریه گرم',
    desc: 'بوم عاجی گرم، خوانایی کم‌نظیر و آرامش چشم',
    preview: ['#faf6ef', '#efe7da', '#b45309'],
    suggestedTheme: 'light',
  },
  {
    id: 'cyber_prism',
    label: 'منشور سایبری',
    desc: 'سطوح ابسیدین بنفش با درخشش منشوری مدرن',
    preview: ['#0a0716', '#8b5cf6', '#ec4899'],
    suggestedTheme: 'dark',
  },
  {
    id: 'nordic_frost',
    label: 'نوردیک مینیمال',
    desc: 'مات، آرام و بدون شلوغی با رنگ‌های سرد اسکاندیناوی',
    preview: ['#edf2f7', '#cbd5e1', '#3b82f6'],
  },
];

export const APP_ICONS: AppIconMeta[] = [
  { id: 'jewel', label: 'جواهر اصلی', subtitle: 'درخشش کلاسیک برند' },
  { id: 'obsidian', label: 'ابسیدین شب', subtitle: 'مشکی لوکس و نئون' },
  { id: 'gold', label: 'طلای ایرانی', subtitle: 'فیروزه‌ای و طلای ۲۴ عیار' },
  { id: 'glass', label: 'کریستال شیشه‌ای', subtitle: 'شفاف و مدرن' },
  { id: 'aurora', label: 'شفق قطبی', subtitle: 'طیف چندرنگ زنده' },
  { id: 'mono', label: 'مینیمال تک‌رنگ', subtitle: 'ساده و حرفه‌ای' },
];

interface IconPalette {
  bg1: string;
  bg2: string;
  ring: string;
  glyph1: string;
  glyph2: string;
  spark: string;
}

function getIconPalette(brand: BrandId, iconId: AppIconId): IconPalette {
  if (iconId === 'obsidian') {
    const accent = brand === 'bale' ? '#10b981' : brand === 'rubika' ? '#60a5fa' : '#fb923c';
    return { bg1: '#090b10', bg2: '#161b26', ring: accent, glyph1: accent, glyph2: '#ffffff', spark: '#fef08a' };
  }
  if (iconId === 'gold') {
    return { bg1: '#0b2229', bg2: '#143842', ring: '#fbbf24', glyph1: '#fde68a', glyph2: '#f59e0b', spark: '#ffffff' };
  }
  if (iconId === 'glass') {
    const c1 = brand === 'bale' ? '#0ea5e9' : brand === 'rubika' ? '#8b5cf6' : '#f43f5e';
    const c2 = brand === 'bale' ? '#10b981' : brand === 'rubika' ? '#06b6d4' : '#f59e0b';
    return { bg1: c1, bg2: c2, ring: 'rgba(255,255,255,0.55)', glyph1: '#ffffff', glyph2: '#e0f2fe', spark: '#ffffff' };
  }
  if (iconId === 'aurora') {
    return { bg1: '#1e1b4b', bg2: '#0f766e', ring: '#c084fc', glyph1: '#5eead4', glyph2: '#f472b6', spark: '#fde047' };
  }
  if (iconId === 'mono') {
    return { bg1: '#18181b', bg2: '#27272a', ring: '#71717a', glyph1: '#fafafa', glyph2: '#d4d4d8', spark: '#a1a1aa' };
  }
  // Default 'jewel' bespoke per brand
  if (brand === 'bale') {
    return { bg1: '#00a884', bg2: '#065f46', ring: '#5eead4', glyph1: '#ffffff', glyph2: '#a7f3d0', spark: '#fde68a' };
  }
  if (brand === 'rubika') {
    return { bg1: '#2563eb', bg2: '#4f46e5', ring: '#93c5fd', glyph1: '#ffffff', glyph2: '#c4b5fd', spark: '#38bdf8' };
  }
  return { bg1: '#ff7634', bg2: '#c2410c', ring: '#fed7aa', glyph1: '#ffffff', glyph2: '#fde68a', spark: '#fff7ed' };
}

/**
 * Generates a handcrafted, brand-unique SVG App Icon for Bale, Rubika, or Eitaa.
 */
export function buildAppIconSvg(brand: BrandId, iconId: AppIconId): string {
  const p = getIconPalette(brand, iconId);
  const gid = `${brand}-${iconId}`;

  let emblem = '';
  if (brand === 'bale') {
    // Bale: Sculpted Persian 8-point geometric star crest enclosing a stylized speech gem
    emblem = `
      <g filter="url(#sh-${gid})">
        <path d="M64 20 L74 38 L94 34 L90 54 L108 64 L90 74 L94 94 L74 90 L64 108 L54 90 L34 94 L38 74 L20 64 L38 54 L34 34 L54 38 Z"
              fill="url(#gl-${gid})" fill-opacity="0.22" stroke="${p.ring}" stroke-width="2.2" stroke-linejoin="round"/>
        <path d="M40 44 C40 36 47 32 56 32 H72 C82 32 88 38 88 48 V68 C88 78 82 84 72 84 H56 L40 96 V84 C40 84 40 78 40 72 Z"
              fill="url(#gl-${gid})"/>
        <path d="M54 57 L62 65 L76 49" fill="none" stroke="${p.bg2}" stroke-width="6.5" stroke-linecap="round" stroke-linejoin="round"/>
        <circle cx="88" cy="36" r="4.5" fill="${p.spark}"/>
      </g>`;
  } else if (brand === 'rubika') {
    // Rubika: Luminous faceted hexagonal prism & fluid orbit wave
    emblem = `
      <g filter="url(#sh-${gid})">
        <polygon points="64,18 102,40 102,88 64,110 26,88 26,40"
                 fill="url(#gl-${gid})" fill-opacity="0.18" stroke="${p.ring}" stroke-width="2.4" stroke-linejoin="round"/>
        <path d="M42 86 V42 H66 C79 42 86 49 86 59 C86 67 80 73 71 74 L86 86 H72 L59 75 H52 V86 Z M52 51 V66 H65 C71 66 75 63 75 58.5 C75 54 71 51 65 51 Z"
              fill="url(#gl-${gid})"/>
        <path d="M32 76 Q64 96 96 62" fill="none" stroke="${p.spark}" stroke-width="3.2" stroke-linecap="round" opacity="0.85"/>
        <circle cx="96" cy="62" r="4" fill="${p.spark}"/>
      </g>`;
  } else {
    // Eitaa: Calligraphic warm flame-kite & soaring wing emblem
    emblem = `
      <g filter="url(#sh-${gid})">
        <circle cx="64" cy="64" r="42" fill="url(#gl-${gid})" fill-opacity="0.16" stroke="${p.ring}" stroke-width="2" stroke-dasharray="6 4"/>
        <path d="M26 68 C42 42 74 28 98 28 C94 56 80 82 54 96 C54 80 58 70 68 60 C54 64 42 66 26 68 Z"
              fill="url(#gl-${gid})"/>
        <path d="M46 84 C54 74 66 64 84 46" fill="none" stroke="${p.bg2}" stroke-width="5.2" stroke-linecap="round"/>
        <circle cx="94" cy="32" r="4.5" fill="${p.spark}"/>
      </g>`;
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 128 128">
    <defs>
      <linearGradient id="bg-${gid}" x1="0%" y1="0%" x2="100%" y2="100%">
        <stop offset="0%" stop-color="${p.bg1}"/>
        <stop offset="100%" stop-color="${p.bg2}"/>
      </linearGradient>
      <linearGradient id="gl-${gid}" x1="0%" y1="0%" x2="100%" y2="100%">
        <stop offset="0%" stop-color="${p.glyph1}"/>
        <stop offset="100%" stop-color="${p.glyph2}"/>
      </linearGradient>
      <filter id="sh-${gid}" x="-15%" y="-15%" width="130%" height="130%">
        <feDropShadow dx="0" dy="4" stdDeviation="4" flood-color="#000000" flood-opacity="0.28"/>
      </filter>
    </defs>
    <rect x="4" y="4" width="120" height="120" rx="30" fill="url(#bg-${gid})"/>
    <rect x="5.5" y="5.5" width="117" height="117" rx="28.5" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="2"/>
    ${emblem}
  </svg>`;
}

export function getAppIconDataUrl(brand: BrandId, iconId: AppIconId): string {
  return `data:image/svg+xml,${encodeURIComponent(buildAppIconSvg(brand, iconId))}`;
}

/**
 * Rasterizes the selected SVG App Icon to a 128x128 PNG and updates the live OS window/taskbar icon via Tauri!
 */
export async function applyRuntimeWindowIcon(brand: BrandId, iconId: AppIconId): Promise<void> {
  try {
    const svgUrl = getAppIconDataUrl(brand, iconId);
    const img = await new Promise<HTMLImageElement>((resolve, reject) => {
      const el = new Image();
      el.onload = () => resolve(el);
      el.onerror = () => reject(new Error('icon load error'));
      el.src = svgUrl;
    });
    const canvas = document.createElement('canvas');
    canvas.width = 128;
    canvas.height = 128;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.drawImage(img, 0, 0, 128, 128);
    const pngDataUrl = canvas.toDataURL('image/png');
    await invoke('set_window_icon_png', { pngBase64: pngDataUrl });
  } catch {
    // Non-fatal on web preview or mobile
  }
}
