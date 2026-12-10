import type { CSSProperties } from 'react';
import type { AppPreferences } from '../types';

export interface WallpaperPresetMeta {
  id: string;
  label: string;
  desc: string;
}

export const PROCEDURAL_WALLPAPERS: WallpaperPresetMeta[] = [
  { id: 'doodles', label: 'طرح تلگرامی', desc: 'آیکون‌های تصادفی وکتور با چیدمان رویه' },
  { id: 'topo', label: 'خطوط توپوگرافی', desc: 'موج‌های هم‌تراز پیوسته و ارگانیک' },
  { id: 'geo', label: 'معماری هندسی', desc: 'کاشی‌های باوهاوس و کمان‌های متقارن' },
  { id: 'constellation', label: 'صورت فلکی', desc: 'شبکه ستاره‌ای و گره‌های متصل' },
  { id: 'circuit', label: 'مدار رمزنگاری', desc: 'ردهای میکروچیپ و مسیرهای امن' },
  { id: 'hex', label: 'لانه زنبوری', desc: 'شبکه شش‌ضلعی مدرن با خانه‌های انتخابی' },
  { id: 'midnight', label: 'شب عمیق', desc: 'زمینه سرمه‌ای تیره با آسمان ستاره‌ای' },
  { id: 'clean', label: 'ساده و خلوت', desc: 'بوم یکدست بدون بافت اضافه' },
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
    case 'circuit':
    case 'hex':
    case 'midnight':
    case 'clean':
    case 'mint':
    case 'azure':
    case 'peach':
      return raw;
    default:
      return 'doodles';
  }
}

function sanitizeHexColor(color: string | undefined, fallback: string): string {
  const c = (color || '').trim();
  if (/^#[0-9a-fA-F]{6}$/.test(c) || /^#[0-9a-fA-F]{3}$/.test(c)) {
    return c;
  }
  return fallback;
}

function buildDoodlesSvg(w: number, h: number, stroke: string, opacity: number, rand: () => number): string {
  const cols = 4;
  const rows = 4;
  const cw = w / cols;
  const ch = h / rows;
  const shapes: string[] = [];

  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      if (rand() < 0.14) continue;
      const cx = (c + 0.25 + rand() * 0.5) * cw;
      const cy = (r + 0.25 + rand() * 0.5) * ch;
      const rot = Math.round((rand() - 0.5) * 58);
      const sc = (0.78 + rand() * 0.42).toFixed(2);
      const kind = Math.floor(rand() * 8);

      let path = '';
      switch (kind) {
        case 0:
          // Chat bubble
          path = `<rect x="-8" y="-6" width="16" height="12" rx="4"/><path d="M-3 6 L-6 10 L1 6"/>`;
          break;
        case 1:
          // Paper plane
          path = `<path d="M-8 0 L8 -6 L4 7 L0 2 Z"/><path d="M0 2 L8 -6"/>`;
          break;
        case 2:
          // Crescent / shield spark
          path = `<path d="M2 -7 A7 7 0 1 0 7 4 A5.2 5.2 0 1 1 2 -7 Z"/>`;
          break;
        case 3:
          // Smooth tilde wave
          path = `<path d="M-9 2 Q-4.5 -5 0 2 T9 2"/>`;
          break;
        case 4:
          // Concentric ring / dot
          path = `<circle cx="0" cy="0" r="6"/><circle cx="0" cy="0" r="2"/>`;
          break;
        case 5:
          // Sparkle 4-point
          path = `<path d="M0 -8 Q0 0 8 0 Q0 0 0 8 Q0 0 -8 0 Q0 0 0 -8 Z"/>`;
          break;
        case 6:
          // Triangle / prism
          path = `<path d="M0 -7 L7 6 L-7 6 Z"/>`;
          break;
        default:
          // Rounded diamond
          path = `<rect x="-5.5" y="-5.5" width="11" height="11" rx="2.5" transform="rotate(45)"/>`;
          break;
      }

      shapes.push(
        `<g transform="translate(${cx.toFixed(1)} ${cy.toFixed(1)}) rotate(${rot}) scale(${sc})">${path}</g>`,
      );
    }
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g fill="none" stroke="${stroke}" stroke-opacity="${opacity.toFixed(3)}" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round">${shapes.join('')}</g></svg>`;
}

