import { useEffect, useMemo, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  ArrowDown,
  BadgeCheck,
  CheckCheck,
  Copy,
  Film,
  LayoutGrid,
  LogOut,
  MessageSquare,
  Moon,
  Paperclip,
  RefreshCw,
  Reply,
  Search,
  Send,
  Settings,
  ShieldCheck,
  Smile,
  Sun,
  X,
} from 'lucide-react';
import { LoginView } from './components/LoginView';
import { PrivacyDrawer } from './components/PrivacyDrawer';
import { SettingsModal } from './components/SettingsModal';
import appIcon from './assets/app-icon.png';
import type { ChatDialog, ChatMessage, PrivacySnapshot, StoredSession } from './types';

const FOLDERS = [
  { id: 'all', label: 'همه' },
  { id: 'private', label: 'شخصی' },
  { id: 'group', label: 'گروه‌ها' },
  { id: 'channel', label: 'کانال‌ها' },
  { id: 'bot', label: 'ربات‌ها' },
];

const QUICK_REACTIONS = ['💙', '🔥', '👍', '✨', '🛡️'];
const EMOJI_PALETTE = ['😀', '😂', '🥹', '😍', '🙏', '🔥', '👏', '💙', '✨', '🎉', '🛡️', '👍', '👌', '🤔'];

