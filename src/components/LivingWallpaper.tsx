import { useMemo } from 'react';
import { computeLivingMeshSpec } from '../utils/proceduralWallpaper';
import type { AppPreferences } from '../types';
import type { ClientPowerSettings } from '../utils/clientFeatures';

interface Props {
  prefs: Pick<
    AppPreferences,
    'wallpaper' | 'wallpaper_opacity' | 'wallpaper_seed' | 'wallpaper_scale' | 'wallpaper_color' | 'wallpaper_bg' | 'accent_color' | 'animations_enabled'
  >;
  power: Pick<ClientPowerSettings, 'wallpaperMotion' | 'wallpaperDim' | 'wallpaperBlur' | 'customWallpaperUrl'>;
  theme: 'light' | 'dark';
  compact?: boolean;
}

const GRAIN_SVG = `url("data:image/svg+xml,${encodeURIComponent(
  `<svg xmlns="http://www.w3.org/2000/svg" width="160" height="160"><filter id="n"><feTurbulence type="fractalNoise" baseFrequency="0.82" numOctaves="3" stitchTiles="stitch"/></filter><rect width="160" height="160" filter="url(#n)" opacity="0.9"/></svg>`,
)}")`;

export function LivingWallpaper({ prefs, power, theme, compact = false }: Props) {
  const spec = useMemo(
    () => computeLivingMeshSpec(prefs, theme, { compact }),
    [
      prefs.wallpaper,
      prefs.wallpaper_opacity,
      prefs.wallpaper_seed,
      prefs.wallpaper_scale,
      prefs.wallpaper_color,
      prefs.wallpaper_bg,
      prefs.accent_color,
      theme,
      compact,
    ],
  );

  const animate = !compact && prefs.animations_enabled && power.wallpaperMotion;
  const hasCustom = Boolean(power.customWallpaperUrl);
  const blurPx = Math.max(0, Math.min(16, power.wallpaperBlur || 0));
  const dimAlpha = Math.max(0, Math.min(0.65, (power.wallpaperDim || 0) / 100));

  return (
    <div
      className={`lw-root ${animate ? 'lw-animated' : ''} ${compact ? 'lw-compact' : ''}`}
      style={{ backgroundColor: spec.baseBg }}
      aria-hidden="true"
    >
      {hasCustom ? (
        <div
          className="lw-custom-img"
          style={{
            backgroundImage: `url("${power.customWallpaperUrl}")`,
            filter: blurPx > 0 ? `blur(${blurPx}px)` : undefined,
            transform: blurPx > 0 ? 'scale(1.06)' : undefined,
          }}
        />
      ) : (
        <div
          className="lw-mesh-wrap"
          style={blurPx > 0 ? { filter: `blur(${blurPx}px)`, transform: 'scale(1.04)' } : undefined}
        >
          <div className="lw-orb lw-orb-1" style={{ background: `radial-gradient(circle, ${spec.orbs[0]} 0%, transparent 70%)` }} />
          <div className="lw-orb lw-orb-2" style={{ background: `radial-gradient(circle, ${spec.orbs[1]} 0%, transparent 70%)` }} />
          <div className="lw-orb lw-orb-3" style={{ background: `radial-gradient(circle, ${spec.orbs[2]} 0%, transparent 72%)` }} />
          <div className="lw-orb lw-orb-4" style={{ background: `radial-gradient(circle, ${spec.orbs[3]} 0%, transparent 68%)` }} />
          <div className="lw-vignette" style={{ opacity: spec.isDarkCanvas ? 0.34 : 0.14 }} />
        </div>
      )}

      {!hasCustom && spec.patternUrl && (
        <div
          className="lw-pattern"
          style={{
            backgroundImage: spec.patternUrl,
            backgroundSize: spec.patternSize,
            opacity: spec.patternOpacity,
            mixBlendMode: spec.patternBlend,
          }}
        />
      )}

      {!compact && (
        <div
          className="lw-grain"
          style={{
            backgroundImage: GRAIN_SVG,
            opacity: hasCustom ? 0.03 : spec.grainOpacity,
          }}
        />
      )}

      {dimAlpha > 0 && <div className="lw-dim" style={{ background: `rgba(6, 10, 18, ${dimAlpha.toFixed(2)})` }} />}
    </div>
  );
}
