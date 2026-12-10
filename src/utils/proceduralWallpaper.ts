import type { CSSProperties } from 'react';
import type { AppPreferences } from '../types';

export interface WallpaperPresetMeta {
  id: string;
  label: string;
  desc: string;
  cosmic?: boolean;
}

export interface CuratedThemePreset {
  id: string;
  label: string;
  subtitle: string;
  accent_color: string;
  wallpaper: string;
  wallpaper_bg: string;
  wallpaper_color: string;
  wallpaper_opacity: number;
  wallpaper_seed: number;
  wallpaper_scale: number;
  bubble_theme: string;
  swatches: [string, string, string];
}

export const PROCEDURAL_WALLPAPERS: WallpaperPresetMeta[] = [
  { id: 'galaxy', label: 'کهکشان مارپیچی', desc: 'بازوهای مارپیچی، سیاره‌های حلقه‌دار و گردوغبار کیهانی', cosmic: true },
  { id: 'nebula', label: 'سحابی و شفق', desc: 'موج‌های نوری سحابی، ماه‌های معلق و درخشش ستاره‌ای', cosmic: true },
  { id: 'cosmos', label: 'هندسه کیهانی', desc: 'مدارهای نجومی، اسطرلاب طلایی و مسیر شهاب‌سنگ', cosmic: true },
  { id: 'prism', label: 'منشور رنگی', desc: 'اشکال هندسی مدرن چندلایه با ترکیب رنگ زنده' },
  { id: 'aurora_waves', label: 'امواج رنگی', desc: 'لایه‌های منحنی مواج با طیف رنگ هارمونیک' },
  { id: 'constellation', label: 'صورت فلکی', desc: 'نقشه ستاره‌های چندرنگ و شبکه‌های آسمانی', cosmic: true },
  { id: 'doodles', label: 'طرح تلگرامی', desc: 'نقش‌های وکتور چندرنگ با چیدمان تصادفی' },
  { id: 'geo', label: 'معماری رنگی', desc: 'کاشی‌های باوهاوس چندرنگ و کمان‌های متقارن' },
  { id: 'circuit', label: 'مدار نئونی', desc: 'مسیرهای میکروچیپ دو‌رنگ و گره‌های رمزنگاری' },
  { id: 'hex', label: 'لانه زنبوری', desc: 'شش‌ضلعی‌های منشوری با خانه‌های رنگی انتخابی' },
  { id: 'midnight', label: 'شب پرستاره', desc: 'آسمان لاجوردی عمیق با شهاب و ماه هلالی', cosmic: true },
  { id: 'clean', label: 'مینیمال لطیف', desc: 'بوم آرام با هاله رنگی ملایم و خلوت' },
];

export const CURATED_THEMES: CuratedThemePreset[] = [
  {
    id: 'andromeda',
    label: 'آندرومدا',
    subtitle: 'کهکشان بنفش و نئون',
    accent_color: '#8b5cf6',
    wallpaper: 'galaxy',
    wallpaper_bg: '#080a1a',
    wallpaper_color: 'auto',
    wallpaper_opacity: 42,
    wallpaper_seed: 707,
    wallpaper_scale: 105,
    bubble_theme: 'nebula',
    swatches: ['#080a1a', '#8b5cf6', '#38bdf8'],
  },
  {
    id: 'cosmic_teal',
    label: 'سحابی اقیانوسی',
    subtitle: 'شفق فیروزه‌ای عمیق',
    accent_color: '#06b6d4',
    wallpaper: 'nebula',
    wallpaper_bg: '#071622',
    wallpaper_color: 'auto',
    wallpaper_opacity: 40,
    wallpaper_seed: 314,
    wallpaper_scale: 110,
    bubble_theme: 'glass',
    swatches: ['#071622', '#06b6d4', '#a855f7'],
  },
  {
    id: 'solar_cosmos',
    label: 'کیهان طلایی',
    subtitle: 'اسطرلاب و مدار شب',
    accent_color: '#f59e0b',
    wallpaper: 'cosmos',
    wallpaper_bg: '#130f1e',
    wallpaper_color: '#fbbf24',
    wallpaper_opacity: 38,
    wallpaper_seed: 512,
    wallpaper_scale: 100,
    bubble_theme: 'glass',
    swatches: ['#130f1e', '#f59e0b', '#ec4899'],
  },
  {
    id: 'chromatic_prism',
    label: 'منشور رنگی',
    subtitle: 'اشکال مدرن و رنگارنگ',
    accent_color: '#e11d48',
    wallpaper: 'prism',
    wallpaper_bg: '',
    wallpaper_color: 'auto',
    wallpaper_opacity: 28,
    wallpaper_seed: 204,
    wallpaper_scale: 100,
    bubble_theme: 'brand',
    swatches: ['#eef2ff', '#e11d48', '#6366f1'],
  },
  {
    id: 'aurora_silk',
    label: 'امواج شفق',
    subtitle: 'طیف سبز و زمردی',
    accent_color: '#10b981',
    wallpaper: 'aurora_waves',
    wallpaper_bg: '',
    wallpaper_color: 'auto',
    wallpaper_opacity: 32,
    wallpaper_seed: 888,
    wallpaper_scale: 105,
    bubble_theme: 'forest',
    swatches: ['#d6ede3', '#10b981', '#0ea5e9'],
  },
  {
    id: 'telegram_sky',
    label: 'تلگرام کلاسیک',
    subtitle: 'آسمانی شفاف و وکتور',
    accent_color: '#2aabee',
    wallpaper: 'doodles',
    wallpaper_bg: '',
    wallpaper_color: 'auto',
    wallpaper_opacity: 22,
    wallpaper_seed: 42,
    wallpaper_scale: 100,
    bubble_theme: 'classic',
    swatches: ['#dceaf7', '#2aabee', '#10b981'],
  },
];