export function App() {
  const [session, setSession] = useState<StoredSession | null>(null);
  const [dialogs, setDialogs] = useState<ChatDialog[]>([]);
  const [activeId, setActiveId] = useState('');
  const [section, setSection] = useState<'messenger' | 'rubino' | 'vitrin'>('messenger');
  const [folder, setFolder] = useState('all');
  const [search, setSearch] = useState('');
  const [chatSearchOpen, setChatSearchOpen] = useState(false);
  const [chatSearchQuery, setChatSearchQuery] = useState('');
  const [draft, setDraft] = useState('');
  const [replyTo, setReplyTo] = useState<string | null>(null);
  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [privacy, setPrivacy] = useState<PrivacySnapshot | null>(null);
  const [showPrivacy, setShowPrivacy] = useState(false);
  const [showSettings, setShowSettings] = useState(false);
  const [showEmojis, setShowEmojis] = useState(false);
  const [showScrollBottom, setShowScrollBottom] = useState(false);
  const [toast, setToast] = useState('');
  const endRef = useRef<HTMLDivElement>(null);

  const showToast = (m: string) => {
    setToast(m);
    setTimeout(() => setToast(''), 2600);
  };

  const applyPrefs = (s: StoredSession) => {
    const t = s.theme === 'dark' ? 'dark' : 'light';
    setTheme(t);
    document.documentElement.setAttribute('data-theme', t);
    document.documentElement.style.setProperty('--rubika-primary', s.prefs?.accent_color || '#1e88e5');
    document.documentElement.style.setProperty('--rubika-deep', s.prefs?.accent_color || '#1565c0');
    document.documentElement.style.setProperty('--msg-font-size', `${s.prefs?.font_size || 14}px`);
    document.documentElement.style.setProperty('--bubble-radius', `${s.prefs?.bubble_radius || 16}px`);
  };

  useEffect(() => {
    (async () => {
      const [s, p] = await Promise.all([
        invoke<StoredSession>('get_session_info'),
        invoke<PrivacySnapshot>('get_privacy_snapshot'),
      ]);
      setSession(s);
      setPrivacy(p);
      applyPrefs(s);
      if (s.mode) {
        const list = await invoke<ChatDialog[]>('get_dialogs');
        setDialogs(list);
        if (list.length > 0) setActiveId(list[0].id);
      }
    })();
  }, []);

  const filteredDialogs = useMemo(() => {
    return dialogs.filter((d) => {
      if (folder !== 'all' && d.category !== folder) return false;
      if (search.trim()) {
        const q = search.trim().toLowerCase();
        return d.title.toLowerCase().includes(q) || d.last_message.toLowerCase().includes(q);
      }
      return true;
    });
  }, [dialogs, folder, search]);

  const activeChat = useMemo(
    () => dialogs.find((d) => d.id === activeId) ?? filteredDialogs[0] ?? null,
    [dialogs, activeId, filteredDialogs]
  );

  const visibleMessages = useMemo(() => {
    if (!activeChat) return [];
    if (!chatSearchQuery.trim()) return activeChat.messages;
    const q = chatSearchQuery.trim().toLowerCase();
    return activeChat.messages.filter((m) => m.text.toLowerCase().includes(q));
  }, [activeChat, chatSearchQuery]);

  useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: 'auto' });
  }, [activeChat?.id, activeChat?.messages.length]);

  const selectChat = async (id: string) => {
    setActiveId(id);
    setChatSearchOpen(false);
    setChatSearchQuery('');
    setDialogs((prev) => prev.map((x) => (x.id === id ? { ...x, unread: 0 } : x)));
    if (session?.mode === 'user') {
      try {
        const msgs = await invoke<ChatMessage[]>('get_chat_messages', { chatId: id });
        setDialogs((prev) => prev.map((x) => (x.id === id ? { ...x, messages: msgs } : x)));
      } catch (e) {
        showToast(String(e));
      }
    }
  };

  const toggleTheme = async () => {
    const next = theme === 'light' ? 'dark' : 'light';
    setTheme(next);
    document.documentElement.setAttribute('data-theme', next);
    await invoke('save_theme_pref', { theme: next });
    if (session) setSession({ ...session, theme: next });
  };

  const handleAuthenticated = async (displayName: string, mode: string, preloaded?: ChatDialog[]) => {
    const [s, p] = await Promise.all([
      invoke<StoredSession>('get_session_info'),
      invoke<PrivacySnapshot>('get_privacy_snapshot'),
    ]);
    const nextS = { ...s, display_name: displayName, mode };
    setSession(nextS);
    setPrivacy(p);
    applyPrefs(nextS);
    const list = preloaded ?? (await invoke<ChatDialog[]>('get_dialogs'));
    setDialogs(list);
    if (list.length > 0) setActiveId(list[0].id);
    showToast(`خوش آمدید، ${displayName}`);
  };

  const handleSend = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!activeChat || !draft.trim()) return;
    const text = draft.trim();
    setDraft('');
    setShowEmojis(false);
    const currentReply = replyTo;
    setReplyTo(null);
    try {
      const msg = await invoke<ChatMessage>('send_chat_message', {
        chatId: activeChat.id,
        text,
        replyTo: currentReply,
      });
      setDialogs((prev) =>
        prev.map((d) =>
          d.id === activeChat.id
            ? { ...d, last_message: msg.text, last_time: msg.time, messages: [...d.messages, msg] }
            : d
        )
      );
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleReaction = async (messageId: string, emoji: string) => {
    if (!activeChat) return;
    const next = await invoke<ChatDialog[]>('toggle_reaction', {
      chatId: activeChat.id,
      messageId,
      emoji,
    });
    setDialogs(next);
  };

  const handleRefresh = async () => {
    const list = await invoke<ChatDialog[]>('get_dialogs');
    setDialogs(list);
    const p = await invoke<PrivacySnapshot>('get_privacy_snapshot');
    setPrivacy(p);
    showToast('بروزرسانی گفتگوها انجام شد');
  };

  const handleLogout = async () => {
    await invoke('wipe_local_data');
    const s = await invoke<StoredSession>('get_session_info');
    setSession(s);
    setDialogs([]);
    setShowPrivacy(false);
    setShowSettings(false);
  };

  if (!session || !session.mode) {
    return <LoginView onAuthenticated={handleAuthenticated} />;
  }

  const wallpaperClass = `wallpaper-${session.prefs?.wallpaper || 'clean'}`;

  return (
    <div className={`rubika-app ${session.prefs?.compact_mode ? 'compact' : ''}`}>
      <aside className="sidebar">
        <div className="sidebar-top">
          <div className="brand-bar">
            <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
              <img src={appIcon} alt="Rubika" className="brand-mini-icon" style={{ background: 'transparent' }} />
              <div>
                <div style={{ fontWeight: 800, fontSize: '1rem' }}>روبیکا</div>
                <div style={{ fontSize: '0.68rem', color: 'var(--text-muted)' }}>
                  {session.display_name || 'نشست امن'}
                </div>
              </div>
            </div>
            <div style={{ display: 'flex', alignItems: 'center', gap: 3 }}>
              <button className="shield-chip" onClick={() => setShowPrivacy(true)} title="سپر حریم خصوصی">
                <ShieldCheck size={14} />
                <span>{privacy?.blocked_count ?? 0}</span>
              </button>
              <button className="icon-btn" onClick={() => setShowSettings(true)} title="تنظیمات و شخصی‌سازی">
                <Settings size={16} />
              </button>
              <button className="icon-btn" onClick={toggleTheme} title="تغییر پوسته">
                {theme === 'light' ? <Moon size={16} /> : <Sun size={16} />}
              </button>
              <button className="icon-btn" onClick={handleLogout} title="خروج">
                <LogOut size={16} />
              </button>
            </div>
          </div>

          <div className="search-box">
            <Search size={16} />
            <input
              placeholder="جستجو در روبیکا..."
              value={search}
              onChange={(e) => setSearch(e.target.value)}
            />
          </div>
        </div>

        <div className="rubika-mode-bar">
          <button className={`mode-pill ${section === 'messenger' ? 'active' : ''}`} onClick={() => setSection('messenger')}>
            <MessageSquare size={14} />
            <span>پیام‌رسان</span>
          </button>
          <button
            className={`mode-pill ${section === 'rubino' ? 'active' : ''}`}
            onClick={() => {
              setSection('rubino');
              showToast('روبینو بدون الگوریتم ردیابی تبلیغاتی');
            }}
          >
            <Film size={14} />
            <span>روبینو</span>
          </button>
          <button
            className={`mode-pill ${section === 'vitrin' ? 'active' : ''}`}
            onClick={() => {
              setSection('vitrin');
              showToast('سرویس‌های امن روبیکا');
            }}
          >
            <LayoutGrid size={14} />
            <span>ویترین</span>
          </button>
        </div>

        <div className="folder-tabs">
          {FOLDERS.map((f) => (
            <button
              key={f.id}
              className={`folder-pill ${folder === f.id ? 'active' : ''}`}
              onClick={() => setFolder(f.id)}
            >
              {f.label}
            </button>
          ))}
        </div>

        <div className="dialog-list">
          {filteredDialogs.map((d) => (
            <div
              key={d.id}
              className={`dialog-row ${activeChat?.id === d.id ? 'active' : ''}`}
              onClick={() => selectChat(d.id)}
            >
              <div className="avatar-circle" style={{ background: d.avatar_color }}>
                {d.avatar_initials}
                {d.online && <span className="online-dot" />}
              </div>
              <div style={{ flex: 1, minWidth: 0 }}>
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 6 }}>
                  <span style={{ fontWeight: 700, fontSize: '0.9rem', display: 'flex', alignItems: 'center', gap: 4, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                    {d.title}
                    {d.verified && <BadgeCheck size={14} color="var(--rubika-primary)" />}
                  </span>
                  <span style={{ fontSize: '0.7rem', color: 'var(--text-muted)' }}>{d.last_time}</span>
                </div>
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 8, marginTop: 4 }}>
                  <span style={{ fontSize: '0.78rem', color: 'var(--text-secondary)', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                    {d.last_message}
                  </span>
                  {d.unread > 0 && <span className="unread-badge">{d.unread}</span>}
                </div>
              </div>
            </div>
          ))}
        </div>
      </aside>

      <main className={`chat-stage ${wallpaperClass}`} style={{ position: 'relative' }}>
        {activeChat ? (
          <>
            <header className="chat-header">
              <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
                <div className="avatar-circle" style={{ width: 40, height: 40, borderRadius: 12, background: activeChat.avatar_color }}>
                  {activeChat.avatar_initials}
                </div>
                <div>
                  <div style={{ fontWeight: 800, fontSize: '0.96rem', display: 'flex', alignItems: 'center', gap: 6 }}>
                    <span>{activeChat.title}</span>
                    {activeChat.verified && <BadgeCheck size={15} color="var(--rubika-primary)" />}
                  </div>
                  <div style={{ fontSize: '0.75rem', color: 'var(--text-secondary)' }}>
                    <span className="live-dot" />
                    {activeChat.subtitle} • {privacy?.ghost_mode ? 'حالت روح فعال' : 'وضعیت عادی'}
                  </div>
                </div>
              </div>
              <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                <button className="icon-btn" onClick={() => setChatSearchOpen((v) => !v)} title="جستجو در گفتگو">
                  <Search size={17} />
                </button>
                <button className="icon-btn" onClick={handleRefresh} title="همگام‌سازی">
                  <RefreshCw size={17} />
                </button>
                <button className="shield-chip" onClick={() => setShowPrivacy(true)}>
                  <ShieldCheck size={14} />
                  <span>۰ تله‌متری</span>
                </button>
              </div>
            </header>

            {chatSearchOpen && (
              <div className="inchat-search-bar">
                <Search size={15} color="var(--text-muted)" />
                <input
                  placeholder="جستجو در پیام‌های این گفتگو..."
                  value={chatSearchQuery}
                  onChange={(e) => setChatSearchQuery(e.target.value)}
                  autoFocus
                />
                <button className="icon-btn" style={{ width: 28, height: 28 }} onClick={() => { setChatSearchOpen(false); setChatSearchQuery(''); }}>
                  <X size={15} />
                </button>
              </div>
            )}

            <div
              className="messages-scroll"
              onScroll={(e) => {
                const el = e.currentTarget;
                setShowScrollBottom(el.scrollHeight - el.scrollTop - el.clientHeight > 220);
              }}
            >
              {visibleMessages.map((m) => (
                <div key={m.id} className={`msg-row ${m.outgoing ? 'outgoing' : 'incoming'}`}>
                  <div className="msg-bubble">
                    {!m.outgoing && <div className="msg-sender">{m.sender}</div>}
                    {m.reply_to && <div className="msg-reply-box">{m.reply_to}</div>}
                    <div className="msg-text">{m.text}</div>
                    <div className="msg-footer">
                      <div style={{ display: 'flex', gap: 4, flexWrap: 'wrap' }}>
                        {m.reactions.map((r) => (
                          <button
                            key={r.emoji}
                            className={`reaction-chip ${r.me ? 'me' : ''}`}
                            onClick={() => handleReaction(m.id, r.emoji)}
                          >
                            <span>{r.emoji}</span>
                            <span>{r.count}</span>
                          </button>
                        ))}
                      </div>
                      <span style={{ fontSize: '0.68rem', color: 'var(--text-muted)', display: 'inline-flex', alignItems: 'center', gap: 3, marginRight: 'auto' }}>
                        {m.time}
                        {m.outgoing && <CheckCheck size={14} color="var(--rubika-primary)" />}
                      </span>
                    </div>
                  </div>
                  <div className="quick-react-bar">
                    {QUICK_REACTIONS.map((em) => (
                      <button key={em} className="quick-react-btn" onClick={() => handleReaction(m.id, em)}>
                        {em}
                      </button>
                    ))}
                    <button className="quick-react-btn" onClick={() => setReplyTo(m.text.slice(0, 60))}>
                      <Reply size={12} />
                    </button>
                    <button
                      className="quick-react-btn"
                      onClick={() => {
                        void navigator.clipboard.writeText(m.text);
                        showToast('متن پیام کپی شد');
                      }}
                    >
                      <Copy size={12} />
                    </button>
                  </div>
                </div>
              ))}
              <div ref={endRef} />
            </div>

            {showScrollBottom && (
              <button className="scroll-bottom-btn" onClick={() => endRef.current?.scrollIntoView({ behavior: 'smooth' })}>
                <ArrowDown size={18} />
              </button>
            )}

            <form className="composer-wrap" onSubmit={handleSend}>
              {showEmojis && (
                <div className="emoji-popover">
                  {EMOJI_PALETTE.map((em) => (
                    <button key={em} type="button" className="emoji-btn" onClick={() => setDraft((d) => d + em)}>
                      {em}
                    </button>
                  ))}
                </div>
              )}
              {replyTo && (
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', padding: '7px 12px', marginBottom: 8, borderRadius: 10, background: 'var(--rubika-soft)', fontSize: '0.78rem' }}>
                  <span>پاسخ به: {replyTo}</span>
                  <button type="button" className="icon-btn" style={{ width: 24, height: 24 }} onClick={() => setReplyTo(null)}>
                    <X size={14} />
                  </button>
                </div>
              )}
              <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
                <button type="button" className="icon-btn" onClick={() => showToast('ارسال امن فایل')}>
                  <Paperclip size={19} />
                </button>
                <button type="button" className="icon-btn" onClick={() => setShowEmojis((v) => !v)}>
                  <Smile size={19} />
                </button>
                <input
                  className="composer-input"
                  placeholder="پیام خود را بنویسید..."
                  value={draft}
                  onChange={(e) => setDraft(e.target.value)}
                />
                <button type="submit" className="send-fab">
                  <Send size={18} />
                </button>
              </div>
            </form>
          </>
        ) : (
          <div style={{ margin: 'auto', color: 'var(--text-secondary)' }}>یک گفتگو را انتخاب کنید</div>
        )}
      </main>

      {showPrivacy && privacy && (
        <PrivacyDrawer
          snapshot={privacy}
          onClose={() => setShowPrivacy(false)}
          onRefresh={setPrivacy}
          onWiped={handleLogout}
        />
      )}

      {showSettings && privacy && (
        <SettingsModal
          session={session}
          privacy={privacy}
          theme={theme}
          onClose={() => setShowSettings(false)}
          onToggleTheme={toggleTheme}
          onUpdateSession={(nextS) => {
            setSession(nextS);
            applyPrefs(nextS);
          }}
          onUpdatePrivacy={setPrivacy}
          onOpenPrivacyDrawer={() => setShowPrivacy(true)}
          onLogout={handleLogout}
        />
      )}

      {toast && <div className="toast-banner">{toast}</div>}
    </div>
  );
}

export default App;
