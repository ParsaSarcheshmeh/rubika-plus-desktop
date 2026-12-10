import { useState } from 'react';
import { BadgeCheck, Forward, Search, X } from 'lucide-react';
import type { ChatDialog, ChatMessage } from '../types';

interface Props {
  message: ChatMessage;
  dialogs: ChatDialog[];
  onClose: () => void;
  onSelectTarget: (targetChatId: string) => void;
}

export function ForwardModal({ message, dialogs, onClose, onSelectTarget }: Props) {
  const [query, setQuery] = useState('');

  const filtered = dialogs.filter((d) =>
    d.title.toLowerCase().includes(query.trim().toLowerCase())
  );

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="tg-forward-modal" onClick={(e) => e.stopPropagation()}>
        <div className="tg-forward-header">
          <div style={{ display: 'flex', alignItems: 'center', gap: 8, fontWeight: 700 }}>
            <Forward size={18} color="var(--tg-accent)" />
            <span>هدایت پیام به...</span>
          </div>
          <button className="icon-btn" onClick={onClose}>
            <X size={18} />
          </button>
        </div>

        <div className="tg-forward-preview">
          <span style={{ color: 'var(--tg-accent)', fontWeight: 700 }}>{message.sender}: </span>
          <span>{message.text}</span>
        </div>

        <div className="tg-forward-search">
          <Search size={15} color="var(--text-muted)" />
          <input
            placeholder="جستجوی گفتگو..."
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            autoFocus
          />
        </div>

        <div className="tg-forward-list">
          {filtered.map((d) => (
            <button key={d.id} className="tg-forward-row" onClick={() => onSelectTarget(d.id)}>
              <div className="avatar-circle" style={{ width: 40, height: 40, background: d.avatar_color }}>
                {d.avatar_initials}
              </div>
              <div style={{ flex: 1, minWidth: 0, textAlign: 'right' }}>
                <div style={{ fontWeight: 700, fontSize: '0.88rem', display: 'flex', alignItems: 'center', gap: 4 }}>
                  <span>{d.title}</span>
                  {d.verified && <BadgeCheck size={14} color="var(--tg-accent)" />}
                </div>
                <div style={{ fontSize: '0.73rem', color: 'var(--text-secondary)' }}>{d.subtitle}</div>
              </div>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
