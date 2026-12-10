import type { CSSProperties } from 'react';
import type { AppPreferences } from '../types';

export interface WallpaperPresetMeta {
  id: string;
  label: string;
  desc: string;
  mood: 'lush' | 'cosmic' | 'calm' | 'art';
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

export interface LivingMeshSpec {
  baseBg: string;
  orbs: [string, string, string, string];
  patternUrl: string | null;
  patternSize: string;
  patternOpacity: number;
  patternBlend: CSSProperties['mixBlendMode'];
  grainOpacity: number;
  isDarkCanvas: boolean;
}

export const PROCEDURAL_WALLPAPERS: WallpaperPresetMeta[] = [
  { id: 'persian_girih', label: 'گره‌چینی ایرانی', desc: 'ستاره هشت‌پر و هندسه کاشی فیروزه‌ای روی نور زنده', mood: 'art' },
  { id: 'caspian_aurora', label: 'شفق کاسپین', desc: 'طیف سیال نورهای شمالی با درخشش ارگانیک', mood: 'lush' },
  { id: 'botanical', label: 'باغ گیاه‌شناسی', desc: 'برگ‌ها و شکوفه‌های ظریف روی هاله مه‌آلود', mood: 'lush' },
  { id: 'doodles', label: 'طرح تلگرامی', desc: 'نقش‌های خطی پرجزئیات هماهنگ با نور پس‌زمینه', mood: 'calm' },
  { id: 'starfield', label: 'آسمان شب', desc: 'کهکشان عمیق، هلال ماه و درخشش ستارگان', mood: 'cosmic' },
  { id: 'topography', label: 'توپوگرافی کوهستان', desc: 'خطوط تراز نرم و مدرن با عمق فضایی', mood: 'calm' },
  { id: 'silk_waves', label: 'ابریشم مواج', desc: 'منحنی‌های ابریشمی لطیف با طیف گرم و زنده', mood: 'art' },
  { id: 'prism_glass', label: 'منشور شیشه‌ای', desc: 'اشکال هندسی شیشه‌ای با شکست نور', mood: 'art' },
  { id: 'circuit_cyber', label: 'مدار رمزنگاری', desc: 'مسیرهای نئونی ظریف روی بوم تیره سایبری', mood: 'cosmic' },
  { id: 'liquid_minimal', label: 'نور سیال خالص', desc: 'فقط طیف زنده و بافت مخملی بدون شلوغی الگو', mood: 'calm' },
];

export const CURATED_THEMES: CuratedThemePreset[] = [
  {
    id: 'isfahan_turquoise',
    label: 'فیروزه اصفهان',
    subtitle: 'گره‌چینی و نور فیروزه‌ای',
    accent_color: '#00a884',
    wallpaper: 'persian_girih',
    wallpaper_bg: '#08242b',
    wallpaper_color: 'auto',
    wallpaper_opacity: 28,
    wallpaper_seed: 108,
    wallpaper_scale: 105,
    bubble_theme: 'glass',
    swatches: ['#08242b', '#00a884', '#38bdf8'],
  },
  {
    id: 'caspian_aurora',
    label: 'شفق کاسپین',
    subtitle: 'زمردی و بنفش سیال',
    accent_color: '#10b981',
    wallpaper: 'caspian_aurora',
    wallpaper_bg: '#061a23',
    wallpaper_color: 'auto',
    wallpaper_opacity: 32,
    wallpaper_seed: 314,
    wallpaper_scale: 110,
    bubble_theme: 'nebula',
    swatches: ['#061a23', '#10b981', '#8b5cf6'],
  },
  {
    id: 'emerald_garden',
    label: 'باغ زمرد',
    subtitle: 'روشن، گیاهی و آرامش‌بخش',
    accent_color: '#059669',
    wallpaper: 'botanical',
    wallpaper_bg: '',
    wallpaper_color: 'auto',
    wallpaper_opacity: 24,
    wallpaper_seed: 224,
    wallpaper_scale: 105,
    bubble_theme: 'forest',
    swatches: ['#d7f0e5', '#059669', '#0ea5e9'],
  },
  {
    id: 'desert_night',
    label: 'کویر پرستاره',
    subtitle: 'شب لاجوردی و طلایی',
    accent_color: '#f59e0b',
    wallpaper: 'starfield',
    wallpaper_bg: '#0b1024',
    wallpaper_color: '#fde68a',
    wallpaper_opacity: 38,
    wallpaper_seed: 707,
    wallpaper_scale: 100,
    bubble_theme: 'glass',
    swatches: ['#0b1024', '#f59e0b', '#6366f1'],
  },
  {
    id: 'rose_silk',
    label: 'ابریشم رز',
    subtitle: 'گرم، مخملی و شاعرانه',
    accent_color: '#e11d48',
    wallpaper: 'silk_waves',
    wallpaper_bg: '',
    wallpaper_color: 'auto',
    wallpaper_opacity: 26,
    wallpaper_seed: 519,
    wallpaper_scale: 110,
    bubble_theme: 'brand',
    swatches: ['#fce7f3', '#e11d48', '#f59e0b'],
  },
  {
    id: 'telegram_sky',
    label: 'آسمان تلگرام',
    subtitle: 'کلاسیک، شفاف و پرجزئیات',
    accent_color: '#2aabee',
    wallpaper: 'doodles',
    wallpaper_bg: '',
    wallpaper_color: 'auto',
    wallpaper_opacity: 26,
    wallpaper_seed: 42,
    wallpaper_scale: 100,
    bubble_theme: 'classic',
    swatches: ['#d6ebfa', '#2aabee', '#10b981'],
  },
  {
    id: 'abyssal_topo',
    label: 'اقیانوس عمیق',
    subtitle: 'توپوگرافی آبی و آرام',
    accent_color: '#0284c7',
    wallpaper: 'topography',
    wallpaper_bg: '#071729',
    wallpaper_color: 'auto',
    wallpaper_opacity: 30,
    wallpaper_seed: 612,
    wallpaper_scale: 115,
    bubble_theme: 'slate',
    swatches: ['#071729', '#0284c7', '#22d3ee'],
  },
  {
    id: 'cyber_obsidian',
    label: 'نئون سایبری',
    subtitle: 'مدار رمزنگاری تیره',
    accent_color: '#8b5cf6',
    wallpaper: 'circuit_cyber',
    wallpaper_bg: '#090916',
    wallpaper_color: 'auto',
    wallpaper_opacity: 32,
    wallpaper_seed: 909,
    wallpaper_scale: 100,
    bubble_theme: 'nebula',
    swatches: ['#090916', '#8b5cf6', '#06b6d4'],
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

export function normalizePatternId(raw: string | undefined): string {
  switch (raw) {
    case 'persian_girih':
    case 'geo':
    case 'grid':
    case 'hex':
      return 'persian_girih';
    case 'caspian_aurora':
    case 'nebula':
    case 'aurora_waves':
      return 'caspian_aurora';
    case 'botanical':
    case 'mint':
      return 'botanical';
    case 'doodles':
    case 'lines':
      return 'doodles';
    case 'starfield':
    case 'galaxy':
    case 'cosmos':
    case 'midnight':
    case 'constellation':
    case 'dots':
      return 'starfield';
    case 'topography':
    case 'topo':
    case 'azure':
      return 'topography';
    case 'silk_waves':
    case 'peach':
      return 'silk_waves';
    case 'prism_glass':
    case 'prism':
      return 'prism_glass';
    case 'circuit_cyber':
    case 'circuit':
      return 'circuit_cyber';
    case 'liquid_minimal':
    case 'clean':
      return 'liquid_minimal';
    default:
      return 'caspian_aurora';
  }
}

function sanitizeHexColor(color: string | undefined, fallback: string): string {
  const c = (color || '').trim();
  if (/^#[0-9a-fA-F]{6}$/.test(c)) return c.toLowerCase();
  if (/^#[0-9a-fA-F]{3}$/.test(c)) {
    return `#${c[1]}${c[1]}${c[2]}${c[2]}${c[3]}${c[3]}`.toLowerCase();
  }
  return fallback.toLowerCase();
}

function hexToRgb(hex: string): [number, number, number] {
  const h = sanitizeHexColor(hex, '#00a884').slice(1);
  const n = parseInt(h, 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function isColorDark(hex: string): boolean {
  const [r, g, b] = hexToRgb(hex);
  const lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
  return lum < 0.46;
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

function shiftHue(hex: string, deg: number, satTarget: number, lightTarget: number): string {
  const [r, g, b] = hexToRgb(hex);
  const [h] = rgbToHsl(r, g, b);
  return hslToHex(h + deg, satTarget, lightTarget);
}

function withAlpha(hex: string, alpha: number): string {
  const [r, g, b] = hexToRgb(hex);
  return `rgba(${r}, ${g}, ${b}, ${Math.max(0, Math.min(1, alpha)).toFixed(3)})`;
}

function star4(cx: number, cy: number, rOut: number, rIn: number): string {
  return (
    `M${cx.toFixed(1)} ${(cy - rOut).toFixed(1)} ` +
    `L${(cx + rIn).toFixed(1)} ${(cy - rIn).toFixed(1)} ` +
    `L${(cx + rOut).toFixed(1)} ${cy.toFixed(1)} ` +
    `L${(cx + rIn).toFixed(1)} ${(cy + rIn).toFixed(1)} ` +
    `L${cx.toFixed(1)} ${(cy + rOut).toFixed(1)} ` +
    `L${(cx - rIn).toFixed(1)} ${(cy + rIn).toFixed(1)} ` +
    `L${(cx - rOut).toFixed(1)} ${cy.toFixed(1)} ` +
    `L${(cx - rIn).toFixed(1)} ${(cy - rIn).toFixed(1)} Z`
  );
}

/* ======================== ARTISAN SVG PATTERNS ======================== */

function buildPersianGirihSvg(stroke: string, accent: string): { svg: string; w: number; h: number } {
  const s = 144;
  const c = s / 2;
  const pts8: string[] = [];
  for (let i = 0; i < 16; i++) {
    const r = i % 2 === 0 ? 38 : 19;
    const a = (Math.PI / 8) * i;
    pts8.push(`${(c + Math.cos(a) * r).toFixed(1)},${(c + Math.sin(a) * r).toFixed(1)}`);
  }
  const inner8: string[] = [];
  for (let i = 0; i < 8; i++) {
    const a = (Math.PI / 4) * i + Math.PI / 8;
    inner8.push(`${(c + Math.cos(a) * 14).toFixed(1)},${(c + Math.sin(a) * 14).toFixed(1)}`);
  }

  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${s}" height="${s}" viewBox="0 0 ${s} ${s}">
    <g fill="none" stroke="${stroke}" stroke-width="1.15" stroke-linejoin="round" stroke-linecap="round">
      <polygon points="${pts8.join(' ')}" fill="${accent}" fill-opacity="0.14"/>
      <polygon points="${inner8.join(' ')}" stroke="${accent}" stroke-opacity="0.75"/>
      <circle cx="${c}" cy="${c}" r="4.2" fill="${stroke}" fill-opacity="0.45"/>
      <path d="M0 0 L34 34 M${s} 0 L${s - 34} 34 M0 ${s} L34 ${s - 34} M${s} ${s} L${s - 34} ${s - 34}" stroke-opacity="0.55"/>
      <path d="M${c} 0 L${c} 34 M${c} ${s} L${c} ${s - 34} M0 ${c} L34 ${c} M${s} ${c} L${s - 34} ${c}" stroke-opacity="0.45"/>
      <polygon points="0,24 24,0 -24,0" stroke-opacity="0.4"/>
      <polygon points="${s},24 ${s - 24},0 ${s + 24},0" stroke-opacity="0.4"/>
      <polygon points="0,${s - 24} 24,${s} -24,${s}" stroke-opacity="0.4"/>
      <polygon points="${s},${s - 24} ${s - 24},${s} ${s + 24},${s}" stroke-opacity="0.4"/>
      <circle cx="0" cy="0" r="18" stroke-opacity="0.45"/>
      <circle cx="${s}" cy="0" r="18" stroke-opacity="0.45"/>
      <circle cx="0" cy="${s}" r="18" stroke-opacity="0.45"/>
      <circle cx="${s}" cy="${s}" r="18" stroke-opacity="0.45"/>
    </g>
  </svg>`;
  return { svg, w: s, h: s };
}

function buildBotanicalSvg(stroke: string, accent: string, rand: () => number): { svg: string; w: number; h: number } {
  const w = 240;
  const h = 240;
  const parts: string[] = [];
  for (let i = 0; i < 10; i++) {
    const x = 22 + rand() * (w - 44);
    const y = 22 + rand() * (h - 44);
    const rot = Math.round(rand() * 360);
    const sc = (0.72 + rand() * 0.55).toFixed(2);
    const kind = i % 3;
    if (kind === 0) {
      // Delicate branch with 3 leaves
      parts.push(
        `<g transform="translate(${x.toFixed(1)} ${y.toFixed(1)}) rotate(${rot}) scale(${sc})">
          <path d="M0 24 Q2 8 0 -22" stroke="${stroke}" stroke-width="1.2"/>
          <path d="M0 10 C-14 6 -16 -6 -2 -8 C-2 2 -2 6 0 10 Z" fill="${accent}" fill-opacity="0.16" stroke="${stroke}" stroke-width="1.1"/>
          <path d="M0 2 C14 -2 16 -14 2 -16 C2 -6 2 -2 0 2 Z" fill="${accent}" fill-opacity="0.12" stroke="${stroke}" stroke-width="1.1"/>
          <path d="M0 -14 C-10 -20 -6 -32 0 -30 C6 -32 10 -20 0 -14 Z" stroke="${stroke}" stroke-width="1.1"/>
        </g>`,
      );
    } else if (kind === 1) {
      // 5-petal blossom
      parts.push(
        `<g transform="translate(${x.toFixed(1)} ${y.toFixed(1)}) rotate(${rot}) scale(${sc})">
          <circle cx="0" cy="-8" r="5" fill="${accent}" fill-opacity="0.14" stroke="${stroke}" stroke-width="1.05"/>
          <circle cx="7.6" cy="-2.5" r="5" fill="${accent}" fill-opacity="0.14" stroke="${stroke}" stroke-width="1.05"/>
          <circle cx="4.7" cy="6.5" r="5" fill="${accent}" fill-opacity="0.14" stroke="${stroke}" stroke-width="1.05"/>
          <circle cx="-4.7" cy="6.5" r="5" fill="${accent}" fill-opacity="0.14" stroke="${stroke}" stroke-width="1.05"/>
          <circle cx="-7.6" cy="-2.5" r="5" fill="${accent}" fill-opacity="0.14" stroke="${stroke}" stroke-width="1.05"/>
          <circle cx="0" cy="0" r="2.6" fill="${stroke}" fill-opacity="0.6"/>
        </g>`,
      );
    } else {
      // Fern / eucalyptus sprig
      parts.push(
        `<g transform="translate(${x.toFixed(1)} ${y.toFixed(1)}) rotate(${rot}) scale(${sc})">
          <path d="M-16 12 Q0 0 16 -12" stroke="${stroke}" stroke-width="1.1"/>
          <ellipse cx="-6" cy="4" rx="5.5" ry="2.8" transform="rotate(-35 -6 4)" fill="${accent}" fill-opacity="0.15" stroke="${stroke}" stroke-width="1"/>
          <ellipse cx="4" cy="-3" rx="5.5" ry="2.8" transform="rotate(-35 4 -3)" fill="${accent}" fill-opacity="0.15" stroke="${stroke}" stroke-width="1"/>
          <circle cx="14" cy="-11" r="2.2" fill="${stroke}" fill-opacity="0.45"/>
        </g>`,
      );
    }
  }
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g fill="none" stroke-linecap="round" stroke-linejoin="round">${parts.join('')}</g></svg>`;
  return { svg, w, h };
}

function buildDoodlesSvg(stroke: string, accent: string, rand: () => number): { svg: string; w: number; h: number } {
  const w = 260;
  const h = 260;
  const cols = 4;
  const rows = 4;
  const cw = w / cols;
  const ch = h / rows;
  const items: string[] = [];

  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      const cx = (c + 0.24 + rand() * 0.52) * cw;
      const cy = (r + 0.24 + rand() * 0.52) * ch;
      const rot = Math.round((rand() - 0.5) * 48);
      const sc = (0.8 + rand() * 0.34).toFixed(2);
      const kind = (r * cols + c + Math.floor(rand() * 4)) % 11;
      const fill = rand() < 0.35 ? accent : 'none';
      const fillOp = fill === 'none' ? '0' : '0.16';
      let path = '';
      switch (kind) {
        case 0: // Chat bubble
          path = `<rect x="-9" y="-7" width="18" height="13" rx="4.5" fill="${fill}" fill-opacity="${fillOp}"/><path d="M-3 6 L-7 10.5 L1 6"/>`;
          break;
        case 1: // Paper plane
          path = `<path d="M-9 0 L9 -7 L4 8 L0 2.5 Z" fill="${fill}" fill-opacity="${fillOp}"/><path d="M0 2.5 L9 -7"/>`;
          break;
        case 2: // Crescent moon
          path = `<path d="M3 -8 A8 8 0 1 0 8 4.5 A6 6 0 1 1 3 -8 Z" fill="${fill}" fill-opacity="${fillOp}"/>`;
          break;
        case 3: // Headphones
          path = `<path d="M-8 3 V-1 A8 8 0 0 1 8 -1 V3"/><rect x="-10" y="2" width="3.5" height="6" rx="1.6"/><rect x="6.5" y="2" width="3.5" height="6" rx="1.6"/>`;
          break;
        case 4: // Coffee cup
          path = `<path d="M-7 -3 H5 V4 A5 5 0 0 1 -7 4 Z" fill="${fill}" fill-opacity="${fillOp}"/><path d="M5 -1 H8 A2.5 2.5 0 0 1 8 4 H5"/><path d="M-3 -8 Q-1 -6 -3 -5 M1 -8 Q3 -6 1 -5"/>`;
          break;
        case 5: // Sparkle star
          path = `<path d="${star4(0, 0, 8.5, 2.4)}" fill="${fill}" fill-opacity="${fillOp}"/>`;
          break;
        case 6: // Shield lock
          path = `<path d="M0 -9 L8 -5.5 V1 C8 5.5 4.5 8.5 0 10 C-4.5 8.5 -8 5.5 -8 1 V-5.5 Z" fill="${fill}" fill-opacity="${fillOp}"/><path d="M-2.5 1 L-0.5 3 L3.5 -1.5"/>`;
          break;
        case 7: // Ringed planet
          path = `<circle cx="0" cy="0" r="5" fill="${fill}" fill-opacity="${fillOp}"/><ellipse cx="0" cy="0" rx="10.5" ry="3.2" transform="rotate(-22)"/>`;
          break;
        case 8: // Heart
          path = `<path d="M0 7 C-9 1 -10 -7 -4.5 -8 C-1.8 -8.5 0 -6 0 -4.5 C0 -6 1.8 -8.5 4.5 -8 C10 -7 9 1 0 7 Z" fill="${fill}" fill-opacity="${fillOp}"/>`;
          break;
        case 9: // Compass / Diamond
          path = `<circle cx="0" cy="0" r="8"/><polygon points="0,-5 2.4,0 0,5 -2.4,0" fill="${fill}" fill-opacity="${fillOp}"/>`;
          break;
        default: // Wave / Music note
          path = `<path d="M-5 6 V-5 L6 -8 V3"/><circle cx="-7" cy="6" r="2.2"/><circle cx="4" cy="3" r="2.2"/>`;
          break;
      }
      items.push(`<g transform="translate(${cx.toFixed(1)} ${cy.toFixed(1)}) rotate(${rot}) scale(${sc})">${path}</g>`);
    }
  }
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g fill="none" stroke="${stroke}" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round">${items.join('')}</g></svg>`;
  return { svg, w, h };
}

function buildTopographySvg(stroke: string, accent: string, rand: () => number): { svg: string; w: number; h: number } {
  const w = 280;
  const h = 280;
  const lines: string[] = [];
  const p1 = rand() * Math.PI * 2;
  const p2 = rand() * Math.PI * 2;
  for (let i = 0; i < 9; i++) {
    const baseY = ((i + 0.5) / 9) * h;
    let d = '';
    for (let s = 0; s <= 20; s++) {
      const t = s / 20;
      const x = t * w;
      const y =
        baseY +
        Math.sin(t * Math.PI * 2 + p1 + i * 0.55) * 16 +
        Math.cos(t * Math.PI * 4 + p2 - i * 0.3) * 6;
      d += `${s === 0 ? 'M' : 'L'}${x.toFixed(1)} ${y.toFixed(1)} `;
    }
    const col = i % 3 === 0 ? accent : stroke;
    lines.push(`<path d="${d}" stroke="${col}" stroke-width="${i % 3 === 0 ? '1.35' : '0.95'}" stroke-opacity="${i % 3 === 0 ? '0.8' : '0.55'}"/>`);
  }
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g fill="none">${lines.join('')}</g></svg>`;
  return { svg, w, h };
}

function buildStarfieldSvg(stroke: string, accent: string, rand: () => number): { svg: string; w: number; h: number } {
  const w = 280;
  const h = 280;
  const parts: string[] = [];
  const pts: Array<{ x: number; y: number }> = [];
  for (let i = 0; i < 42; i++) {
    const x = 8 + rand() * (w - 16);
    const y = 8 + rand() * (h - 16);
    if (i < 10) pts.push({ x, y });
    if (i < 5) {
      const r = 4.2 + rand() * 4.5;
      parts.push(`<path d="${star4(x, y, r, r * 0.24)}" fill="${i % 2 === 0 ? '#ffffff' : accent}" fill-opacity="0.9"/>`);
    } else {
      const r = 0.65 + rand() * 1.65;
      parts.push(`<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="${r.toFixed(2)}" fill="${i % 4 === 0 ? accent : '#ffffff'}" fill-opacity="${(0.35 + rand() * 0.6).toFixed(2)}"/>`);
    }
  }
  // Delicate constellation lines
  for (let i = 0; i < pts.length; i++) {
    for (let j = i + 1; j < pts.length; j++) {
      if (Math.hypot(pts[i].x - pts[j].x, pts[i].y - pts[j].y) < 92) {
        parts.push(
          `<line x1="${pts[i].x.toFixed(1)}" y1="${pts[i].y.toFixed(1)}" x2="${pts[j].x.toFixed(1)}" y2="${pts[j].y.toFixed(1)}" stroke="${stroke}" stroke-opacity="0.32" stroke-width="0.85"/>`,
        );
      }
    }
  }
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${parts.join('')}</svg>`;
  return { svg, w, h };
}

function buildSilkWavesSvg(stroke: string, accent: string, rand: () => number): { svg: string; w: number; h: number } {
  const w = 260;
  const h = 260;
  const p = rand() * Math.PI * 2;
  const waves: string[] = [];
  for (let i = 0; i < 6; i++) {
    const y0 = ((i + 0.5) / 6) * h;
    let d = '';
    for (let s = 0; s <= 18; s++) {
      const t = s / 18;
      const x = t * w;
      const y = y0 + Math.sin(t * Math.PI * 2 + p + i * 0.7) * 18;
      d += `${s === 0 ? 'M' : 'L'}${x.toFixed(1)} ${y.toFixed(1)} `;
    }
    waves.push(`<path d="${d}" stroke="${i % 2 === 0 ? stroke : accent}" stroke-width="${(1.8 + (i % 3) * 1.1).toFixed(1)}" stroke-opacity="0.55" stroke-linecap="round"/>`);
  }
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g fill="none">${waves.join('')}</g></svg>`;
  return { svg, w, h };
}

function buildPrismGlassSvg(stroke: string, accent: string, rand: () => number): { svg: string; w: number; h: number } {
  const w = 220;
  const h = 220;
  const els: string[] = [];
  for (let i = 0; i < 12; i++) {
    const cx = 18 + rand() * (w - 36);
    const cy = 18 + rand() * (h - 36);
    const size = 16 + rand() * 26;
    const rot = Math.round(rand() * 360);
    const k = i % 3;
    if (k === 0) {
      els.push(
        `<polygon points="0,${(-size * 0.55).toFixed(1)} ${(size * 0.55).toFixed(1)},${(size * 0.42).toFixed(1)} ${(-size * 0.55).toFixed(1)},${(size * 0.42).toFixed(1)}" transform="translate(${cx.toFixed(1)} ${cy.toFixed(1)}) rotate(${rot})" fill="${accent}" fill-opacity="0.14" stroke="${stroke}" stroke-width="1.1"/>`,
      );
    } else if (k === 1) {
      els.push(
        `<rect x="${(-size * 0.5).toFixed(1)}" y="${(-size * 0.28).toFixed(1)}" width="${size.toFixed(1)}" height="${(size * 0.56).toFixed(1)}" rx="${(size * 0.28).toFixed(1)}" transform="translate(${cx.toFixed(1)} ${cy.toFixed(1)}) rotate(${rot})" fill="${stroke}" fill-opacity="0.09" stroke="${stroke}" stroke-width="1.05"/>`,
      );
    } else {
      els.push(
        `<circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${(size * 0.36).toFixed(1)}" fill="none" stroke="${accent}" stroke-width="1.15" stroke-opacity="0.7"/>`,
      );
    }
  }
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${els.join('')}</svg>`;
  return { svg, w, h };
}

function buildCircuitCyberSvg(stroke: string, accent: string, rand: () => number): { svg: string; w: number; h: number } {
  const w = 204;
  const h = 204;
  const grid = 6;
  const step = w / grid;
  const parts: string[] = [];
  for (let i = 0; i < 12; i++) {
    let gx = Math.floor(rand() * (grid - 1));
    let gy = Math.floor(rand() * (grid - 1));
    const sx = (gx + 0.5) * step;
    const sy = (gy + 0.5) * step;
    let d = `M${sx.toFixed(1)} ${sy.toFixed(1)}`;
    for (let s = 0; s < 3; s++) {
      if (rand() > 0.5) gx = Math.max(0, Math.min(grid - 1, gx + (rand() > 0.5 ? 1 : -1)));
      else gy = Math.max(0, Math.min(grid - 1, gy + (rand() > 0.5 ? 1 : -1)));
      d += ` L${((gx + 0.5) * step).toFixed(1)} ${((gy + 0.5) * step).toFixed(1)}`;
    }
    const col = i % 3 === 0 ? accent : stroke;
    parts.push(`<path d="${d}" stroke="${col}" stroke-opacity="0.72"/>`);
    parts.push(`<circle cx="${sx.toFixed(1)}" cy="${sy.toFixed(1)}" r="2.6" stroke="${col}" stroke-opacity="0.85"/>`);
    parts.push(`<circle cx="${((gx + 0.5) * step).toFixed(1)}" cy="${((gy + 0.5) * step).toFixed(1)}" r="2.2" fill="${col}" fill-opacity="0.9"/>`);
  }
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g fill="none" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round">${parts.join('')}</g></svg>`;
  return { svg, w, h };
}

/* ======================== LIVING MESH SPEC ======================== */

export function computeLivingMeshSpec(
  prefs: Pick<
    AppPreferences,
    'wallpaper' | 'wallpaper_opacity' | 'wallpaper_seed' | 'wallpaper_scale' | 'wallpaper_color' | 'wallpaper_bg' | 'accent_color'
  >,
  theme: 'light' | 'dark',
  opts?: { compact?: boolean },
): LivingMeshSpec {
  const pattern = normalizePatternId(prefs.wallpaper);
  const seed = Number.isFinite(prefs.wallpaper_seed) ? Math.abs(Math.floor(prefs.wallpaper_seed)) || 42 : 42;
  const scalePct = Math.max(60, Math.min(180, prefs.wallpaper_scale || 100));
  const rawPct = Math.max(2, Math.min(75, prefs.wallpaper_opacity ?? 26));
  const rand = mulberry32(seed);

  const accent = sanitizeHexColor(prefs.accent_color, theme === 'dark' ? '#38bdf8' : '#00a884');
  const customBg = (prefs.wallpaper_bg || '').trim();
  const hasCustomBg = /^#[0-9a-fA-F]{6}$/.test(customBg) || /^#[0-9a-fA-F]{3}$/.test(customBg);

  const inherentlyDark = pattern === 'starfield' || pattern === 'circuit_cyber';
  let baseBg: string;
  if (hasCustomBg) {
    baseBg = sanitizeHexColor(customBg, '#0a1424');
  } else if (inherentlyDark) {
    baseBg = pattern === 'starfield' ? '#090e20' : '#090b16';
  } else if (theme === 'dark') {
    if (pattern === 'persian_girih') baseBg = '#081b21';
    else if (pattern === 'caspian_aurora') baseBg = '#071721';
    else if (pattern === 'silk_waves') baseBg = '#1b0f1b';
    else if (pattern === 'botanical') baseBg = '#091a16';
    else if (pattern === 'topography') baseBg = '#081524';
    else baseBg = '#0c1520';
  } else {
    if (pattern === 'persian_girih') baseBg = '#d9ecea';
    else if (pattern === 'caspian_aurora') baseBg = '#d8eee9';
    else if (pattern === 'botanical') baseBg = '#dfefe6';
    else if (pattern === 'silk_waves') baseBg = '#f7e5ea';
    else if (pattern === 'topography') baseBg = '#dbe9f6';
    else if (pattern === 'prism_glass') baseBg = '#e7e8f8';
    else baseBg = '#dceaf3';
  }

  const isDarkCanvas = isColorDark(baseBg);

  // Build 4 rich harmonic mesh orbs that give the background genuine atmospheric depth
  const orbSat = isDarkCanvas ? 78 : 74;
  const orbL1 = isDarkCanvas ? 44 : 74;
  const orbL2 = isDarkCanvas ? 48 : 78;
  const orbL3 = isDarkCanvas ? 40 : 80;
  const orbL4 = isDarkCanvas ? 52 : 76;
  const orbAlpha = isDarkCanvas ? 0.44 : 0.52;

  const c1 = shiftHue(accent, 0, orbSat, orbL1);
  const c2 = shiftHue(accent, 44, orbSat, orbL2);
  const c3 = shiftHue(accent, -52, Math.max(55, orbSat - 8), orbL3);
  const c4 = shiftHue(accent, 138, Math.max(50, orbSat - 14), orbL4);

  const orbs: [string, string, string, string] = [
    withAlpha(c1, orbAlpha),
    withAlpha(c2, orbAlpha * 0.92),
    withAlpha(c3, orbAlpha * 0.85),
    withAlpha(c4, orbAlpha * 0.65),
  ];

  // Pattern ink color
  const autoInk = !prefs.wallpaper_color || prefs.wallpaper_color === 'auto';
  const strokeColor = autoInk
    ? isDarkCanvas
      ? '#ffffff'
      : '#0f172a'
    : sanitizeHexColor(prefs.wallpaper_color, isDarkCanvas ? '#ffffff' : '#0f172a');
  const accentInk = autoInk ? shiftHue(accent, 22, 82, isDarkCanvas ? 72 : 42) : strokeColor;

  let patternUrl: string | null = null;
  let tileW = 240;
  let tileH = 240;

  if (pattern !== 'liquid_minimal') {
    let built: { svg: string; w: number; h: number };
    if (pattern === 'persian_girih') built = buildPersianGirihSvg(strokeColor, accentInk);
    else if (pattern === 'botanical') built = buildBotanicalSvg(strokeColor, accentInk, rand);
    else if (pattern === 'doodles') built = buildDoodlesSvg(strokeColor, accentInk, rand);
    else if (pattern === 'topography') built = buildTopographySvg(strokeColor, accentInk, rand);
    else if (pattern === 'starfield') built = buildStarfieldSvg(strokeColor, accentInk, rand);
    else if (pattern === 'silk_waves' || pattern === 'caspian_aurora') built = buildSilkWavesSvg(strokeColor, accentInk, rand);
    else if (pattern === 'prism_glass') built = buildPrismGlassSvg(strokeColor, accentInk, rand);
    else built = buildCircuitCyberSvg(strokeColor, accentInk, rand);

    tileW = built.w;
    tileH = built.h;
    patternUrl = `url("data:image/svg+xml,${encodeURIComponent(built.svg)}")`;
  }

  const compactMult = opts?.compact ? 0.42 : 1;
  const scaledW = Math.max(52, Math.round((tileW * scalePct * compactMult) / 100));
  const scaledH = Math.max(52, Math.round((tileH * scalePct * compactMult) / 100));

  const patternOpacity =
    pattern === 'starfield'
      ? Math.min(0.88, 0.25 + (rawPct / 100) * 0.9)
      : isDarkCanvas
      ? Math.min(0.45, 0.06 + (rawPct / 100) * 0.48)
      : Math.min(0.38, 0.05 + (rawPct / 100) * 0.42);

  return {
    baseBg,
    orbs,
    patternUrl,
    patternSize: `${scaledW}px ${scaledH}px`,
    patternOpacity,
    patternBlend: pattern === 'starfield' ? 'screen' : isDarkCanvas ? 'soft-light' : 'multiply',
    grainOpacity: isDarkCanvas ? 0.055 : 0.04,
    isDarkCanvas,
  };
}

/**
 * Legacy-compatible CSSProperties helper used for compact thumbnails or inline fallback.
 */
export function computeWallpaperStyle(
  prefs: Pick<
    AppPreferences,
    'wallpaper' | 'wallpaper_opacity' | 'wallpaper_seed' | 'wallpaper_scale' | 'wallpaper_color' | 'wallpaper_bg' | 'accent_color'
  >,
  theme: 'light' | 'dark',
  opts?: { compact?: boolean },
): CSSProperties {
  const spec = computeLivingMeshSpec(prefs, theme, opts);
  const meshLayers = [
    `radial-gradient(ellipse 72% 64% at 16% 18%, ${spec.orbs[0]}, transparent 68%)`,
    `radial-gradient(ellipse 68% 62% at 86% 24%, ${spec.orbs[1]}, transparent 66%)`,
    `radial-gradient(ellipse 70% 60% at 76% 86%, ${spec.orbs[2]}, transparent 68%)`,
    `radial-gradient(ellipse 64% 58% at 20% 84%, ${spec.orbs[3]}, transparent 64%)`,
  ];

  const allLayers = spec.patternUrl ? [spec.patternUrl, ...meshLayers] : meshLayers;
  const allSizes = spec.patternUrl ? [spec.patternSize, ...meshLayers.map(() => '100% 100%')] : meshLayers.map(() => '100% 100%');
  const allRepeats = spec.patternUrl ? ['repeat', ...meshLayers.map(() => 'no-repeat')] : meshLayers.map(() => 'no-repeat');

  return {
    backgroundColor: spec.baseBg,
    backgroundImage: allLayers.join(', '),
    backgroundSize: allSizes.join(', '),
    backgroundRepeat: allRepeats.join(', '),
  };
}
