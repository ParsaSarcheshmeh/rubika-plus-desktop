import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  CheckCircle2,
  ExternalLink,
  Phone,
  PhoneCall,
  Radio,
  RefreshCw,
  ShieldAlert,
  Users,
  X,
} from 'lucide-react';
import type { ChatDialog, RubikaCallLogSummary, RubikaVoiceChatSession } from '../types';

interface Props {
  activeChat: ChatDialog | null;
  dialogs: ChatDialog[];
  onClose: () => void;
  onStartVoiceChat: (chatId: string) => void;
  onOpenChat: (chatId: string) => void;
  onToast: (msg: string) => void;
}

export function RubikaCallsModal({
  activeChat,
  dialogs,
  onClose,
  onStartVoiceChat,
  onOpenChat,
  onToast,
}: Props) {
  const [logs, setLogs] = useState<RubikaCallLogSummary[]>([]);
  const [loading, setLoading] = useState(false);
  const [liveUrlInput, setLiveUrlInput] = useState('');
  const webRtcReady = typeof RTCPeerConnection !== 'undefined';

  const loadLogs = async () => {
    setLoading(true);
    try {
      const items = await invoke<RubikaCallLogSummary[]>('get_rubika_call_logs');
      setLogs(items);
    } catch {
      setLogs([]);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void loadLogs();
  }, []);

  const groupOrChannels = dialogs.filter(
    (d) => d.category === 'group' || d.category === 'channel'
  );

  const handleOpenWebWindow = async () => {
    try {
      await invoke('open_rubika_web_window', { url: 'https://web.rubika.ir' });
      onToast('پنجره وب روبیکا برای تماس/پخش زنده باز شد');
    } catch (err) {
      onToast(String(err));
    }
  };

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="call-hub-modal" onClick={(e) => e.stopPropagation()}>
        <div className="call-hub-head">
          <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
            <div className="call-hub-icon">
              <Radio size={18} />
            </div>
            <div>
              <div style={{ fontWeight: 800, fontSize: '0.98rem' }}>تماس‌ها، ویس‌چت و پخش زنده روبیکا</div>
              <div style={{ fontSize: '0.73rem', color: 'var(--text-secondary)' }}>
                اتصال مستقیم WebRTC به ویس‌چت گروه‌ها و کانال‌ها
              </div>
            </div>
          </div>
          <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
            <span className={`call-webrtc-badge ${webRtcReady ? 'ok' : 'warn'}`}>
              {webRtcReady ? <CheckCircle2 size={13} /> : <ShieldAlert size={13} />}
              {webRtcReady ? 'WebRTC آماده' : 'WebRTC محدود'}
            </span>
            <button className="icon-btn" onClick={() => void loadLogs()} title="به‌روزرسانی">
              <RefreshCw size={16} className={loading ? 'spin' : ''} />
            </button>
            <button className="icon-btn" onClick={onClose}>
              <X size={18} />
            </button>
          </div>
        </div>

        <div className="call-hub-body">
          <div className="call-meet-hero">
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 10, flexWrap: 'wrap' }}>
              <div>
                <div style={{ fontWeight: 800, fontSize: '0.9rem' }}>گفتگوی صوتی گروهی و پخش زنده</div>
                <div style={{ fontSize: '0.75rem', color: 'var(--text-secondary)', marginTop: 2 }}>
                  ویس‌چت مستقیم بومی با موتور WebRTC روبیکا (`createGroupVoiceChat` / `joinGroupVoiceChat`)
                </div>
              </div>
              <button className="wp-seed-btn" onClick={() => void handleOpenWebWindow()}>
                <ExternalLink size={15} />
                <span>باز کردن روبیکا وب</span>
              </button>
            </div>
            <form
              onSubmit={(e) => {
                e.preventDefault();
                const target = liveUrlInput.trim() || 'https://web.rubika.ir';
                void invoke('open_rubika_web_window', { url: target })
                  .then(() => onToast('پنجره پخش زنده روبیکا باز شد'))
                  .catch((err) => onToast(String(err)));
              }}
              style={{ display: 'flex', gap: 8, marginTop: 4 }}
            >
              <input
                className="modal-input"
                dir="ltr"
                value={liveUrlInput}
                onChange={(e) => setLiveUrlInput(e.target.value)}
                placeholder="https://web.rubika.ir/... (لینک تماس یا پخش زنده)"
                style={{ flex: 1 }}
              />
              <button className="call-mini-btn primary" type="submit">
                <ExternalLink size={14} /> باز کردن
              </button>
            </form>
          </div>

          {activeChat && (
            <div className="call-section">
              <div className="call-section-title">گفتگوی فعلی ({activeChat.title})</div>
              <button
                className="choice-chip active"
                style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', gap: 8, padding: '10px 12px' }}
                onClick={() => {
                  if (activeChat.category === 'group' || activeChat.category === 'channel') {
                    onStartVoiceChat(activeChat.id);
                    onClose();
                  } else {
                    void invoke<RubikaVoiceChatSession>('start_rubika_voice_chat', { chatId: activeChat.id })
                      .then(() => {
                        onStartVoiceChat(activeChat.id);
                        onClose();
                      })
                      .catch((err) => onToast(String(err)));
                  }
                }}
              >
                <Radio size={15} />
                <span>
                  {activeChat.category === 'group' || activeChat.category === 'channel'
                    ? 'شروع یا پیوستن به ویس‌چت زنده این گروه/کانال'
                    : 'شروع ویس‌چت / بررسی تماس در روبیکا'}
                </span>
              </button>
            </div>
          )}

          {groupOrChannels.length > 0 && (
            <div className="call-section">
              <div className="call-section-title">شروع ویس‌چت در گروه‌ها و کانال‌ها</div>
              <div className="call-list">
                {groupOrChannels.slice(0, 6).map((g) => (
                  <div key={g.id} className="call-row">
                    <div className="call-row-badge">
                      <Users size={15} />
                    </div>
                    <div className="call-row-meta">
                      <div className="call-row-title">{g.title}</div>
                      <div className="call-row-sub">{g.category === 'channel' ? 'کانال' : 'گروه'}</div>
                    </div>
                    <button
                      className="call-mini-btn primary"
                      onClick={() => {
                        onStartVoiceChat(g.id);
                        onClose();
                      }}
                    >
                      <Radio size={13} />
                      <span>ویس‌چت</span>
                    </button>
                  </div>
                ))}
              </div>
            </div>
          )}

          <div className="call-section">
            <div className="call-section-title">تماس‌ها و پخش‌های زنده در پیام‌ها</div>
            {logs.length === 0 ? (
              <div className="call-empty">
                {loading ? 'در حال بررسی گفتگوها...' : 'تماس یا پخش زنده‌ای در پیام‌های بارگذاری‌شده یافت نشد'}
              </div>
            ) : (
              <div className="call-list">
                {logs.map((item) => (
                  <div key={`${item.chat_id}-${item.id}`} className="call-row">
                    <div className={`call-row-badge ${item.missed ? '' : 'live'}`}>
                      <PhoneCall size={15} />
                    </div>
                    <div className="call-row-meta">
                      <div className="call-row-title">{item.title}</div>
                      <div className="call-row-sub">
                        {item.summary} • {item.time}
                      </div>
                    </div>
                    <button
                      className="call-mini-btn"
                      onClick={() => {
                        onOpenChat(item.chat_id);
                        onClose();
                      }}
                    >
                      <Phone size={13} />
                      <span>گفتگو</span>
                    </button>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