function buildTopoSvg(w: number, h: number, stroke: string, opacity: number, rand: () => number): string {
  const curves: string[] = [];
  const lines = 6;
  const steps = 16;
  const amp1 = 8 + rand() * 8;
  const amp2 = 4 + rand() * 6;
  const p1 = rand() * Math.PI * 2;
  const p2 = rand() * Math.PI * 2;
  const freq2 = 2 + Math.floor(rand() * 2);

  for (let i = 0; i < lines; i++) {
    const baseY = ((i + 0.5) / lines) * h;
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
    curves.push(`<path d="${d}"/>`);
  }

  // Add 2 seeded island contour rings inside interior
  for (let k = 0; k < 2; k++) {
    const cx = (0.25 + rand() * 0.5) * w;
    const cy = (0.25 + rand() * 0.5) * h;
    const rx = 18 + rand() * 14;
    const ry = 12 + rand() * 10;
    const rot = Math.round(rand() * 180);
    curves.push(
      `<ellipse cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" rx="${rx.toFixed(1)}" ry="${ry.toFixed(1)}" transform="rotate(${rot} ${cx.toFixed(1)} ${cy.toFixed(1)})"/>`,
      `<ellipse cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" rx="${(rx * 0.54).toFixed(1)}" ry="${(ry * 0.54).toFixed(1)}" transform="rotate(${rot} ${cx.toFixed(1)} ${cy.toFixed(1)})"/>`,
    );
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g fill="none" stroke="${stroke}" stroke-opacity="${opacity.toFixed(3)}" stroke-width="1.25">${curves.join('')}</g></svg>`;
}

function buildGeoSvg(w: number, h: number, stroke: string, opacity: number, rand: () => number): string {
  const n = 4;
  const cw = w / n;
  const ch = h / n;
  const els: string[] = [];
  const softFill = (opacity * 0.42).toFixed(3);

  for (let r = 0; r < n; r++) {
    for (let c = 0; c < n; c++) {
      const x = c * cw;
      const y = r * ch;
      const mode = Math.floor(rand() * 6);
      if (mode === 0) {
        els.push(`<path d="M${x} ${y} L${x + cw} ${y + ch}"/>`);
      } else if (mode === 1) {
        els.push(`<path d="M${x + cw} ${y} L${x} ${y + ch}"/>`);
      } else if (mode === 2) {
        els.push(`<path d="M${x} ${y + ch} A${cw} ${ch} 0 0 1 ${x + cw} ${y}"/>`);
      } else if (mode === 3) {
        els.push(
          `<circle cx="${(x + cw / 2).toFixed(1)}" cy="${(y + ch / 2).toFixed(1)}" r="${(cw * 0.28).toFixed(1)}"/>`,
        );
      } else if (mode === 4) {
        els.push(
          `<polygon points="${x + cw / 2},${y + 4} ${x + cw - 4},${y + ch / 2} ${x + cw / 2},${y + ch - 4} ${x + 4},${y + ch / 2}" fill="${stroke}" fill-opacity="${softFill}"/>`,
        );
      } else {
        els.push(`<rect x="${x + 6}" y="${y + 6}" width="${cw - 12}" height="${ch - 12}" rx="4"/>`);
      }
    }
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g fill="none" stroke="${stroke}" stroke-opacity="${opacity.toFixed(3)}" stroke-width="1.25">${els.join('')}</g></svg>`;
}

function buildConstellationSvg(w: number, h: number, stroke: string, opacity: number, rand: () => number): string {
  const pts: Array<{ x: number; y: number; r: number }> = [];
  const count = 16;
  for (let i = 0; i < count; i++) {
    pts.push({
      x: 10 + rand() * (w - 20),
      y: 10 + rand() * (h - 20),
      r: 1.2 + rand() * 1.9,
    });
  }

  const lines: string[] = [];
  const maxDist = w * 0.34;
  for (let i = 0; i < pts.length; i++) {
    for (let j = i + 1; j < pts.length; j++) {
      const dx = pts[i].x - pts[j].x;
      const dy = pts[i].y - pts[j].y;
      const dist = Math.hypot(dx, dy);
      if (dist < maxDist) {
        lines.push(
          `<line x1="${pts[i].x.toFixed(1)}" y1="${pts[i].y.toFixed(1)}" x2="${pts[j].x.toFixed(1)}" y2="${pts[j].y.toFixed(1)}"/>`,
        );
      }
    }
  }

  const stars = pts
    .map(
      (p) =>
        `<circle cx="${p.x.toFixed(1)}" cy="${p.y.toFixed(1)}" r="${p.r.toFixed(1)}" fill="${stroke}" fill-opacity="${Math.min(0.95, opacity * 1.6).toFixed(3)}"/>`,
    )
    .join('');

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g stroke="${stroke}" stroke-opacity="${(opacity * 0.65).toFixed(3)}" stroke-width="1">${lines.join('')}</g>${stars}</svg>`;
}

function buildCircuitSvg(w: number, h: number, stroke: string, opacity: number, rand: () => number): string {
  const grid = 6;
  const step = w / grid;
  const traces: string[] = [];
  const nodes: string[] = [];

  for (let i = 0; i < 10; i++) {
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
    traces.push(`<path d="${d}"/>`);
    nodes.push(
      `<circle cx="${sx.toFixed(1)}" cy="${sy.toFixed(1)}" r="2.6"/>`,
      `<circle cx="${((gx + 0.5) * step).toFixed(1)}" cy="${((gy + 0.5) * step).toFixed(1)}" r="2.1" fill="${stroke}" fill-opacity="${opacity.toFixed(3)}"/>`,
    );
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g fill="none" stroke="${stroke}" stroke-opacity="${opacity.toFixed(3)}" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">${traces.join('')}${nodes.join('')}</g></svg>`;
}

function buildHexSvg(stroke: string, opacity: number, rand: () => number): { svg: string; w: number; h: number } {
  const r = 24;
  const dx = r * 1.5;
  const dy = r * Math.sqrt(3);
  const w = Math.round(dx * 4);
  const h = Math.round(dy * 2);
  const hexes: string[] = [];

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
      const fill = rand() < 0.22 ? (opacity * 0.45).toFixed(3) : '0';
      hexes.push(`<polygon points="${hexPath(cx, cy)}" fill="${stroke}" fill-opacity="${fill}"/>`);
    }
  }

  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g stroke="${stroke}" stroke-opacity="${(opacity * 0.85).toFixed(3)}" stroke-width="1">${hexes.join('')}</g></svg>`;
  return { svg, w, h };
}

export function computeWallpaperStyle(
  prefs: Pick<
    AppPreferences,
    'wallpaper' | 'wallpaper_opacity' | 'wallpaper_seed' | 'wallpaper_scale' | 'wallpaper_color' | 'wallpaper_bg' | 'accent_color'
  >,
  theme: 'light' | 'dark',
): CSSProperties {
  const pattern = normalizePatternId(prefs.wallpaper);
  const seed = Number.isFinite(prefs.wallpaper_seed) ? prefs.wallpaper_seed : 42;
  const scalePct = Math.max(60, Math.min(180, prefs.wallpaper_scale || 100));
  const rawOpacity = Math.max(2, Math.min(40, prefs.wallpaper_opacity ?? 10)) / 100;
  const rand = mulberry32(seed);

  let backgroundColor: string | undefined;
  const customBg = (prefs.wallpaper_bg || '').trim();
  if (/^#[0-9a-fA-F]{6}$/.test(customBg) || /^#[0-9a-fA-F]{3}$/.test(customBg)) {
    backgroundColor = customBg;
  } else if (pattern === 'midnight') {
    backgroundColor = '#0f1a28';
  } else if (pattern === 'mint') {
    backgroundColor = theme === 'dark' ? '#0b1c18' : '#d6ede3';
  } else if (pattern === 'azure') {
    backgroundColor = theme === 'dark' ? '#0e1d2e' : '#d9ebff';
  } else if (pattern === 'peach') {
    backgroundColor = theme === 'dark' ? '#241812' : '#f7e5d7';
  }

  if (pattern === 'clean' || pattern === 'mint' || pattern === 'azure' || pattern === 'peach') {
    return backgroundColor ? { backgroundColor, backgroundImage: 'none' } : { backgroundImage: 'none' };
  }

  const defaultInk =
    pattern === 'midnight'
      ? '#93c5fd'
      : sanitizeHexColor(prefs.accent_color, theme === 'dark' ? '#60a5fa' : '#00a884');
  const stroke =
    !prefs.wallpaper_color || prefs.wallpaper_color === 'auto'
      ? defaultInk
      : sanitizeHexColor(prefs.wallpaper_color, defaultInk);

  const effectiveOpacity = pattern === 'midnight' ? Math.min(0.55, rawOpacity * 1.45) : rawOpacity;

  let svg = '';
  let tileW = 220;
  let tileH = 220;

  if (pattern === 'doodles') {
    svg = buildDoodlesSvg(220, 220, stroke, effectiveOpacity, rand);
    tileW = 220;
    tileH = 220;
  } else if (pattern === 'topo') {
    svg = buildTopoSvg(240, 240, stroke, effectiveOpacity, rand);
    tileW = 240;
    tileH = 240;
  } else if (pattern === 'geo') {
    svg = buildGeoSvg(180, 180, stroke, effectiveOpacity, rand);
    tileW = 180;
    tileH = 180;
  } else if (pattern === 'constellation' || pattern === 'midnight') {
    svg = buildConstellationSvg(220, 220, stroke, effectiveOpacity, rand);
    tileW = 220;
    tileH = 220;
  } else if (pattern === 'circuit') {
    svg = buildCircuitSvg(192, 192, stroke, effectiveOpacity, rand);
    tileW = 192;
    tileH = 192;
  } else if (pattern === 'hex') {
    const res = buildHexSvg(stroke, effectiveOpacity, rand);
    svg = res.svg;
    tileW = res.w;
    tileH = res.h;
  }

  const scaledW = Math.round((tileW * scalePct) / 100);
  const scaledH = Math.round((tileH * scalePct) / 100);
  const dataUrl = `url("data:image/svg+xml,${encodeURIComponent(svg)}")`;

  return {
    ...(backgroundColor ? { backgroundColor } : {}),
    backgroundImage: dataUrl,
    backgroundSize: `${scaledW}px ${scaledH}px`,
    backgroundRepeat: 'repeat',
  };
}
