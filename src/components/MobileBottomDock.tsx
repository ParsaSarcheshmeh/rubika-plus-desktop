import { Bookmark, MessageCircle, Settings, ShieldCheck, Video } from 'lucide-react';

export type MobileTab = 'chats' | 'calls' | 'bookmarks' | 'security' | 'settings';

interface Props {
  activeTab: MobileTab;
  unreadTotal: number;
  bookmarksCount: number;
  blockedCount: number;
  hidden?: boolean;
  onSelect: (tab: MobileTab) => void;
}

function hapticTap() {
  try {
    if (typeof navigator !== 'undefined' && 'vibrate' in navigator) {
      navigator.vibrate(8);
    }
  } catch {
    // optional
  }
}

export function MobileBottomDock({
  activeTab,
  unreadTotal,
  bookmarksCount,
  blockedCount,
  hidden = false,
  onSelect,
}: Props) {
  if (hidden) return null;

  const items: { id: MobileTab; label: string; badge?: number; icon: React.ReactNode }[] = [
    { id: 'chats', label: 'گفتگوها', badge: unreadTotal, icon: <MessageCircle size={20} /> },
    { id: 'calls', label: 'تماس‌ها', icon: <Video size={20} /> },
    { id: 'bookmarks', label: 'نشان‌شده', badge: bookmarksCount, icon: <Bookmark size={19} /> },
    { id: 'security', label: 'امنیت', badge: blockedCount, icon: <ShieldCheck size={20} /> },
    { id: 'settings', label: 'تنظیمات', icon: <Settings size={19} /> },
  ];

  return (
    <nav className="mob-dock" aria-label="ناوبری موبایل">
      {items.map((item) => {
        const isActive = activeTab === item.id;
        return (
          <button
            key={item.id}
            type="button"
            className={`mob-dock-btn ${isActive ? 'active' : ''}`}
            onClick={() => {
              hapticTap();
              onSelect(item.id);
            }}
          >
            <span className="mob-dock-icon-wrap">
              {item.icon}
              {typeof item.badge === 'number' && item.badge > 0 && (
                <span className={`mob-dock-badge ${item.id === 'security' ? 'shield' : ''}`}>
                  {item.badge > 99 ? '99+' : item.badge}
                </span>
              )}
            </span>
            <span className="mob-dock-label">{item.label}</span>
          </button>
        );
      })}
    </nav>
  );
}