function mulberry32(seed: number): () => number {
  let a = (seed >>> 0) || 1;
  return () => {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function normalizePatternId(raw: string | undefined): string {
  switch (raw) {
    case 'lines':
    case 'doodles':
      return 'doodles';
    case 'grid':
    case 'geo':
      return 'geo';
    case 'dots':
    case 'constellation':
      return 'constellation';
    case 'topo':
    case 'aurora_waves':
      return raw === 'topo' ? 'aurora_waves' : raw;
    case 'galaxy':
    case 'nebula':
    case 'cosmos':
    case 'prism':
    case 'circuit':
    case 'hex':
    case 'midnight':
    case 'clean':
    case 'mint':
    case 'azure':
    case 'peach':
      return raw;
    default:
      return 'galaxy';
  }
}

function sanitizeHexColor(color: string | undefined, fallback: string): string {
  const c = (color || '').trim();
  if (/^#[0-9a-fA-F]{6}$/.test(c)) {
    return c.toLowerCase();
  }
  if (/^#[0-9a-fA-F]{3}$/.test(c)) {
    const r = c[1];
    const g = c[2];
    const b = c[3];
    return `#${r}${r}${g}${g}${b}${b}`.toLowerCase();
  }
  return fallback.toLowerCase();
}

function hexToRgb(hex: string): [number, number, number] {
  const h = sanitizeHexColor(hex, '#6366f1').slice(1);
  const n = parseInt(h, 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function rgbToHsl(r: number, g: number, b: number): [number, number, number] {
  const rn = r / 255;
  const gn = g / 255;
  const bn = b / 255;
  const max = Math.max(rn, gn, bn);
  const min = Math.min(rn, gn, bn);
  let h = 0;
  let s = 0;
  const l = (max + min) / 2;

  if (max !== min) {
    const d = max - min;
    s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    switch (max) {
      case rn:
        h = (gn - bn) / d + (gn < bn ? 6 : 0);
        break;
      case gn:
        h = (bn - rn) / d + 2;
        break;
      default:
        h = (rn - gn) / d + 4;
        break;
    }
    h *= 60;
  }
  return [h, s * 100, l * 100];
}

function hslToHex(h: number, s: number, l: number): string {
  const hn = ((h % 360) + 360) % 360;
  const sn = Math.max(0, Math.min(100, s)) / 100;
  const ln = Math.max(0, Math.min(100, l)) / 100;
  const c = (1 - Math.abs(2 * ln - 1)) * sn;
  const x = c * (1 - Math.abs(((hn / 60) % 2) - 1));
  const m = ln - c / 2;

  let r = 0;
  let g = 0;
  let b = 0;
  if (hn < 60) [r, g, b] = [c, x, 0];
  else if (hn < 120) [r, g, b] = [x, c, 0];
  else if (hn < 180) [r, g, b] = [0, c, x];
  else if (hn < 240) [r, g, b] = [0, x, c];
  else if (hn < 300) [r, g, b] = [x, 0, c];
  else [r, g, b] = [c, 0, x];

  const toHex = (v: number) => Math.round((v + m) * 255).toString(16).padStart(2, '0');
  return `#${toHex(r)}${toHex(g)}${toHex(b)}`;
}

function shiftHue(hex: string, deg: number, satBoost = 0, lightTarget?: number): string {
  const [r, g, b] = hexToRgb(hex);
  const [h, s, l] = rgbToHsl(r, g, b);
  const nextS = s < 10 ? 72 : Math.max(35, Math.min(92, s + satBoost));
  const nextL = lightTarget ?? Math.max(38, Math.min(72, l));
  return hslToHex(h + deg, nextS, nextL);
}

function withAlpha(hex: string, alpha: number): string {
  const [r, g, b] = hexToRgb(hex);
  const a = Math.max(0, Math.min(1, alpha)).toFixed(3);
  return `rgba(${r}, ${g}, ${b}, ${a})`;
}

interface ArtPalette {
  primary: string;
  secondary: string;
  spark: string;
  glow: string;
}

function buildArtPalette(
  accentRaw: string,
  inkRaw: string | undefined,
  cosmic: boolean,
  theme: 'light' | 'dark',
): ArtPalette {
  const accent = sanitizeHexColor(accentRaw, theme === 'dark' ? '#38bdf8' : '#00a884');
  const autoInk = !inkRaw || inkRaw === 'auto';
  const primary = autoInk
    ? cosmic
      ? shiftHue(accent, 18, 14, 68)
      : accent
    : sanitizeHexColor(inkRaw, accent);

  const secondary = cosmic ? shiftHue(primary, -46, 16, 66) : shiftHue(primary, 42, 8, theme === 'dark' ? 66 : 48);
  const spark = cosmic ? '#fde68a' : shiftHue(primary, 145, 12, theme === 'dark' ? 72 : 52);
  const glow = cosmic ? shiftHue(primary, 64, 20, 62) : shiftHue(primary, -38, 10, 56);

  return { primary, secondary, spark, glow };
}

function star4Path(cx: number, cy: number, rOuter: number, rInner: number): string {
  return (
    `M${cx.toFixed(1)} ${(cy - rOuter).toFixed(1)} ` +
    `L${(cx + rInner).toFixed(1)} ${(cy - rInner).toFixed(1)} ` +
    `L${(cx + rOuter).toFixed(1)} ${cy.toFixed(1)} ` +
    `L${(cx + rInner).toFixed(1)} ${(cy + rInner).toFixed(1)} ` +
    `L${cx.toFixed(1)} ${(cy + rOuter).toFixed(1)} ` +
    `L${(cx - rInner).toFixed(1)} ${(cy + rInner).toFixed(1)} ` +
    `L${(cx - rOuter).toFixed(1)} ${cy.toFixed(1)} ` +
    `L${(cx - rInner).toFixed(1)} ${(cy - rInner).toFixed(1)} Z`
  );
}

function buildGalaxySvg(
  w: number,
  h: number,
  pal: ArtPalette,
  opacity: number,
  rand: () => number,
  seedTag: string,
): string {
  const parts: string[] = [];
  const defs = `<defs>
    <radialGradient id="gal-core-${seedTag}" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="${pal.spark}" stop-opacity="${Math.min(0.95, opacity * 1.45).toFixed(3)}"/>
      <stop offset="35%" stop-color="${pal.primary}" stop-opacity="${Math.min(0.75, opacity * 0.9).toFixed(3)}"/>
      <stop offset="100%" stop-color="${pal.secondary}" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="neb-orb-${seedTag}" cx="35%" cy="35%" r="65%">
      <stop offset="0%" stop-color="#ffffff" stop-opacity="${Math.min(0.9, opacity * 1.3).toFixed(3)}"/>
      <stop offset="45%" stop-color="${pal.secondary}" stop-opacity="${Math.min(0.85, opacity * 1.15).toFixed(3)}"/>
      <stop offset="100%" stop-color="${pal.glow}" stop-opacity="${(opacity * 0.45).toFixed(3)}"/>
    </radialGradient>
  </defs>`;

  // 1) Central spiral galaxy swirl + stardust arms
  const gx = (0.28 + rand() * 0.44) * w;
  const gy = (0.28 + rand() * 0.44) * h;
  const arms = rand() > 0.45 ? 3 : 2;
  const baseAngle = rand() * Math.PI * 2;
  parts.push(
    `<circle cx="${gx.toFixed(1)}" cy="${gy.toFixed(1)}" r="${(w * 0.23).toFixed(1)}" fill="url(#gal-core-${seedTag})"/>`,
  );

  for (let a = 0; a < arms; a++) {
    const armOffset = baseAngle + (a * Math.PI * 2) / arms;
    let ribbon = '';
    for (let step = 0; step <= 26; step++) {
      const t = step / 26;
      const radius = 5 + t * (w * 0.25);
      const theta = armOffset + t * 2.85;
      const sx = gx + Math.cos(theta) * radius;
      const sy = gy + Math.sin(theta) * radius * 0.72;
      ribbon += `${step === 0 ? 'M' : 'L'}${sx.toFixed(1)} ${sy.toFixed(1)} `;

      if (step % 2 === 1) {
        const jitter = (rand() - 0.5) * 9 * t;
        const jx = sx + jitter;
        const jy = sy - jitter * 0.7;
        const starColor = step % 6 === 1 ? pal.spark : a % 2 === 0 ? pal.primary : pal.secondary;
        const r = (0.85 + (1 - t * 0.45) * 1.5).toFixed(2);
        parts.push(
          `<circle cx="${jx.toFixed(1)}" cy="${jy.toFixed(1)}" r="${r}" fill="${starColor}" fill-opacity="${Math.min(0.95, opacity * (1.25 - t * 0.5)).toFixed(3)}"/>`,
        );
      }
    }
    const armCol = a % 2 === 0 ? pal.primary : pal.secondary;
    parts.push(
      `<path d="${ribbon}" fill="none" stroke="${armCol}" stroke-opacity="${(opacity * 0.34).toFixed(3)}" stroke-width="2.2" stroke-linecap="round"/>`,
    );
  }

  // 2) Ringed planet (placed cleanly away from center)
  const px = gx > w * 0.5 ? w * (0.16 + rand() * 0.14) : w * (0.72 + rand() * 0.14);
  const py = gy > h * 0.5 ? h * (0.16 + rand() * 0.14) : h * (0.72 + rand() * 0.14);
  const pr = 11 + rand() * 5;
  const tilt = Math.round(-30 + rand() * 25);
  parts.push(
    `<g transform="translate(${px.toFixed(1)} ${py.toFixed(1)}) rotate(${tilt})">` +
      `<ellipse cx="0" cy="0" rx="${(pr * 2.05).toFixed(1)}" ry="${(pr * 0.55).toFixed(1)}" fill="none" stroke="${pal.spark}" stroke-opacity="${Math.min(0.8, opacity * 0.95).toFixed(3)}" stroke-width="1.5"/>` +
      `<circle cx="0" cy="0" r="${pr.toFixed(1)}" fill="url(#neb-orb-${seedTag})"/>` +
      `<path d="M-${(pr * 2.05).toFixed(1)} 0 A${(pr * 2.05).toFixed(1)} ${(pr * 0.55).toFixed(1)} 0 0 0 ${(pr * 2.05).toFixed(1)} 0" fill="none" stroke="${pal.primary}" stroke-opacity="${Math.min(0.92, opacity * 1.25).toFixed(3)}" stroke-width="1.8"/>` +
      `<circle cx="${(pr * 1.65).toFixed(1)}" cy="${(-pr * 0.85).toFixed(1)}" r="2.6" fill="${pal.spark}" fill-opacity="${Math.min(0.9, opacity * 1.2).toFixed(3)}"/>` +
      `</g>`,
  );

  // 3) Diffraction 4-point sparkles & scattered star dust
  const sparkCount = 6;
  for (let i = 0; i < sparkCount; i++) {
    const sx = 12 + rand() * (w - 24);
    const sy = 12 + rand() * (h - 24);
    const outer = 4 + rand() * 4.5;
    const col = i % 3 === 0 ? pal.spark : i % 3 === 1 ? '#ffffff' : pal.secondary;
    parts.push(
      `<path d="${star4Path(sx, sy, outer, outer * 0.24)}" fill="${col}" fill-opacity="${Math.min(0.95, opacity * 1.35).toFixed(3)}"/>`,
    );
  }

  for (let i = 0; i < 24; i++) {
    const sx = rand() * w;
    const sy = rand() * h;
    const r = 0.65 + rand() * 1.45;
    const col = i % 4 === 0 ? pal.spark : i % 3 === 0 ? pal.secondary : i % 2 === 0 ? pal.glow : '#ffffff';
    parts.push(
      `<circle cx="${sx.toFixed(1)}" cy="${sy.toFixed(1)}" r="${r.toFixed(2)}" fill="${col}" fill-opacity="${Math.min(0.92, (0.35 + rand() * 0.65) * opacity * 1.35).toFixed(3)}"/>`,
    );
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${defs}${parts.join('')}</svg>`;
}

function buildNebulaSvg(
  w: number,
  h: number,
  pal: ArtPalette,
  opacity: number,
  rand: () => number,
  seedTag: string,
): string {
  const ribbons: string[] = [];
  const defs = `<defs>
    <linearGradient id="aur1-${seedTag}" x1="0%" y1="0%" x2="100%" y2="0%">
      <stop offset="0%" stop-color="${pal.primary}" stop-opacity="${(opacity * 0.25).toFixed(3)}"/>
      <stop offset="45%" stop-color="${pal.secondary}" stop-opacity="${Math.min(0.88, opacity * 1.15).toFixed(3)}"/>
      <stop offset="80%" stop-color="${pal.glow}" stop-opacity="${(opacity * 0.75).toFixed(3)}"/>
      <stop offset="100%" stop-color="${pal.primary}" stop-opacity="${(opacity * 0.25).toFixed(3)}"/>
    </linearGradient>
    <linearGradient id="aur2-${seedTag}" x1="0%" y1="0%" x2="100%" y2="0%">
      <stop offset="0%" stop-color="${pal.secondary}" stop-opacity="${(opacity * 0.2).toFixed(3)}"/>
      <stop offset="50%" stop-color="${pal.spark}" stop-opacity="${Math.min(0.85, opacity * 1.05).toFixed(3)}"/>
      <stop offset="100%" stop-color="${pal.secondary}" stop-opacity="${(opacity * 0.2).toFixed(3)}"/>
    </linearGradient>
  </defs>`;

  const waveCount = 5;
  for (let i = 0; i < waveCount; i++) {
    const baseY = ((i + 0.5) / waveCount) * h;
    const amp = 14 + rand() * 14;
    const phase = rand() * Math.PI * 2;
    let d = '';
    const steps = 18;
    for (let s = 0; s <= steps; s++) {
      const t = s / steps;
      const x = t * w;
      const y = baseY + Math.sin(t * Math.PI * 2 + phase + i * 0.8) * amp + Math.cos(t * Math.PI * 4 - phase) * (amp * 0.35);
      d += `${s === 0 ? 'M' : 'L'}${x.toFixed(1)} ${y.toFixed(1)} `;
    }
    const grad = i % 2 === 0 ? `url(#aur1-${seedTag})` : `url(#aur2-${seedTag})`;
    const sw = (3.5 + (i % 3) * 2.2).toFixed(1);
    ribbons.push(`<path d="${d}" fill="none" stroke="${grad}" stroke-width="${sw}" stroke-linecap="round"/>`);
  }

  // Glowing moons / cosmic spheres
  for (let m = 0; m < 2; m++) {
    const mx = (0.2 + rand() * 0.6) * w;
    const my = (0.18 + rand() * 0.64) * h;
    const mr = 8 + rand() * 9;
    const col = m === 0 ? pal.secondary : pal.spark;
    ribbons.push(
      `<circle cx="${mx.toFixed(1)}" cy="${my.toFixed(1)}" r="${(mr * 1.75).toFixed(1)}" fill="${col}" fill-opacity="${(opacity * 0.22).toFixed(3)}"/>` +
        `<circle cx="${mx.toFixed(1)}" cy="${my.toFixed(1)}" r="${mr.toFixed(1)}" fill="none" stroke="${col}" stroke-opacity="${Math.min(0.9, opacity * 1.1).toFixed(3)}" stroke-width="1.4"/>`,
    );
  }

  // Stars & diamond sparkles
  for (let i = 0; i < 18; i++) {
    const sx = rand() * w;
    const sy = rand() * h;
    if (i < 5) {
      const r = 3.5 + rand() * 3.5;
      ribbons.push(
        `<path d="${star4Path(sx, sy, r, r * 0.25)}" fill="${i % 2 === 0 ? '#ffffff' : pal.spark}" fill-opacity="${Math.min(0.95, opacity * 1.3).toFixed(3)}"/>`,
      );
    } else {
      ribbons.push(
        `<circle cx="${sx.toFixed(1)}" cy="${sy.toFixed(1)}" r="${(0.8 + rand() * 1.4).toFixed(1)}" fill="#ffffff" fill-opacity="${Math.min(0.85, opacity * 1.1).toFixed(3)}"/>`,
      );
    }
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${defs}${ribbons.join('')}</svg>`;
}

function buildCosmosSvg(w: number, h: number, pal: ArtPalette, opacity: number, rand: () => number): string {
  const els: string[] = [];
  const cx = w * (0.4 + rand() * 0.2);
  const cy = h * (0.4 + rand() * 0.2);

  // Astrolabe nested orbital circles
  const radii = [26, 48, 74, 102];
  radii.forEach((r, idx) => {
    const col = idx % 2 === 0 ? pal.spark : pal.primary;
    const dash = idx % 2 === 1 ? ' stroke-dasharray="4 6"' : '';
    els.push(
      `<circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${r}" fill="none" stroke="${col}" stroke-opacity="${Math.min(0.82, opacity * (0.95 - idx * 0.14)).toFixed(3)}" stroke-width="1.15"${dash}/>`,
    );
    // Orbiting moon node
    const ang = rand() * Math.PI * 2;
    const ox = cx + Math.cos(ang) * r;
    const oy = cy + Math.sin(ang) * r;
    const nodeR = 2.6 + (idx % 2) * 1.8;
    els.push(
      `<circle cx="${ox.toFixed(1)}" cy="${oy.toFixed(1)}" r="${nodeR}" fill="${idx % 2 === 0 ? pal.secondary : pal.spark}" fill-opacity="${Math.min(0.92, opacity * 1.25).toFixed(3)}"/>`,
    );
  });

  // Tilted elliptical comet orbit + shooting trail
  const rot = Math.round(rand() * 180);
  els.push(
    `<ellipse cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" rx="94" ry="34" transform="rotate(${rot} ${cx.toFixed(1)} ${cy.toFixed(1)})" fill="none" stroke="${pal.secondary}" stroke-opacity="${(opacity * 0.72).toFixed(3)}" stroke-width="1.25"/>`,
  );

  // Geometric sacred diamond frame & crosshairs
  const dSize = 36 + rand() * 16;
  els.push(
    `<polygon points="${cx},${cy - dSize} ${cx + dSize},${cy} ${cx},${cy + dSize} ${cx - dSize},${cy}" fill="none" stroke="${pal.glow}" stroke-opacity="${(opacity * 0.65).toFixed(3)}" stroke-width="1.1"/>`,
    `<line x1="0" y1="${cy.toFixed(1)}" x2="${w}" y2="${cy.toFixed(1)}" stroke="${pal.primary}" stroke-opacity="${(opacity * 0.24).toFixed(3)}" stroke-width="0.9"/>`,
    `<line x1="${cx.toFixed(1)}" y1="0" x2="${cx.toFixed(1)}" y2="${h}" stroke="${pal.primary}" stroke-opacity="${(opacity * 0.24).toFixed(3)}" stroke-width="0.9"/>`,
  );

  // Shooting stars
  for (let s = 0; s < 3; s++) {
    const sx = 18 + rand() * (w - 60);
    const sy = 16 + rand() * (h - 50);
    els.push(
      `<line x1="${sx.toFixed(1)}" y1="${sy.toFixed(1)}" x2="${(sx + 28).toFixed(1)}" y2="${(sy + 14).toFixed(1)}" stroke="${pal.spark}" stroke-opacity="${Math.min(0.9, opacity * 1.15).toFixed(3)}" stroke-width="1.5" stroke-linecap="round"/>`,
      `<path d="${star4Path(sx + 28, sy + 14, 4.4, 1.1)}" fill="#ffffff" fill-opacity="${Math.min(0.95, opacity * 1.35).toFixed(3)}"/>`,
    );
  }

  for (let i = 0; i < 14; i++) {
    els.push(
      `<circle cx="${(rand() * w).toFixed(1)}" cy="${(rand() * h).toFixed(1)}" r="${(0.8 + rand() * 1.4).toFixed(1)}" fill="${i % 2 === 0 ? pal.spark : '#ffffff'}" fill-opacity="${Math.min(0.85, opacity * 1.1).toFixed(3)}"/>`,
    );
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${els.join('')}</svg>`;
}

function buildPrismSvg(w: number, h: number, pal: ArtPalette, opacity: number, rand: () => number): string {
  const palette = [pal.primary, pal.secondary, pal.spark, pal.glow];
  const els: string[] = [];

  // Crisp overlapping multi-color geometric art shapes
  for (let i = 0; i < 14; i++) {
    const cx = 14 + rand() * (w - 28);
    const cy = 14 + rand() * (h - 28);
    const size = 14 + rand() * 24;
    const rot = Math.round(rand() * 360);
    const col = palette[i % palette.length];
    const colStroke = palette[(i + 1) % palette.length];
    const fillOp = (opacity * (0.42 + rand() * 0.4)).toFixed(3);
    const strokeOp = Math.min(0.9, opacity * 0.95).toFixed(3);
    const kind = Math.floor(rand() * 5);

    if (kind === 0) {
      // Faceted triangle
      const hTri = size * 0.86;
      els.push(
        `<polygon points="0,${(-hTri * 0.6).toFixed(1)} ${(size * 0.58).toFixed(1)},${(hTri * 0.45).toFixed(1)} ${(-size * 0.58).toFixed(1)},${(hTri * 0.45).toFixed(1)}" transform="translate(${cx.toFixed(1)} ${cy.toFixed(1)}) rotate(${rot})" fill="${col}" fill-opacity="${fillOp}" stroke="${colStroke}" stroke-opacity="${strokeOp}" stroke-width="1.2" stroke-linejoin="round"/>`,
      );
    } else if (kind === 1) {
      // Rounded capsule pill
      els.push(
        `<rect x="${(-size * 0.6).toFixed(1)}" y="${(-size * 0.25).toFixed(1)}" width="${(size * 1.2).toFixed(1)}" height="${(size * 0.5).toFixed(1)}" rx="${(size * 0.25).toFixed(1)}" transform="translate(${cx.toFixed(1)} ${cy.toFixed(1)}) rotate(${rot})" fill="${col}" fill-opacity="${fillOp}" stroke="${col}" stroke-opacity="${strokeOp}" stroke-width="1.15"/>`,
      );
    } else if (kind === 2) {
      // Concentric double circle
      const r = size * 0.42;
      els.push(
        `<circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${r.toFixed(1)}" fill="${col}" fill-opacity="${(opacity * 0.35).toFixed(3)}" stroke="${col}" stroke-opacity="${strokeOp}" stroke-width="1.25"/>`,
        `<circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${(r * 0.45).toFixed(1)}" fill="none" stroke="${colStroke}" stroke-opacity="${strokeOp}" stroke-width="1.2"/>`,
      );
    } else if (kind === 3) {
      // Hexagon jewel
      const pts: string[] = [];
      for (let k = 0; k < 6; k++) {
        const ang = (Math.PI / 3) * k;
        pts.push(`${(Math.cos(ang) * size * 0.46).toFixed(1)},${(Math.sin(ang) * size * 0.46).toFixed(1)}`);
      }
      els.push(
        `<polygon points="${pts.join(' ')}" transform="translate(${cx.toFixed(1)} ${cy.toFixed(1)}) rotate(${rot})" fill="${col}" fill-opacity="${fillOp}" stroke="${col}" stroke-opacity="${strokeOp}" stroke-width="1.2"/>`,
      );
    } else {
      // Quarter Bauhaus wedge
      const r = size * 0.62;
      els.push(
        `<path d="M0 0 L${r.toFixed(1)} 0 A${r.toFixed(1)} ${r.toFixed(1)} 0 0 1 0 ${r.toFixed(1)} Z" transform="translate(${cx.toFixed(1)} ${cy.toFixed(1)}) rotate(${rot})" fill="${col}" fill-opacity="${fillOp}" stroke="${colStroke}" stroke-opacity="${strokeOp}" stroke-width="1.15"/>`,
      );
    }
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${els.join('')}</svg>`;
}

function buildDoodlesSvg(w: number, h: number, pal: ArtPalette, opacity: number, rand: () => number): string {
  const cols = 4;
  const rows = 4;
  const cw = w / cols;
  const ch = h / rows;
  const shapes: string[] = [];
  const colors = [pal.primary, pal.secondary, pal.glow, pal.spark];

  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      if (rand() < 0.1) continue;
      const cx = (c + 0.25 + rand() * 0.5) * cw;
      const cy = (r + 0.25 + rand() * 0.5) * ch;
      const rot = Math.round((rand() - 0.5) * 58);
      const sc = (0.78 + rand() * 0.44).toFixed(2);
      const kind = Math.floor(rand() * 9);
      const col = colors[(r * cols + c + Math.floor(rand() * 3)) % colors.length];
      const fillTint = rand() < 0.4 ? withAlpha(col, opacity * 0.38) : 'none';

      let path = '';
      switch (kind) {
        case 0:
          path = `<rect x="-8" y="-6" width="16" height="12" rx="4" fill="${fillTint}"/><path d="M-3 6 L-6 10 L1 6" fill="${fillTint}"/>`;
          break;
        case 1:
          path = `<path d="M-8 0 L8 -6 L4 7 L0 2 Z" fill="${fillTint}"/><path d="M0 2 L8 -6"/>`;
          break;
        case 2:
          path = `<path d="M2 -7 A7 7 0 1 0 7 4 A5.2 5.2 0 1 1 2 -7 Z" fill="${fillTint}"/>`;
          break;
        case 3:
          path = `<path d="M-9 2 Q-4.5 -5 0 2 T9 2"/>`;
          break;
        case 4:
          path = `<circle cx="0" cy="0" r="6.2" fill="${fillTint}"/><circle cx="0" cy="0" r="2.1"/>`;
          break;
        case 5:
          path = `<path d="M0 -8 Q0 0 8 0 Q0 0 0 8 Q0 0 -8 0 Q0 0 0 -8 Z" fill="${fillTint}"/>`;
          break;
        case 6:
          path = `<path d="M0 -7 L7 6 L-7 6 Z" fill="${fillTint}"/>`;
          break;
        case 7:
          // Mini ringed planet
          path = `<circle cx="0" cy="0" r="4.5" fill="${fillTint}"/><ellipse cx="0" cy="0" rx="9" ry="2.8" transform="rotate(-22)"/>`;
          break;
        default:
          path = `<rect x="-5.5" y="-5.5" width="11" height="11" rx="2.5" transform="rotate(45)" fill="${fillTint}"/>`;
          break;
      }

      shapes.push(
        `<g transform="translate(${cx.toFixed(1)} ${cy.toFixed(1)}) rotate(${rot}) scale(${sc})" stroke="${col}" stroke-opacity="${Math.min(0.95, opacity * 1.15).toFixed(3)}">${path}</g>`,
      );
    }
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g fill="none" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round">${shapes.join('')}</g></svg>`;
}

function buildAuroraWavesSvg(w: number, h: number, pal: ArtPalette, opacity: number, rand: () => number): string {
  const curves: string[] = [];
  const palette = [pal.primary, pal.secondary, pal.glow, pal.spark];
  const lines = 7;
  const steps = 16;
  const amp1 = 9 + rand() * 8;
  const amp2 = 4 + rand() * 6;
  const p1 = rand() * Math.PI * 2;
  const p2 = rand() * Math.PI * 2;
  const freq2 = 2 + Math.floor(rand() * 2);

  for (let i = 0; i < lines; i++) {
    const baseY = ((i + 0.5) / lines) * h;
    const col = palette[i % palette.length];
    const pts: Array<[number, number]> = [];
    for (let s = 0; s <= steps; s++) {
      const t = s / steps;
      const x = t * w;
      const dy =
        Math.sin(t * Math.PI * 2 + p1 + i * 0.65) * amp1 +
        Math.cos(t * Math.PI * 2 * freq2 + p2 - i * 0.45) * amp2;
      pts.push([x, baseY + dy]);
    }
    const d = pts
      .map((p, idx) => `${idx === 0 ? 'M' : 'L'}${p[0].toFixed(1)} ${p[1].toFixed(1)}`)
      .join(' ');
    curves.push(`<path d="${d}" stroke="${col}" stroke-opacity="${Math.min(0.9, opacity * 1.05).toFixed(3)}" stroke-width="1.65"/>`);
  }

  for (let k = 0; k < 2; k++) {
    const cx = (0.25 + rand() * 0.5) * w;
    const cy = (0.25 + rand() * 0.5) * h;
    const rx = 18 + rand() * 14;
    const ry = 12 + rand() * 10;
    const rot = Math.round(rand() * 180);
    const col = palette[(k + 1) % palette.length];
    curves.push(
      `<ellipse cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" rx="${rx.toFixed(1)}" ry="${ry.toFixed(1)}" transform="rotate(${rot} ${cx.toFixed(1)} ${cy.toFixed(1)})" fill="${col}" fill-opacity="${(opacity * 0.25).toFixed(3)}" stroke="${col}" stroke-opacity="${Math.min(0.85, opacity).toFixed(3)}" stroke-width="1.2"/>`,
      `<ellipse cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" rx="${(rx * 0.52).toFixed(1)}" ry="${(ry * 0.52).toFixed(1)}" transform="rotate(${rot} ${cx.toFixed(1)} ${cy.toFixed(1)})" stroke="${pal.spark}" stroke-opacity="${Math.min(0.85, opacity).toFixed(3)}" stroke-width="1.1"/>`,
    );
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g fill="none">${curves.join('')}</g></svg>`;
}

function buildGeoSvg(w: number, h: number, pal: ArtPalette, opacity: number, rand: () => number): string {
  const n = 4;
  const cw = w / n;
  const ch = h / n;
  const els: string[] = [];
  const palette = [pal.primary, pal.secondary, pal.glow, pal.spark];

  for (let r = 0; r < n; r++) {
    for (let c = 0; c < n; c++) {
      const x = c * cw;
      const y = r * ch;
      const col = palette[(r * 3 + c + Math.floor(rand() * 2)) % palette.length];
      const softFill = (opacity * 0.42).toFixed(3);
      const strokeOp = Math.min(0.9, opacity * 0.95).toFixed(3);
      const mode = Math.floor(rand() * 6);
      if (mode === 0) {
        els.push(`<path d="M${x} ${y} L${x + cw} ${y + ch}" stroke="${col}" stroke-opacity="${strokeOp}"/>`);
      } else if (mode === 1) {
        els.push(`<path d="M${x + cw} ${y} L${x} ${y + ch}" stroke="${col}" stroke-opacity="${strokeOp}"/>`);
      } else if (mode === 2) {
        els.push(`<path d="M${x} ${y + ch} A${cw} ${ch} 0 0 1 ${x + cw} ${y}" fill="${col}" fill-opacity="${(opacity * 0.25).toFixed(3)}" stroke="${col}" stroke-opacity="${strokeOp}"/>`);
      } else if (mode === 3) {
        els.push(
          `<circle cx="${(x + cw / 2).toFixed(1)}" cy="${(y + ch / 2).toFixed(1)}" r="${(cw * 0.28).toFixed(1)}" fill="${col}" fill-opacity="${softFill}" stroke="${col}" stroke-opacity="${strokeOp}"/>`,
        );
      } else if (mode === 4) {
        els.push(
          `<polygon points="${x + cw / 2},${y + 4} ${x + cw - 4},${y + ch / 2} ${x + cw / 2},${y + ch - 4} ${x + 4},${y + ch / 2}" fill="${col}" fill-opacity="${softFill}" stroke="${col}" stroke-opacity="${strokeOp}"/>`,
        );
      } else {
        els.push(`<rect x="${x + 6}" y="${y + 6}" width="${cw - 12}" height="${ch - 12}" rx="5" stroke="${col}" stroke-opacity="${strokeOp}"/>`);
      }
    }
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g fill="none" stroke-width="1.3">${els.join('')}</g></svg>`;
}

function buildConstellationSvg(w: number, h: number, pal: ArtPalette, opacity: number, rand: () => number): string {
  const pts: Array<{ x: number; y: number; r: number; col: string }> = [];
  const palette = [pal.primary, pal.secondary, pal.spark, '#ffffff'];
  const count = 18;
  for (let i = 0; i < count; i++) {
    pts.push({
      x: 10 + rand() * (w - 20),
      y: 10 + rand() * (h - 20),
      r: 1.25 + rand() * 2.1,
      col: palette[i % palette.length],
    });
  }

  const lines: string[] = [];
  const maxDist = w * 0.34;
  for (let i = 0; i < pts.length; i++) {
    for (let j = i + 1; j < pts.length; j++) {
      const dist = Math.hypot(pts[i].x - pts[j].x, pts[i].y - pts[j].y);
      if (dist < maxDist) {
        lines.push(
          `<line x1="${pts[i].x.toFixed(1)}" y1="${pts[i].y.toFixed(1)}" x2="${pts[j].x.toFixed(1)}" y2="${pts[j].y.toFixed(1)}" stroke="${(i + j) % 2 === 0 ? pal.primary : pal.secondary}"/>`,
        );
      }
    }
  }

  const stars = pts
    .map((p, idx) => {
      const base = `<circle cx="${p.x.toFixed(1)}" cy="${p.y.toFixed(1)}" r="${p.r.toFixed(1)}" fill="${p.col}" fill-opacity="${Math.min(0.95, opacity * 1.45).toFixed(3)}"/>`;
      if (idx % 5 === 0) {
        return `<circle cx="${p.x.toFixed(1)}" cy="${p.y.toFixed(1)}" r="${(p.r * 2.4).toFixed(1)}" fill="${p.col}" fill-opacity="${(opacity * 0.25).toFixed(3)}"/>` + base;
      }
      return base;
    })
    .join('');

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g stroke-opacity="${(opacity * 0.65).toFixed(3)}" stroke-width="1">${lines.join('')}</g>${stars}</svg>`;
}

function buildCircuitSvg(w: number, h: number, pal: ArtPalette, opacity: number, rand: () => number): string {
  const grid = 6;
  const step = w / grid;
  const traces: string[] = [];
  const nodes: string[] = [];

  for (let i = 0; i < 11; i++) {
    const col = i % 3 === 0 ? pal.secondary : i % 5 === 0 ? pal.spark : pal.primary;
    let gx = Math.floor(rand() * (grid - 1));
    let gy = Math.floor(rand() * (grid - 1));
    const sx = (gx + 0.5) * step;
    const sy = (gy + 0.5) * step;
    let d = `M${sx.toFixed(1)} ${sy.toFixed(1)}`;
    const segs = 2 + Math.floor(rand() * 2);
    for (let s = 0; s < segs; s++) {
      if (rand() > 0.5) {
        gx = Math.max(0, Math.min(grid - 1, gx + (rand() > 0.5 ? 1 : -1)));
      } else {
        gy = Math.max(0, Math.min(grid - 1, gy + (rand() > 0.5 ? 1 : -1)));
      }
      d += ` L${((gx + 0.5) * step).toFixed(1)} ${((gy + 0.5) * step).toFixed(1)}`;
    }
    const op = Math.min(0.92, opacity * 1.05).toFixed(3);
    traces.push(`<path d="${d}" stroke="${col}" stroke-opacity="${op}"/>`);
    nodes.push(
      `<circle cx="${sx.toFixed(1)}" cy="${sy.toFixed(1)}" r="2.7" stroke="${col}" stroke-opacity="${op}"/>`,
      `<circle cx="${((gx + 0.5) * step).toFixed(1)}" cy="${((gy + 0.5) * step).toFixed(1)}" r="2.2" fill="${col}" fill-opacity="${op}"/>`,
    );
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g fill="none" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round">${traces.join('')}${nodes.join('')}</g></svg>`;
}

function buildHexSvg(pal: ArtPalette, opacity: number, rand: () => number): { svg: string; w: number; h: number } {
  const r = 24;
  const dx = r * 1.5;
  const dy = r * Math.sqrt(3);
  const w = Math.round(dx * 4);
  const h = Math.round(dy * 2);
  const hexes: string[] = [];
  const palette = [pal.primary, pal.secondary, pal.glow, pal.spark];

  const hexPath = (cx: number, cy: number) => {
    const pts: string[] = [];
    for (let k = 0; k < 6; k++) {
      const ang = (Math.PI / 3) * k;
      pts.push(`${(cx + r * Math.cos(ang)).toFixed(1)},${(cy + r * Math.sin(ang)).toFixed(1)}`);
    }
    return pts.join(' ');
  };

  for (let col = -1; col <= 4; col++) {
    for (let row = -1; row <= 2; row++) {
      const cx = col * dx;
      const cy = row * dy + (col % 2 !== 0 ? dy / 2 : 0);
      const roll = rand();
      const tint = palette[(Math.abs(col) + Math.abs(row)) % palette.length];
      const fill = roll < 0.28 ? (opacity * 0.45).toFixed(3) : '0';
      hexes.push(
        `<polygon points="${hexPath(cx, cy)}" fill="${tint}" fill-opacity="${fill}" stroke="${tint}"/>`,
      );
    }
  }

  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g stroke-opacity="${Math.min(0.88, opacity * 0.9).toFixed(3)}" stroke-width="1.05">${hexes.join('')}</g></svg>`;
  return { svg, w, h };
}

function buildMidnightSvg(w: number, h: number, pal: ArtPalette, opacity: number, rand: () => number): string {
  const parts: string[] = [];
  // Subtle crescent moon
  const mx = w * (0.25 + rand() * 0.5);
  const my = h * (0.25 + rand() * 0.5);
  parts.push(
    `<path d="M${(mx + 4).toFixed(1)} ${(my - 11).toFixed(1)} A12 12 0 1 0 ${(mx + 12).toFixed(1)} ${(my + 6).toFixed(1)} A9 9 0 1 1 ${(mx + 4).toFixed(1)} ${(my - 11).toFixed(1)} Z" fill="${pal.spark}" fill-opacity="${Math.min(0.9, opacity * 1.15).toFixed(3)}"/>`,
  );
  // Crisp star clusters + shooting star
  for (let i = 0; i < 24; i++) {
    const sx = rand() * w;
    const sy = rand() * h;
    const col = i % 5 === 0 ? pal.spark : i % 3 === 0 ? pal.secondary : '#ffffff';
    if (i < 4) {
      parts.push(
        `<path d="${star4Path(sx, sy, 4 + rand() * 3.5, 1.1)}" fill="${col}" fill-opacity="${Math.min(0.95, opacity * 1.3).toFixed(3)}"/>`,
      );
    } else {
      parts.push(
        `<circle cx="${sx.toFixed(1)}" cy="${sy.toFixed(1)}" r="${(0.7 + rand() * 1.5).toFixed(1)}" fill="${col}" fill-opacity="${Math.min(0.9, opacity * (0.7 + rand() * 0.6)).toFixed(3)}"/>`,
      );
    }
  }
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${parts.join('')}</svg>`;
}

export function computeWallpaperStyle(
  prefs: Pick<
    AppPreferences,
    'wallpaper' | 'wallpaper_opacity' | 'wallpaper_seed' | 'wallpaper_scale' | 'wallpaper_color' | 'wallpaper_bg' | 'accent_color'
  >,
  theme: 'light' | 'dark',
  opts?: { compact?: boolean },
): CSSProperties {
  const pattern = normalizePatternId(prefs.wallpaper);
  const seed = Number.isFinite(prefs.wallpaper_seed) ? Math.abs(Math.floor(prefs.wallpaper_seed)) || 42 : 42;
  const scalePct = Math.max(60, Math.min(180, prefs.wallpaper_scale || 100));
  const rawPct = Math.max(2, Math.min(75, prefs.wallpaper_opacity ?? 18));
  const rawOpacity = rawPct / 100;
  const rand = mulberry32(seed);
  const isCosmic =
    pattern === 'galaxy' ||
    pattern === 'nebula' ||
    pattern === 'cosmos' ||
    pattern === 'midnight';

  const pal = buildArtPalette(prefs.accent_color, prefs.wallpaper_color, isCosmic, theme);

  let backgroundColor: string | undefined;
  const customBg = (prefs.wallpaper_bg || '').trim();
  if (/^#[0-9a-fA-F]{6}$/.test(customBg) || /^#[0-9a-fA-F]{3}$/.test(customBg)) {
    backgroundColor = sanitizeHexColor(customBg, '#0a0f1f');
  } else if (pattern === 'galaxy') {
    backgroundColor = '#070917';
  } else if (pattern === 'nebula') {
    backgroundColor = '#081221';
  } else if (pattern === 'cosmos') {
    backgroundColor = '#0d1020';
  } else if (pattern === 'midnight') {
    backgroundColor = '#0b1322';
  } else if (pattern === 'mint') {
    backgroundColor = theme === 'dark' ? '#0b1c18' : '#d6ede3';
  } else if (pattern === 'azure') {
    backgroundColor = theme === 'dark' ? '#0e1d2e' : '#d9ebff';
  } else if (pattern === 'peach') {
    backgroundColor = theme === 'dark' ? '#241812' : '#f7e5d7';
  }

  // Soft macro atmospheric gradients (non-tiling) layered behind vector tile
  const nebulaStrength = isCosmic ? Math.min(0.46, 0.18 + rawOpacity * 0.42) : Math.min(0.24, 0.06 + rawOpacity * 0.25);
  const macroGradients: string[] = [];
  if (pattern === 'galaxy' || pattern === 'nebula' || pattern === 'cosmos') {
    macroGradients.push(
      `radial-gradient(ellipse 68% 58% at 18% 22%, ${withAlpha(pal.primary, nebulaStrength)}, transparent 68%)`,
      `radial-gradient(ellipse 62% 54% at 82% 76%, ${withAlpha(pal.secondary, nebulaStrength * 0.92)}, transparent 66%)`,
      `radial-gradient(circle at 52% 48%, ${withAlpha(pal.glow, nebulaStrength * 0.5)}, transparent 58%)`,
    );
  } else if (pattern === 'prism' || pattern === 'aurora_waves' || pattern === 'clean') {
    macroGradients.push(
      `radial-gradient(circle at 20% 18%, ${withAlpha(pal.primary, nebulaStrength)}, transparent 56%)`,
      `radial-gradient(circle at 82% 84%, ${withAlpha(pal.secondary, nebulaStrength * 0.85)}, transparent 58%)`,
    );
  }

  if (pattern === 'clean' || pattern === 'mint' || pattern === 'azure' || pattern === 'peach') {
    const bgImg = macroGradients.length > 0 ? macroGradients.join(', ') : 'none';
    return backgroundColor ? { backgroundColor, backgroundImage: bgImg } : { backgroundImage: bgImg };
  }

  // Scale vector opacity so default prefs (e.g. 10-40%) already yield vivid crisp shapes/stars
  const effectiveOpacity = isCosmic
    ? Math.min(0.92, 0.28 + rawOpacity * 1.2)
    : Math.min(0.85, 0.1 + rawOpacity * 1.25);

  const seedTag = `${pattern}-${seed}`;
  let svg = '';
  let tileW = 240;
  let tileH = 240;

  if (pattern === 'galaxy') {
    svg = buildGalaxySvg(280, 280, pal, effectiveOpacity, rand, seedTag);
    tileW = 280;
    tileH = 280;
  } else if (pattern === 'nebula') {
    svg = buildNebulaSvg(260, 260, pal, effectiveOpacity, rand, seedTag);
    tileW = 260;
    tileH = 260;
  } else if (pattern === 'cosmos') {
    svg = buildCosmosSvg(240, 240, pal, effectiveOpacity, rand);
    tileW = 240;
    tileH = 240;
  } else if (pattern === 'prism') {
    svg = buildPrismSvg(220, 220, pal, effectiveOpacity, rand);
    tileW = 220;
    tileH = 220;
  } else if (pattern === 'aurora_waves') {
    svg = buildAuroraWavesSvg(240, 240, pal, effectiveOpacity, rand);
    tileW = 240;
    tileH = 240;
  } else if (pattern === 'doodles') {
    svg = buildDoodlesSvg(220, 220, pal, effectiveOpacity, rand);
    tileW = 220;
    tileH = 220;
  } else if (pattern === 'geo') {
    svg = buildGeoSvg(180, 180, pal, effectiveOpacity, rand);
    tileW = 180;
    tileH = 180;
  } else if (pattern === 'constellation') {
    svg = buildConstellationSvg(220, 220, pal, effectiveOpacity, rand);
    tileW = 220;
    tileH = 220;
  } else if (pattern === 'circuit') {
    svg = buildCircuitSvg(192, 192, pal, effectiveOpacity, rand);
    tileW = 192;
    tileH = 192;
  } else if (pattern === 'hex') {
    const res = buildHexSvg(pal, effectiveOpacity, rand);
    svg = res.svg;
    tileW = res.w;
    tileH = res.h;
  } else if (pattern === 'midnight') {
    svg = buildMidnightSvg(220, 220, pal, effectiveOpacity, rand);
    tileW = 220;
    tileH = 220;
  }

  const compactMult = opts?.compact ? 0.36 : 1;
  const scaledW = Math.max(48, Math.round((tileW * scalePct * compactMult) / 100));
  const scaledH = Math.max(48, Math.round((tileH * scalePct * compactMult) / 100));
  const svgLayer = `url("data:image/svg+xml,${encodeURIComponent(svg)}")`;

  const allLayers = [svgLayer, ...macroGradients];
  const allSizes = [`${scaledW}px ${scaledH}px`, ...macroGradients.map(() => '100% 100%')];
  const allRepeats = ['repeat', ...macroGradients.map(() => 'no-repeat')];

  return {
    ...(backgroundColor ? { backgroundColor } : {}),
    backgroundImage: allLayers.join(', '),
    backgroundSize: allSizes.join(', '),
    backgroundRepeat: allRepeats.join(', '),
  };
}
