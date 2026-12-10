import { Bookmark, MessageSquare, Trash2, X } from 'lucide-react';
import type { BookmarkItem } from '../utils/clientFeatures';

interface Props {
  open: boolean;
  bookmarks: BookmarkItem[];
  onClose: () => void;
  onJump: (chatId: string, messageId: string) => void;
  onRemove: (id: string) => void;
}

export function BookmarksDrawer({ open, bookmarks, onClose, onJump, onRemove }: Props) {
  if (!open) return null;

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="privacy-drawer" onClick={(e) => e.stopPropagation()}>
        <div className="privacy-header">
          <div style={{ display: 'flex', alignItems: 'center', gap: 9 }}>
            <Bookmark size={18} color="var(--tg-accent)" />
            <div>
              <div style={{ fontWeight: 800, fontSize: '0.96rem' }}>پیام‌های نشان‌شده محلی</div>
              <div style={{ fontSize: '0.73rem', color: 'var(--text-secondary)' }}>
                فقط روی سیستم شما ذخیره می‌شود ({bookmarks.length} مورد)
              </div>
            </div>
          </div>
          <button className="icon-btn" onClick={onClose} title="بستن">
            <X size={18} />
          </button>
        </div>

        <div className="privacy-body">
          {bookmarks.length === 0 ? (
            <div className="tg-shared-empty" style={{ padding: '44px 16px' }}>
              هنوز پیامی نشان نشده است. روی هر پیام کلیک‌راست کنید یا دکمه نشانک را بزنید تا سریع اینجا ذخیره شود.
            </div>
          ) : (
            <div className="bm-list">
              {bookmarks.map((b) => (
                <div key={b.id} className="bm-card">
                  <div className="bm-card-head">
                    <span className="bm-chat-badge">
                      <MessageSquare size={12} />
                      <span>{b.chatTitle}</span>
                    </span>
                    <span className="bm-time">{b.time}</span>
                  </div>
                  <div className="bm-sender">{b.sender}</div>
                  <div className="bm-text">{b.text}</div>
                  <div className="bm-actions">
                    <button
                      type="button"
                      className="choice-chip active"
                      style={{ padding: '4px 10px', fontSize: '0.73rem' }}
                      onClick={() => {
                        onJump(b.chatId, b.messageId);
                        onClose();
                      }}
                    >
                      پرش به پیام
                    </button>
                    <button
                      type="button"
                      className="icon-btn"
                      style={{ width: 28, height: 28, color: '#ef4444' }}
                      onClick={() => onRemove(b.id)}
                      title="حذف از نشان‌شده‌ها"
                    >
                      <Trash2 size={14} />
                    </button>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
