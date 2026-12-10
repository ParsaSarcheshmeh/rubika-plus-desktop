import { useEffect, useMemo, useRef, useState } from 'react';
import {
  Bookmark,
  Download,
  EyeOff,
  Ghost,
  Lock,
  MessageSquare,
  Moon,
  Search,
  Settings,
  ShieldAlert,
  ShieldCheck,
  Sparkles,
  Sun,
  Video,
  Zap,
} from 'lucide-react';
import type { ChatDialog } from '../types';

export interface PaletteAction {
  id: string;
  label: string;
  hint: string;
  keywords: string;
  icon: 'theme' | 'ghost' | 'streamer' | 'decoy' | 'bookmarks' | 'snippets' | 'export' | 'settings' | 'privacy' | 'calls' | 'lock' | 'spoiler';
  onRun: () => void;
}

interface Props {
  open: boolean;
  dialogs: ChatDialog[];
  theme: 'light' | 'dark';
  actions: PaletteAction[];
  onClose: () => void;
  onSelectChat: (chatId: string) => void;
}

export function CommandPalette({ open, dialogs, theme, actions, onClose, onSelectChat }: Props) {
  const [query, setQuery] = useState('');
  const [activeIdx, setActiveIdx] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (open) {
      setQuery('');
      setActiveIdx(0);
      setTimeout(() => inputRef.current?.focus(), 20);
    }
  }, [open]);

  const items = useMemo(() => {
    const q = query.trim().toLowerCase();
    const matchedActions = actions
      .filter((a) => !q || a.label.toLowerCase().includes(q) || a.hint.toLowerCase().includes(q) || a.keywords.toLowerCase().includes(q))
      .map((a) => ({ kind: 'action' as const, id: `act-${a.id}`, action: a }));

    const matchedChats = dialogs
      .filter((d) => !q || d.title.toLowerCase().includes(q) || (d.handle || '').toLowerCase().includes(q))
      .slice(0, q ? 12 : 6)
      .map((d) => ({ kind: 'chat' as const, id: `chat-${d.id}`, dialog: d }));

    return q ? [...matchedChats, ...matchedActions] : [...matchedActions, ...matchedChats];
  }, [query, actions, dialogs]);

  useEffect(() => {
    setActiveIdx(0);
  }, [query]);

  if (!open) return null;

  const renderIcon = (kind: PaletteAction['icon']) => {
    switch (kind) {
      case 'theme':
        return theme === 'dark' ? <Sun size={15} /> : <Moon size={15} />;
      case 'ghost':
        return <Ghost size={15} />;
      case 'streamer':
        return <EyeOff size={15} />;
      case 'decoy':
        return <ShieldAlert size={15} />;
      case 'bookmarks':
        return <Bookmark size={15} />;
      case 'snippets':
        return <Zap size={15} />;
      case 'export':
        return <Download size={15} />;
      case 'settings':
        return <Settings size={15} />;
      case 'privacy':
        return <ShieldCheck size={15} />;
      case 'calls':
        return <Video size={15} />;
      case 'lock':
        return <Lock size={15} />;
      default:
        return <Sparkles size={15} />;
    }
  };

  const runItem = (idx: number) => {
    const item = items[idx];
    if (!item) return;
    onClose();
    if (item.kind === 'chat') {
      onSelectChat(item.dialog.id);
    } else {
      item.action.onRun();
    }
  };

  return (
    <div className="modal-backdrop cmd-backdrop" onClick={onClose}>
      <div className="cmd-palette" onClick={(e) => e.stopPropagation()}>
        <div className="cmd-input-row">
          <Search size={17} color="var(--tg-accent)" />
          <input
            ref={inputRef}
            className="cmd-input"
            placeholder="جستجوی گفتگو یا اجرای دستور سریع... (مثلاً: حالت روح، خروجی، استریمر)"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'ArrowDown') {
                e.preventDefault();
                setActiveIdx((i) => (items.length ? (i + 1) % items.length : 0));
              } else if (e.key === 'ArrowUp') {
                e.preventDefault();
                setActiveIdx((i) => (items.length ? (i - 1 + items.length) % items.length : 0));
              } else if (e.key === 'Enter') {
                e.preventDefault();
                runItem(activeIdx);
              } else if (e.key === 'Escape') {
                e.preventDefault();
                onClose();
              }
            }}
          />
          <kbd className="cmd-kbd">ESC</kbd>
        </div>

        <div className="cmd-list">
          {items.length === 0 ? (
            <div className="cmd-empty">نتیجه‌ای پیدا نشد</div>
          ) : (
            items.map((item, idx) => (
              <button
                key={item.id}
                type="button"
                className={`cmd-row ${idx === activeIdx ? 'active' : ''}`}
                onMouseEnter={() => setActiveIdx(idx)}
                onClick={() => runItem(idx)}
              >
                <span className="cmd-row-icon">
                  {item.kind === 'chat' ? <MessageSquare size={15} /> : renderIcon(item.action.icon)}
                </span>
                <span className="cmd-row-main">
                  <span className="cmd-row-title">
                    {item.kind === 'chat' ? item.dialog.title : item.action.label}
                  </span>
                  <span className="cmd-row-sub">
                    {item.kind === 'chat'
                      ? item.dialog.last_message || item.dialog.subtitle
                      : item.action.hint}
                  </span>
                </span>
                <span className="cmd-row-tag">{item.kind === 'chat' ? 'گفتگو' : 'دستور'}</span>
              </button>
            ))
          )}
        </div>

        <div className="cmd-footer">
          <span>↑↓ جابجایی</span>
          <span>↵ اجرا</span>
          <span>Alt+X پرده اضطراری</span>
          <span>Ctrl+K منوی دستورات</span>
        </div>
      </div>
    </div>
  );
}
