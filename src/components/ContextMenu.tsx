import { useEffect } from 'react';
import {
  Bell,
  BellOff,
  Bookmark,
  CheckCheck,
  Copy,
  Forward,
  Info,
  Pencil,
  Pin,
  PinOff,
  Reply,
  Star,
  Trash2,
} from 'lucide-react';
import type { ChatDialog, ChatMessage } from '../types';

export type ContextMenuState =
  | { kind: 'message'; x: number; y: number; message: ChatMessage; isPinned: boolean; isBookmarked?: boolean }
  | { kind: 'dialog'; x: number; y: number; dialog: ChatDialog; isMuted: boolean; isFavorite?: boolean }
  | null;

interface Props {
  menu: ContextMenuState;
  quickReactions: string[];
  onClose: () => void;
  onReact: (messageId: string, emoji: string) => void;
  onReply: (message: ChatMessage) => void;
  onEdit: (message: ChatMessage) => void;
  onCopy: (message: ChatMessage) => void;
  onBookmark?: (message: ChatMessage) => void;
  onPinMessage: (message: ChatMessage) => void;
  onForward: (message: ChatMessage) => void;
  onDelete: (message: ChatMessage) => void;
  onToggleChatPin: (dialog: ChatDialog) => void;
  onToggleChatFavorite?: (dialog: ChatDialog) => void;
  onToggleChatMute: (dialog: ChatDialog) => void;
  onMarkChatRead: (dialog: ChatDialog) => void;
  onOpenDialogInfo: (dialog: ChatDialog) => void;
}

export function ContextMenu({
  menu,
  quickReactions,
  onClose,
  onReact,
  onReply,
  onEdit,
  onCopy,
  onBookmark,
  onPinMessage,
  onForward,
  onDelete,
  onToggleChatPin,
  onToggleChatFavorite,
  onToggleChatMute,
  onMarkChatRead,
  onOpenDialogInfo,
}: Props) {
  useEffect(() => {
    if (!menu) return;
    const handleDismiss = () => onClose();
    window.addEventListener('click', handleDismiss);
    return () => window.removeEventListener('click', handleDismiss);
  }, [menu, onClose]);

  if (!menu) return null;

  const vw = typeof window !== 'undefined' ? window.innerWidth : 1200;
  const vh = typeof window !== 'undefined' ? window.innerHeight : 800;
  const menuW = 248;
  const menuH = menu.kind === 'message' ? 350 : 230;
  const left = Math.max(12, Math.min(menu.x, vw - menuW - 12));
  const top = Math.max(40, Math.min(menu.y, vh - menuH - 12));

  return (
    <div
      className="tg-context-menu"
      style={{ left, top }}
      onClick={(e) => e.stopPropagation()}
      onContextMenu={(e) => e.preventDefault()}
    >
      {menu.kind === 'message' ? (
        <>
          <div className="tg-ctx-reactions">
            {quickReactions.map((em) => (
              <button
                key={em}
                className="tg-ctx-react-btn"
                onClick={() => {
                  onReact(menu.message.id, em);
                  onClose();
                }}
              >
                {em}
              </button>
            ))}
          </div>

          <button
            className="tg-ctx-item"
            onClick={() => {
              onReply(menu.message);
              onClose();
            }}
          >
            <Reply size={16} />
            <span>پاسخ</span>
          </button>

          {menu.message.outgoing && menu.message.text && (
            <button
              className="tg-ctx-item"
              onClick={() => {
                onEdit(menu.message);
                onClose();
              }}
            >
              <Pencil size={16} />
              <span>ویرایش</span>
            </button>
          )}

          {onBookmark && (
            <button
              className="tg-ctx-item"
              onClick={() => {
                onBookmark(menu.message);
                onClose();
              }}
            >
              <Bookmark size={16} fill={menu.isBookmarked ? 'currentColor' : 'none'} />
              <span>{menu.isBookmarked ? 'حذف از نشان‌شده‌ها' : 'نشان کردن محلی'}</span>
            </button>
          )}

          <button
            className="tg-ctx-item"
            onClick={() => {
              onPinMessage(menu.message);
              onClose();
            }}
          >
            {menu.isPinned ? <PinOff size={16} /> : <Pin size={16} />}
            <span>{menu.isPinned ? 'برداشتن سنجاق' : 'سنجاق کردن پیام'}</span>
          </button>

          <button
            className="tg-ctx-item"
            onClick={() => {
              onForward(menu.message);
              onClose();
            }}
          >
            <Forward size={16} />
            <span>هدایت به گفتگوی دیگر</span>
          </button>

          {menu.message.text && (
            <button
              className="tg-ctx-item"
              onClick={() => {
                onCopy(menu.message);
                onClose();
              }}
            >
              <Copy size={16} />
              <span>رونوشت متن</span>
            </button>
          )}

          <div className="tg-ctx-divider" />

          <button
            className="tg-ctx-item danger"
            onClick={() => {
              onDelete(menu.message);
              onClose();
            }}
          >
            <Trash2 size={16} />
            <span>حذف پیام</span>
          </button>
        </>
      ) : (
        <>
          <button
            className="tg-ctx-item"
            onClick={() => {
              onToggleChatPin(menu.dialog);
              onClose();
            }}
          >
            {menu.dialog.pinned ? <PinOff size={16} /> : <Pin size={16} />}
            <span>{menu.dialog.pinned ? 'برداشتن سنجاق' : 'سنجاق در بالا'}</span>
          </button>

          {onToggleChatFavorite && (
            <button
              className="tg-ctx-item"
              onClick={() => {
                onToggleChatFavorite(menu.dialog);
                onClose();
              }}
            >
              <Star size={16} fill={menu.isFavorite ? 'currentColor' : 'none'} />
              <span>{menu.isFavorite ? 'حذف از علاقه‌مندی‌ها' : 'افزودن به علاقه‌مندی محلی'}</span>
            </button>
          )}

          <button
            className="tg-ctx-item"
            onClick={() => {
              onToggleChatMute(menu.dialog);
              onClose();
            }}
          >
            {menu.isMuted ? <Bell size={16} /> : <BellOff size={16} />}
            <span>{menu.isMuted ? 'باصدا کردن اعلان‌ها' : 'بی‌صدا کردن گفتگو'}</span>
          </button>

          <button
            className="tg-ctx-item"
            onClick={() => {
              onMarkChatRead(menu.dialog);
              onClose();
            }}
          >
            <CheckCheck size={16} />
            <span>{menu.dialog.unread > 0 ? 'علامت به‌عنوان خوانده‌شده' : 'علامت خوانده‌نشده'}</span>
          </button>

          <button
            className="tg-ctx-item"
            onClick={() => {
              onOpenDialogInfo(menu.dialog);
              onClose();
            }}
          >
            <Info size={16} />
            <span>اطلاعات گفتگو</span>
          </button>
        </>
      )}
    </div>
  );
}
