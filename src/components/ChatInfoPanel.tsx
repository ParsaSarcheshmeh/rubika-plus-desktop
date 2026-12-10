import { useMemo, useState } from 'react';
import {
  ArchiveRestore,
  Bell,
  BellOff,
  Download,
  FileJson,
  FileText,
  Image as ImageIcon,
  Link2,
  Pin,
  Search,
  ShieldCheck,
  StickyNote,
  X,
} from 'lucide-react';
import { PeerAvatar, PeerBadges } from './PeerAvatar';
import { exportChatToJson, exportChatToMarkdown, type VaultDeletedEntry } from '../utils/clientFeatures';
import type { ChatDialog, PrivacySnapshot } from '../types';

interface Props {
  chat: ChatDialog;
  open: boolean;
  muted: boolean;
  privacy: PrivacySnapshot | null;
  localNote: string;
  deletedArchive: VaultDeletedEntry[];
  onChangeLocalNote: (note: string) => void;
  onClose: () => void;
  onToggleMute: () => void;
  onTogglePinChat: () => void;
  onOpenSearch: () => void;
  onOpenPrivacy: () => void;
  onJumpToMessage: (msgId: string) => void;
  onToast: (msg: string) => void;
}

export function ChatInfoPanel({
  chat,
  open,
  muted,
  privacy,
  localNote,
  deletedArchive,
  onChangeLocalNote,
  onClose,
  onToggleMute,
  onTogglePinChat,
  onOpenSearch,
  onOpenPrivacy,
  onJumpToMessage,
  onToast,
}: Props) {
  const [mediaTab, setMediaTab] = useState<'media' | 'files' | 'links' | 'vault'>('media');

  const mediaItems = useMemo(
    () => chat.messages.filter((m) => m.media && ['photo', 'gif', 'sticker', 'video'].includes(m.media.kind)),
    [chat.messages],
  );

  const fileItems = useMemo(
    () => chat.messages.filter((m) => m.media && !['photo', 'gif', 'sticker', 'video'].includes(m.media.kind)),
    [chat.messages],
  );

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
                {chat.is_official
                  ? 'سرویس / حساب رسمی'
                  : chat.category === 'channel'
                  ? 'کانال عمومی'
                  : chat.category === 'group'
                  ? 'گروه گفتگو'
                  : chat.category === 'bot'
                  ? 'ربات'
                  : 'گفتگوی خصوصی'}
              </div>
              <div className="tg-info-row-lbl">نوع گفتگو</div>
            </div>
            <div className="tg-info-row">
              <div className="tg-info-row-val streamer-redact" dir="ltr" style={{ textAlign: 'right' }}>
                {chat.handle || `@${chat.id}`}
              </div>
              <div className="tg-info-row-lbl">{chat.handle ? 'نام کاربری' : 'شناسه گفتگو'}</div>
            </div>
          </div>

          {/* Private Local Scratchpad Note */}
          <div className="tg-info-note-box">
            <div className="tg-info-note-head">
              <StickyNote size={14} color="var(--tg-accent)" />
              <span>یادداشت محرمانه محلی (هرگز ارسال نمی‌شود)</span>
            </div>
            <textarea
              className="tg-info-note-input"
              rows={3}
              placeholder="مثلاً شماره کارت، یادآوری قرار، یا نکات مهم درباره این مخاطب..."
              value={localNote}
              onChange={(e) => onChangeLocalNote(e.target.value)}
            />
          </div>

          {/* Export Chat Tools */}
          <div className="tg-info-export-row">
            <button
              type="button"
              className="tg-info-export-btn"
              onClick={() => {
                exportChatToMarkdown(chat);
                onToast('خروجی Markdown گفتگو دانلود شد');
              }}
            >
              <Download size={14} />
              <span>خروجی Markdown</span>
            </button>
            <button
              type="button"
              className="tg-info-export-btn"
              onClick={() => {
                exportChatToJson(chat);
                onToast('خروجی JSON گفتگو دانلود شد');
              }}
            >
              <FileJson size={14} />
              <span>خروجی JSON</span>
            </button>
          </div>

          <div className="tg-shared-tabs">
            <button className={`tg-shared-tab ${mediaTab === 'media' ? 'active' : ''}`} onClick={() => setMediaTab('media')}>
              <ImageIcon size={13} />
              <span>رسانه ({mediaItems.length})</span>
            </button>
            <button className={`tg-shared-tab ${mediaTab === 'files' ? 'active' : ''}`} onClick={() => setMediaTab('files')}>
              <FileText size={13} />
              <span>فایل ({fileItems.length})</span>
            </button>
            <button className={`tg-shared-tab ${mediaTab === 'links' ? 'active' : ''}`} onClick={() => setMediaTab('links')}>
              <Link2 size={13} />
              <span>لینک ({linkItems.length})</span>
            </button>
            <button className={`tg-shared-tab ${mediaTab === 'vault' ? 'active' : ''}`} onClick={() => setMediaTab('vault')}>
              <ArchiveRestore size={13} />
              <span>ضدحذف ({deletedArchive.length})</span>
            </button>
          </div>

          <div className="tg-shared-body">
            {mediaTab === 'media' && (
              mediaItems.length > 0 ? (
                <div className="tg-shared-list">
                  {mediaItems.map((m) => (
                    <button key={m.id} className="tg-shared-item" onClick={() => onJumpToMessage(m.id)}>
                      <ImageIcon size={15} color="var(--tg-accent)" />
                      <span className="tg-shared-item-title">{m.media?.file_name || 'تصویر / رسانه'}</span>
                      <span className="tg-shared-item-time">{m.time}</span>
                    </button>
                  ))}
                </div>
              ) : (
                <div className="tg-shared-empty">رسانه‌ای در این گفتگو وجود ندارد</div>
              )
            )}
            {mediaTab === 'files' && (
              fileItems.length > 0 ? (
                <div className="tg-shared-list">
                  {fileItems.map((m) => (
                    <button key={m.id} className="tg-shared-item" onClick={() => onJumpToMessage(m.id)}>
                      <FileText size={15} color="var(--tg-accent)" />
                      <span className="tg-shared-item-title">{m.media?.file_name || 'فایل'}</span>
                      <span className="tg-shared-item-time">{m.time}</span>
                    </button>
                  ))}
                </div>
              ) : (
                <div className="tg-shared-empty">فایلی ارسال نشده است</div>
              )
            )}
            {mediaTab === 'links' && (
              linkItems.length > 0 ? (
                <div className="tg-shared-list">
                  {linkItems.map((l, idx) => (
                    <button key={`${l.id}-${idx}`} className="tg-shared-item" onClick={() => onJumpToMessage(l.id)}>
                      <Link2 size={15} color="var(--tg-accent)" />
                      <span className="tg-shared-item-title" dir="ltr">{l.url}</span>
                      <span className="tg-shared-item-time">{l.time}</span>
                    </button>
                  ))}
                </div>
              ) : (
                <div className="tg-shared-empty">لینکی پیدا نشد</div>
              )
            )}
            {mediaTab === 'vault' && (
              deletedArchive.length > 0 ? (
                <div className="tg-shared-list">
                  {deletedArchive.map((d) => (
                    <div key={d.messageId} className="vault-deleted-card">
                      <div className="vault-deleted-head">
                        <span>{d.sender}</span>
                        <span>حذف‌شده • {d.detectedAt}</span>
                      </div>
                      <div className="vault-deleted-text">{d.text}</div>
                    </div>
                  ))}
                </div>
              ) : (
                <div className="tg-shared-empty">
                  اگر پیامی پس از مشاهده توسط فرستنده حذف شود، نسخه محلی آن اینجا حفظ می‌شود.
                </div>
              )
            )}
          </div>
        </div>
      </div>
    </aside>
  );
}
