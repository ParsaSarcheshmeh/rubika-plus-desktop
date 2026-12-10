import { useMemo, useState } from 'react';
import {
  Bell,
  BellOff,
  FileText,
  Image as ImageIcon,
  Link2,
  Pin,
  Search,
  ShieldCheck,
  X,
} from 'lucide-react';
import { PeerAvatar, PeerBadges } from './PeerAvatar';
import type { ChatDialog, PrivacySnapshot } from '../types';

interface Props {
  chat: ChatDialog;
  open: boolean;
  muted: boolean;
  privacy: PrivacySnapshot | null;
  onClose: () => void;
  onToggleMute: () => void;
  onTogglePinChat: () => void;
  onOpenSearch: () => void;
  onOpenPrivacy: () => void;
  onJumpToMessage: (msgId: string) => void;
}

export function ChatInfoPanel({
  chat,
  open,
  muted,
  privacy,
  onClose,
  onToggleMute,
  onTogglePinChat,
  onOpenSearch,
  onOpenPrivacy,
  onJumpToMessage,
}: Props) {
  const [mediaTab, setMediaTab] = useState<'links' | 'voice' | 'pinned'>('links');

  const linkItems = useMemo(() => {
    const out: { id: string; url: string; time: string }[] = [];
    const rx = /(https?:\/\/[^\s]+)/gi;
    for (const m of chat.messages) {
      const matches = m.text.match(rx);
      if (matches) {
        for (const u of matches) out.push({ id: m.id, url: u, time: m.time });
      }
    }
    return out;
  }, [chat.messages]);

  const voiceItems = useMemo(
    () =>
      chat.messages.filter(
        (m) =>
          m.is_voice ||
          m.media?.kind === 'voice' ||
          m.media?.kind === 'audio' ||
          m.text.startsWith('🎤 پیام صوتی (')
      ),
    [chat.messages]
  );

  return (
    <aside className={`tg-info-panel ${open ? 'open' : ''}`}>
      <div className="tg-info-inner">
        <div className="tg-info-header">
          <span style={{ fontWeight: 700, fontSize: '0.94rem' }}>اطلاعات گفتگو</span>
          <button className="icon-btn" onClick={onClose} title="بستن پنل">
            <X size={18} />
          </button>
        </div>

        <div className="tg-info-scroll">
          <div className="tg-info-hero">
            <PeerAvatar dialog={chat} className="tg-info-avatar" iconSize={30} />
            <div className="tg-info-title">
              <span>{chat.title}</span>
              <PeerBadges dialog={chat} iconSize={16} />
            </div>
            <div className="tg-info-sub">{chat.subtitle}</div>
          </div>

          <div className="tg-info-actions">
            <button className="tg-info-action-btn" onClick={onToggleMute}>
              {muted ? <BellOff size={18} /> : <Bell size={18} />}
              <span>{muted ? 'باصدا' : 'بی‌صدا'}</span>
            </button>
            <button className="tg-info-action-btn" onClick={onOpenSearch}>
              <Search size={18} />
              <span>جستجو</span>
            </button>
            <button className="tg-info-action-btn" onClick={onTogglePinChat}>
              <Pin size={18} />
              <span>{chat.pinned ? 'سنجاق‌شده' : 'سنجاق'}</span>
            </button>
            <button className="tg-info-action-btn" onClick={onOpenPrivacy}>
              <ShieldCheck size={18} />
              <span>{privacy?.ghost_mode ? 'حالت روح' : 'عادی'}</span>
            </button>
          </div>

          <div className="tg-info-section">
            <div className="tg-info-row">
              <div className="tg-info-row-val">
                {chat.category === 'channel'
                  ? 'کانال روبیکا'
                  : chat.category === 'group'
                  ? 'گروه گفتگو'
                  : chat.category === 'bot'
                  ? 'ربات'
                  : 'گفتگوی خصوصی'}
              </div>
              <div className="tg-info-row-lbl">نوع گفتگو</div>
            </div>
            <div className="tg-info-row">
              <div className="tg-info-row-val" dir="ltr" style={{ textAlign: 'right' }}>
                @{chat.id}
              </div>
              <div className="tg-info-row-lbl">شناسه یکتا</div>
            </div>
            <div className="tg-info-row">
              <div className="tg-info-row-val">
                {privacy?.ghost_mode ? 'فعال — تیک خواندن ارسال نمی‌شود' : 'غیرفعال'}
              </div>
              <div className="tg-info-row-lbl">سپر حریم خصوصی</div>
            </div>
          </div>

          <div className="tg-shared-tabs">
            <button className={`tg-shared-tab ${mediaTab === 'links' ? 'active' : ''}`} onClick={() => setMediaTab('links')}>
              <Link2 size={14} />
              <span>لینک ({linkItems.length})</span>
            </button>
            <button className={`tg-shared-tab ${mediaTab === 'voice' ? 'active' : ''}`} onClick={() => setMediaTab('voice')}>
              <ImageIcon size={14} />
              <span>صوت ({voiceItems.length})</span>
            </button>
            <button className={`tg-shared-tab ${mediaTab === 'pinned' ? 'active' : ''}`} onClick={() => setMediaTab('pinned')}>
              <FileText size={14} />
              <span>پیام ({chat.messages.length})</span>
            </button>
          </div>

          <div className="tg-shared-body">
            {mediaTab === 'links' &&
              (linkItems.length > 0 ? (
                <div className="tg-shared-list">
                  {linkItems.map((l, idx) => (
                    <button key={`${l.id}-${idx}`} className="tg-shared-item" onClick={() => onJumpToMessage(l.id)}>
                      <Link2 size={15} color="var(--tg-accent)" />
                      <span className="tg-shared-item-title" dir="ltr">
                        {l.url}
                      </span>
                      <span className="tg-shared-item-time">{l.time}</span>
                    </button>
                  ))}
                </div>
              ) : (
                <div className="tg-shared-empty">لینکی ثبت نشده است</div>
              ))}
            {mediaTab === 'voice' &&
              (voiceItems.length > 0 ? (
                <div className="tg-shared-list">
                  {voiceItems.map((v) => (
                    <button key={v.id} className="tg-shared-item" onClick={() => onJumpToMessage(v.id)}>
                      <FileText size={15} color="var(--tg-accent)" />
                      <span className="tg-shared-item-title">{v.media?.file_name || v.text}</span>
                      <span className="tg-shared-item-time">{v.time}</span>
                    </button>
                  ))}
                </div>
              ) : (
                <div className="tg-shared-empty">پیام صوتی ارسال نشده است</div>
              ))}
            {mediaTab === 'pinned' && (
              <div className="tg-shared-list">
                {chat.messages.slice(-5).map((m) => (
                  <button key={m.id} className="tg-shared-item" onClick={() => onJumpToMessage(m.id)}>
                    <FileText size={15} color="var(--tg-accent)" />
                    <span className="tg-shared-item-title">{m.text || m.media?.file_name || 'پیام'}</span>
                    <span className="tg-shared-item-time">{m.time}</span>
                  </button>
                ))}
              </div>
            )}
          </div>
        </div>
      </div>
    </aside>
  );
}
