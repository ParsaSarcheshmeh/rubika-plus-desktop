import { useState } from 'react';
import { Plus, Trash2, X, Zap } from 'lucide-react';
import type { QuickSnippet } from '../utils/clientFeatures';

interface Props {
  open: boolean;
  snippets: QuickSnippet[];
  onClose: () => void;
  onSave: (next: QuickSnippet[]) => void;
  onInsert: (body: string) => void;
}

export function SnippetsModal({ open, snippets, onClose, onSave, onInsert }: Props) {
  const [trigger, setTrigger] = useState('');
  const [title, setTitle] = useState('');
  const [body, setBody] = useState('');

  if (!open) return null;

  const handleAdd = () => {
    const cleanTrigger = trigger.trim().replace(/^\/+/, '');
    const cleanBody = body.trim();
    if (!cleanTrigger || !cleanBody) return;
    const next: QuickSnippet[] = [
      ...snippets,
      {
        id: `snip-${Date.now()}`,
        trigger: cleanTrigger,
        title: title.trim() || cleanTrigger,
        body: cleanBody,
      },
    ];
    onSave(next);
    setTrigger('');
    setTitle('');
    setBody('');
  };

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="tg-forward-modal" style={{ maxWidth: 500 }} onClick={(e) => e.stopPropagation()}>
        <div className="tg-forward-header">
          <div style={{ display: 'flex', alignItems: 'center', gap: 8, fontWeight: 800 }}>
            <Zap size={17} color="var(--tg-accent)" />
            <span>پاسخ‌های آماده (Quick Snippets)</span>
          </div>
          <button className="icon-btn" onClick={onClose}>
            <X size={18} />
          </button>
        </div>

        <div style={{ padding: 16, display: 'flex', flexDirection: 'column', gap: 12, maxHeight: '72vh', overflowY: 'auto' }}>
          <div style={{ fontSize: '0.78rem', color: 'var(--text-secondary)', lineHeight: 1.6 }}>
            در کادر پیام علامت <code>/</code> را تایپ کنید تا پاسخ‌های آماده فوری ظاهر شوند، یا روی هر مورد کلیک کنید تا درج شود.
          </div>

          <div className="snip-list">
            {snippets.map((s) => (
              <div key={s.id} className="snip-row">
                <button
                  type="button"
                  className="snip-row-main"
                  onClick={() => {
                    onInsert(s.body);
                    onClose();
                  }}
                >
                  <div className="snip-row-top">
                    <span className="snip-trigger" dir="ltr">/{s.trigger}</span>
                    <span className="snip-title">{s.title}</span>
                  </div>
                  <div className="snip-body">{s.body}</div>
                </button>
                <button
                  type="button"
                  className="icon-btn"
                  style={{ width: 30, height: 30, color: '#ef4444' }}
                  onClick={() => onSave(snippets.filter((x) => x.id !== s.id))}
                  title="حذف"
                >
                  <Trash2 size={14} />
                </button>
              </div>
            ))}
          </div>

          <div className="setting-block" style={{ marginBottom: 0 }}>
            <div className="setting-title">افزودن پاسخ آماده جدید</div>
            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8, marginBottom: 8 }}>
              <input
                className="living-input"
                style={{ marginBottom: 0 }}
                placeholder="میانبر (مثلاً: کارت)"
                value={trigger}
                onChange={(e) => setTrigger(e.target.value)}
              />
              <input
                className="living-input"
                style={{ marginBottom: 0 }}
                placeholder="عنوان کوتاه"
                value={title}
                onChange={(e) => setTitle(e.target.value)}
              />
            </div>
            <textarea
              className="living-input"
              rows={2}
              style={{ marginBottom: 8, resize: 'vertical' }}
              placeholder="متن کامل پیام آماده..."
              value={body}
              onChange={(e) => setBody(e.target.value)}
            />
            <button type="button" className="btn-primary" onClick={handleAdd} disabled={!trigger.trim() || !body.trim()}>
              <Plus size={15} />
              <span>افزودن میانبر</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
