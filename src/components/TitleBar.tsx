import { useEffect, useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { Command, Eye, EyeOff, Lock, MonitorOff, ShieldCheck, Smartphone, VenetianMask } from 'lucide-react';
import appIconFallback from '../assets/app-icon.png';
import { getAppIconDataUrl, type AppIconId, type BrandId } from '../utils/themeSkins';

interface Props {
  title: string;
  brand?: BrandId;
  appIcon?: AppIconId;
  blockedCount?: number;
  showStatus?: boolean;
  privacyBlur: boolean;
  streamerMode: boolean;
  mobilePreview?: boolean;
  hasPin: boolean;
  onTogglePrivacyBlur: () => void;
  onToggleStreamerMode: () => void;
  onToggleMobilePreview?: () => void;
  onActivateDecoy: () => void;
  onOpenCommandPalette: () => void;
  onQuickLock: () => void;
}

export function TitleBar({
  title,
  brand,
  appIcon = 'jewel',
  blockedCount,
  showStatus = true,
  privacyBlur,
  streamerMode,
  mobilePreview = false,
  hasPin,
  onTogglePrivacyBlur,
  onToggleStreamerMode,
  onToggleMobilePreview,
  onActivateDecoy,
  onOpenCommandPalette,
  onQuickLock,
}: Props) {
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    const win = getCurrentWindow();
    void win.isMaximized().then(setMaximized).catch(() => {});
    void win
      .onResized(async () => {
        try {
          setMaximized(await win.isMaximized());
        } catch {
          // ignore
        }
      })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const handleMinimize = () => {
    void getCurrentWindow().minimize();
  };

  const handleToggleMax = () => {
    void getCurrentWindow().toggleMaximize();
  };

  const handleClose = () => {
    void getCurrentWindow().close();
  };

  return (
    <header className="win-titlebar" dir="ltr">
      <div className="win-titlebar-left" data-tauri-drag-region>
        <img
          src={brand ? getAppIconDataUrl(brand, appIcon) : appIconFallback}
          alt={title}
          className="win-titlebar-icon"
          style={{ borderRadius: 5 }}
        />
        <span className="win-titlebar-name">{title}</span>
        {showStatus && typeof blockedCount === 'number' && (
          <span className="win-titlebar-pill" title="تعداد ردیاب‌های مسدودشده توسط هسته Rust">
            <ShieldCheck size={12} />
            <span>{blockedCount} blocked</span>
          </span>
        )}
      </div>

      <div className="win-titlebar-drag" data-tauri-drag-region onDoubleClick={handleToggleMax} />

      <div className="win-titlebar-tools">
        <button
          type="button"
          className="win-cmd-pill"
          onClick={onOpenCommandPalette}
          title="منوی دستورات سریع (Ctrl+K)"
        >
          <Command size={11} />
          <span>Ctrl+K</span>
        </button>
        {onToggleMobilePreview && (
          <button
            type="button"
            className={`win-tool-btn ${mobilePreview ? 'active' : ''}`}
            onClick={onToggleMobilePreview}
            title={mobilePreview ? 'بازگشت به نمای دسکتاپ' : 'پیش‌نمایش حالت اپلیکیشن موبایل'}
          >
            <Smartphone size={14} />
          </button>
        )}
        <button
          type="button"
          className={`win-tool-btn ${streamerMode ? 'active' : ''}`}
          onClick={onToggleStreamerMode}
          title={streamerMode ? 'خروج از حالت استریمر (Alt+S)' : 'حالت استریمر: مخفی‌سازی پیش‌نمایش و شناسه‌ها (Alt+S)'}
        >
          <VenetianMask size={14} />
        </button>
        <button
          type="button"
          className="win-tool-btn"
          onClick={onActivateDecoy}
          title="پرده اضطراری یادداشت‌نویس (Boss Key — Alt+X)"
        >
          <MonitorOff size={13} />
        </button>
        <button
          type="button"
          className={`win-tool-btn ${privacyBlur ? 'active' : ''}`}
          onClick={onTogglePrivacyBlur}
          title={privacyBlur ? 'حذف تار کردن حریم خصوصی' : 'پرده حریم خصوصی (تار کردن گفتگوها)'}
        >
          {privacyBlur ? <EyeOff size={14} /> : <Eye size={14} />}
        </button>
        <button
          type="button"
          className={`win-tool-btn ${hasPin ? 'armed' : ''}`}
          onClick={onQuickLock}
          title={hasPin ? 'قفل فوری برنامه' : 'تنظیم رمز عبور در بخش تنظیمات'}
        >
          <Lock size={13} />
        </button>
      </div>

      <div className="win-caption-group">
        <button type="button" className="win-caption-btn" onClick={handleMinimize} aria-label="Minimize" title="Minimize">
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
            <path d="M0.5 5H9.5" stroke="currentColor" strokeWidth="1.15" />
          </svg>
        </button>
        <button
          type="button"
          className="win-caption-btn"
          onClick={handleToggleMax}
          aria-label={maximized ? 'Restore' : 'Maximize'}
          title={maximized ? 'Restore' : 'Maximize'}
        >
          {maximized ? (
            <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
              <path
                d="M2.5 2.5V0.9H9.1V7.5H7.5M0.9 2.5H7.5V9.1H0.9Z"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.05"
              />
            </svg>
          ) : (
            <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
              <rect x="0.8" y="0.8" width="8.4" height="8.4" rx="1" fill="none" stroke="currentColor" strokeWidth="1.1" />
            </svg>
          )}
        </button>
        <button type="button" className="win-caption-btn close" onClick={handleClose} aria-label="Close" title="Close">
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
            <path d="M1.2 1.2L8.8 8.8M8.8 1.2L1.2 8.8" stroke="currentColor" strokeWidth="1.2" />
          </svg>
        </button>
      </div>
    </header>
  );
}
