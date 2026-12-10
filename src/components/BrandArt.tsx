import { Command, Palette, ShieldCheck, Sparkles } from 'lucide-react';
import { getAppIconDataUrl, type AppIconId, type BrandId } from '../utils/themeSkins';

export function AppIconBadge({
  brand,
  iconId,
  size = 24,
  className = '',
}: {
  brand: BrandId;
  iconId: AppIconId;
  size?: number;
  className?: string;
}) {
  return (
    <img
      src={getAppIconDataUrl(brand, iconId)}
      alt={brand}
      width={size}
      height={size}
      className={`brand-app-icon ${className}`}
      style={{ width: size, height: size, borderRadius: Math.round(size * 0.24), flexShrink: 0 }}
    />
  );
}

export function EmptyStageArt({
  brand,
  iconId,
  blockedCount,
  onOpenCommandPalette,
  onOpenSettings,
  onOpenPrivacy,
}: {
  brand: BrandId;
  iconId: AppIconId;
  blockedCount: number;
  onOpenCommandPalette: () => void;
  onOpenSettings: () => void;
  onOpenPrivacy: () => void;
}) {
  const meta =
    brand === 'bale'
      ? {
          title: 'بله — آتلیه فیروزه‌ای',
          subtitle: 'پیام‌رسانی سریع، بدون ردیاب و با پس‌زمینه‌های زنده',
          accent: '#00a884',
        }
      : brand === 'rubika'
      ? {
          title: 'روبیکا — استودیو منشور',
          subtitle: 'تجربه بومی، سبک و بدون تبلیغات با سپر حریم خصوصی',
          accent: '#3b82f6',
        }
      : {
          title: 'ایتا — کارگاه سفال و نور',
          subtitle: 'کانال‌ها و گفتگوها در محیطی آرام، امن و بدون تله‌متری',
          accent: '#ff7634',
        };

  return (
    <div className="empty-art-card">
      <div className="empty-art-visual">
        <svg className="empty-art-rings" viewBox="0 0 220 220" width="220" height="220" aria-hidden="true">
          <circle cx="110" cy="110" r="96" fill="none" stroke="var(--tg-accent)" strokeOpacity="0.16" strokeWidth="1.2" strokeDasharray="4 6" />
          <circle cx="110" cy="110" r="72" fill="none" stroke="var(--tg-accent)" strokeOpacity="0.24" strokeWidth="1.2" />
          <circle cx="110" cy="110" r="48" fill="var(--tg-accent)" fillOpacity="0.1" />
        </svg>
        <div className="empty-art-emblem">
          <AppIconBadge brand={brand} iconId={iconId} size={74} />
        </div>
      </div>

      <h2 className="empty-art-title">{meta.title}</h2>
      <p className="empty-art-sub">{meta.subtitle}</p>

      <div className="empty-art-actions">
        <button type="button" className="empty-art-pill" onClick={onOpenCommandPalette}>
          <Command size={14} />
          <span>دستورات سریع (Ctrl+K)</span>
        </button>
        <button type="button" className="empty-art-pill" onClick={onOpenSettings}>
          <Palette size={14} />
          <span>پوسته‌ها و آیکون‌ها</span>
        </button>
        <button type="button" className="empty-art-pill shield" onClick={onOpenPrivacy}>
          <ShieldCheck size={14} />
          <span>{blockedCount} ردیاب مسدودشده</span>
        </button>
      </div>

      <div className="empty-art-hint">
        <Sparkles size={13} />
        <span>یک گفتگو را از فهرست انتخاب کنید تا شروع شود</span>
      </div>
    </div>
  );
}
