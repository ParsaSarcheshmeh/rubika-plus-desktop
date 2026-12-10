import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  ArrowDown,
  ArrowRight,
  BadgeCheck,
  BellOff,
  Bookmark,
  Check,
  CheckCheck,
  ChevronDown,
  ChevronUp,
  Clock,
  Download,
  Film,
  Forward,
  History,
  LayoutGrid,
  Menu,
  MessageSquare,
  Mic,
  MoreVertical,
  PanelRight,
  Paperclip,
  Pause,
  Pencil,
  Phone,
  Pin,
  Play,
  Radio,
  RefreshCw,
  Reply,
  Search,
  Send,
  ShieldCheck,
  Smile,
  Star,
  Trash2,
  UploadCloud,
  X,
  Zap,
} from 'lucide-react';
import { BookmarksDrawer } from './components/BookmarksDrawer';
import { EmptyStageArt } from './components/BrandArt';
import { ChatInfoPanel } from './components/ChatInfoPanel';
import { CommandPalette, type PaletteAction } from './components/CommandPalette';
import { ContextMenu, type ContextMenuState } from './components/ContextMenu';
import { DecoyScreen } from './components/DecoyScreen';
import { ForwardModal } from './components/ForwardModal';
import { LinkGuardModal } from './components/LinkGuardModal';
import { LivingWallpaper } from './components/LivingWallpaper';
import { LockScreen } from './components/LockScreen';
import { LoginView } from './components/LoginView';
import { MediaBubble } from './components/MediaBubble';
import { MobileBottomDock, type MobileTab } from './components/MobileBottomDock';
import { MobileSecuritySheet } from './components/MobileSecuritySheet';
import { NavDrawer } from './components/NavDrawer';
import { PeerAvatar, PeerBadges } from './components/PeerAvatar';
import { PrivacyDrawer } from './components/PrivacyDrawer';
import { RubikaCallsModal } from './components/RubikaCallsModal';
import { RubikaVoiceChatOverlay } from './components/RubikaVoiceChatOverlay';
import { SettingsModal } from './components/SettingsModal';
import { SnippetsModal } from './components/SnippetsModal';
import { TitleBar } from './components/TitleBar';
import {
  exportChatToMarkdown,
  loadBookmarks,
  loadChatNotes,
  loadFavoriteChats,
  loadPowerSettings,
  loadSnippets,
  loadVault,
  prepareUploadFile,
  reconcileChatVault,
  saveBookmarks,
  saveChatNotes,
  saveFavoriteChats,
  savePowerSettings,
  saveSnippets,
  saveVault,
  type BookmarkItem,
  type ChatVaultState,
  type ClientPowerSettings,
  type QuickSnippet,
  type ScheduledMessage,
} from './utils/clientFeatures';
import { applyRuntimeWindowIcon } from './utils/themeSkins';
import type { ChatDialog, ChatMessage, PrivacySnapshot, RubikaVoiceChatSession, StoredSession } from './types';

const APP_STORAGE_KEY = 'rubika';

const FOLDERS = [
  { id: 'all', label: 'همه' },
  { id: 'unread', label: 'خوانده‌نشده' },
  { id: 'fav', label: 'علاقه‌مندی' },
  { id: 'private', label: 'شخصی' },
  { id: 'group', label: 'گروه‌ها' },
  { id: 'channel', label: 'کانال‌ها' },
  { id: 'bot', label: 'ربات‌ها' },
];

const QUICK_REACTIONS = ['💙', '🔥', '👍', '😂', '👏', '✨', '🛡️'];
const EMOJI_GROUPS: { label: string; emojis: string[] }[] = [
  { label: 'محبوب', emojis: ['😀', '😂', '🥹', '😍', '🥰', '🙏', '🔥', '💙', '✨', '👏', '🎉', '🛡️'] },
  { label: 'احساس', emojis: ['🤔', '😎', '🥳', '🫡', '🤝', '👍', '👌', '💯', '🚀', '📌'] },
];

function highlightPart(segment: string, query: string, keyPrefix: string): ReactNode {
  if (!query.trim()) return segment;
  const q = query.trim();
  const lowerSeg = segment.toLowerCase();
  const lowerQ = q.toLowerCase();
  const out: ReactNode[] = [];
  let cursor = 0;
  let idx = lowerSeg.indexOf(lowerQ, cursor);
  while (idx !== -1) {
    if (idx > cursor) out.push(segment.slice(cursor, idx));
    out.push(
      <mark key={`${keyPrefix}-${idx}`} className="tg-search-hit">
        {segment.slice(idx, idx + q.length)}
      </mark>
    );
    cursor = idx + q.length;
    idx = lowerSeg.indexOf(lowerQ, cursor);
  }
  if (cursor < segment.length) out.push(segment.slice(cursor));
  return out.length > 0 ? out : segment;
}

function renderRichMessageText(
  text: string,
  query: string,
  onOpenLink: (url: string) => void
): ReactNode {
  const urlRx = /(https?:\/\/[^\s]+)/gi;
  return text.split(urlRx).map((part, i) => {
    if (/^https?:\/\//i.test(part)) {
      return (
        <a
          key={`url-${i}`}
          href={part}
          className="tg-msg-link"
          onClick={(e) => {
            e.preventDefault();
            e.stopPropagation();
            onOpenLink(part);
          }}
          onDoubleClick={(e) => e.stopPropagation()}
        >
          {highlightPart(part, query, `u${i}`)}
        </a>
      );
    }
    return <span key={`txt-${i}`}>{highlightPart(part, query, `t${i}`)}</span>;
  });
}

function playSubtlePop() {
  try {
    const ctx = new AudioContext();
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = 'sine';
    osc.frequency.setValueAtTime(520, ctx.currentTime);
    osc.frequency.exponentialRampToValueAtTime(780, ctx.currentTime + 0.055);
    gain.gain.setValueAtTime(0.035, ctx.currentTime);
    gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.07);
    osc.connect(gain);
    gain.connect(ctx.destination);
    osc.start();
    osc.stop(ctx.currentTime + 0.075);
  } catch {
    // AudioContext optional
  }
}

export function App() {
  const [session, setSession] = useState<StoredSession | null>(null);
  const [dialogs, setDialogs] = useState<ChatDialog[]>([]);
  const [activeId, setActiveId] = useState('');
  const [section, setSection] = useState<'messenger' | 'rubino' | 'vitrin'>('messenger');
  const [folder, setFolder] = useState('all');
  const [search, setSearch] = useState('');
  const [chatSearchOpen, setChatSearchOpen] = useState(false);
  const [chatSearchQuery, setChatSearchQuery] = useState('');
  const [searchHitIndex, setSearchHitIndex] = useState(0);

  const [drafts, setDrafts] = useState<Record<string, string>>({});
  const [replyToMsg, setReplyToMsg] = useState<ChatMessage | null>(null);
  const [editingMsg, setEditingMsg] = useState<ChatMessage | null>(null);
  const [editedIds, setEditedIds] = useState<Record<string, boolean>>({});
  const [newMsgIds, setNewMsgIds] = useState<Record<string, boolean>>({});
  const [isRecording, setIsRecording] = useState(false);
  const [recordSecs, setRecordSecs] = useState(0);
  const [playingVoiceId, setPlayingVoiceId] = useState<string | null>(null);

  const [mutedChats, setMutedChats] = useState<Record<string, boolean>>({});
  const [pinnedMsgByChat, setPinnedMsgByChat] = useState<Record<string, string>>({});
  const [flashedMsgId, setFlashedMsgId] = useState<string | null>(null);

  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [privacy, setPrivacy] = useState<PrivacySnapshot | null>(null);
  const [showNavDrawer, setShowNavDrawer] = useState(false);
  const [showInfoPanel, setShowInfoPanel] = useState(false);
  const [showPrivacy, setShowPrivacy] = useState(false);
  const [showSettings, setShowSettings] = useState(false);
  const [showEmojis, setShowEmojis] = useState(false);
  const [forwardMsg, setForwardMsg] = useState<ChatMessage | null>(null);
  const [contextMenu, setContextMenu] = useState<ContextMenuState>(null);
  const [loadingChat, setLoadingChat] = useState(false);
  const [loadingMore, setLoadingMore] = useState(false);
  const [hasMoreByChat, setHasMoreByChat] = useState<Record<string, boolean>>({});
  const loadingMoreRef = useRef(false);
  const [showScrollBottom, setShowScrollBottom] = useState(false);
  const [unreadWhileUp, setUnreadWhileUp] = useState(0);
  const [isDragOver, setIsDragOver] = useState(false);
  const [locked, setLocked] = useState(false);
  const [pendingUrl, setPendingUrl] = useState<string | null>(null);
  const [lightbox, setLightbox] = useState<{ src: string; name: string } | null>(null);
  const [showCallsModal, setShowCallsModal] = useState(false);
  const [activeVc, setActiveVc] = useState<RubikaVoiceChatSession | null>(null);
  const [toast, setToast] = useState('');

  // Client-side Power & Privacy Superpowers
  const [power, setPower] = useState<ClientPowerSettings>(() => loadPowerSettings(APP_STORAGE_KEY));
  const [bookmarks, setBookmarks] = useState<BookmarkItem[]>(() => loadBookmarks(APP_STORAGE_KEY));
  const [chatNotes, setChatNotes] = useState<Record<string, string>>(() => loadChatNotes(APP_STORAGE_KEY));
  const [snippets, setSnippets] = useState<QuickSnippet[]>(() => loadSnippets(APP_STORAGE_KEY));
  const [favoriteChats, setFavoriteChats] = useState<Record<string, boolean>>(() => loadFavoriteChats(APP_STORAGE_KEY));
  const [vault, setVault] = useState<Record<string, ChatVaultState>>(() => loadVault(APP_STORAGE_KEY));
  const [scheduledQueue, setScheduledQueue] = useState<ScheduledMessage[]>([]);
  const [showScheduleMenu, setShowScheduleMenu] = useState(false);
  const [mediaFilter, setMediaFilter] = useState<'all' | 'photo' | 'audio' | 'file' | 'link'>('all');
  const [cmdOpen, setCmdOpen] = useState(false);
  const [bookmarksOpen, setBookmarksOpen] = useState(false);
  const [snippetsOpen, setSnippetsOpen] = useState(false);
  const [decoyOpen, setDecoyOpen] = useState(false);
  const [openEditHistoryId, setOpenEditHistoryId] = useState<string | null>(null);
  const [, setClockTick] = useState(0);

  // Mobile App Mode, Master-Detail Slide, Gestures & Screen-Capture Protection
  const [isNativeMobile, setIsNativeMobile] = useState(false);
  const [isNarrowViewport, setIsNarrowViewport] = useState(
    () => typeof window !== 'undefined' && window.innerWidth <= 760,
  );
  const [mobilePreview, setMobilePreview] = useState(false);
  const [mobileInChat, setMobileInChat] = useState(false);
  const [mobileTab, setMobileTab] = useState<MobileTab>('chats');
  const [mobileSecOpen, setMobileSecOpen] = useState(false);
  const [screenProtected, setScreenProtected] = useState(false);
  const touchStartRef = useRef<{ x: number; y: number } | null>(null);
  const msgSwipeRef = useRef<{ x: number; y: number; msg: ChatMessage } | null>(null);

  const isMobileLayout = isNativeMobile || isNarrowViewport || mobilePreview;

  useEffect(() => {
    document.documentElement.setAttribute('data-brand', APP_STORAGE_KEY);
    document.documentElement.setAttribute('data-skin', power.themeSkin || 'liquid_glass');
  }, [power.themeSkin]);

  useEffect(() => {
    void applyRuntimeWindowIcon(APP_STORAGE_KEY, power.appIcon || 'jewel');
  }, [power.appIcon]);

  useEffect(() => {
    void invoke<string>('get_platform_info')
      .then((plat) => {
        if (plat === 'android' || plat === 'ios') setIsNativeMobile(true);
      })
      .catch(() => {});
    const onResize = () => setIsNarrowViewport(window.innerWidth <= 760);
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  }, []);

  const toggleScreenProtection = useCallback(async () => {
    const next = !screenProtected;
    try {
      await invoke<boolean>('set_content_protection', { enabled: next });
      setScreenProtected(next);
      setToast(next ? 'محافظت ضد اسکرین‌شات فعال شد 🛡️' : 'محافظت ضد اسکرین‌شات خاموش شد');
    } catch (err) {
      setToast(String(err));
    }
  }, [screenProtected]);

  const updatePower = useCallback((next: ClientPowerSettings) => {
    setPower(next);
    savePowerSettings(APP_STORAGE_KEY, next);
  }, []);

  const updateSnippets = useCallback((next: QuickSnippet[]) => {
    setSnippets(next);
    saveSnippets(APP_STORAGE_KEY, next);
  }, []);

  const updateChatNote = useCallback((chatId: string, note: string) => {
    setChatNotes((prev) => {
      const next = { ...prev, [chatId]: note };
      saveChatNotes(APP_STORAGE_KEY, next);
      return next;
    });
  }, []);

  const toggleFavoriteChat = useCallback((dialog: ChatDialog) => {
    setFavoriteChats((prev) => {
      const next = { ...prev, [dialog.id]: !prev[dialog.id] };
      saveFavoriteChats(APP_STORAGE_KEY, next);
      return next;
    });
  }, []);

  const toggleBookmarkMessage = useCallback((chat: ChatDialog, msg: ChatMessage) => {
    setBookmarks((prev) => {
      const exists = prev.some((b) => b.chatId === chat.id && b.messageId === msg.id);
      const next = exists
        ? prev.filter((b) => !(b.chatId === chat.id && b.messageId === msg.id))
        : [
            {
              id: `${chat.id}:${msg.id}`,
              chatId: chat.id,
              chatTitle: chat.title,
              messageId: msg.id,
              sender: msg.sender,
              text: msg.text || msg.media?.file_name || 'پیام رسانه‌ای',
              time: msg.time,
              savedAt: new Date().toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' }),
            },
            ...prev,
          ];
      saveBookmarks(APP_STORAGE_KEY, next);
      return next;
    });
  }, []);

  const syncVaultForChat = useCallback(
    (chatId: string, msgs: ChatMessage[]) => {
      if (!power.antiDeleteEnabled || !chatId || msgs.length === 0) return;
      setVault((prev) => {
        const { nextVault, newlyDeleted, newlyEdited } = reconcileChatVault(prev, chatId, msgs);
        if (nextVault !== prev) {
          saveVault(APP_STORAGE_KEY, nextVault);
          if (newlyDeleted > 0) setToast(`آرشیو ضدحذف: ${newlyDeleted} پیام حذف‌شده حفظ شد 🛡️`);
          else if (newlyEdited > 0) setToast('آرشیو ضدحذف: نسخه قبلی پیام ویرایش‌شده ثبت شد');
        }
        return nextVault;
      });
    },
    [power.antiDeleteEnabled],
  );

  const scrollBoxRef = useRef<HTMLDivElement>(null);
  const messagesColRef = useRef<HTMLDivElement>(null);
  const isAtBottomRef = useRef<boolean>(true);
  const forceBottomUntilRef = useRef<number>(Date.now() + 1800);
  const composerRef = useRef<HTMLTextAreaElement>(null);
  const searchInputRef = useRef<HTMLInputElement>(null);
  const chatSearchInputRef = useRef<HTMLInputElement>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);
  const activeIdRef = useRef('');
  const syncInFlightRef = useRef(false);

  activeIdRef.current = activeId;

  const snapToBottom = useCallback((smooth = false) => {
    const box = scrollBoxRef.current;
    if (!box) return;
    if (smooth) box.scrollTo({ top: box.scrollHeight, behavior: 'smooth' });
    else box.scrollTop = box.scrollHeight;
  }, []);

  const lockBottomWindow = useCallback(
    (ms = 1600) => {
      isAtBottomRef.current = true;
      forceBottomUntilRef.current = Date.now() + ms;
      setShowScrollBottom(false);
      setUnreadWhileUp(0);
      snapToBottom(false);
    },
    [snapToBottom]
  );

  const showToast = useCallback((m: string) => {
    setToast(m);
    setTimeout(() => setToast(''), 2600);
  }, []);

  const applyPrefs = (s: StoredSession) => {
    const t = s.theme === 'dark' ? 'dark' : 'light';
    setTheme(t);
    document.documentElement.setAttribute('data-theme', t);
    document.documentElement.setAttribute('data-bubble-theme', s.prefs?.bubble_theme || 'brand');
    document.documentElement.setAttribute('data-font', s.prefs?.font_family || 'vazirmatn');
    const accent = s.prefs?.accent_color || '#1e88e5';
    document.documentElement.style.setProperty('--tg-accent', accent);
    document.documentElement.style.setProperty('--rubika-primary', accent);
    document.documentElement.style.setProperty('--rubika-deep', accent);
    document.documentElement.style.setProperty('--msg-font-size', `${s.prefs?.font_size || 14}px`);
    document.documentElement.style.setProperty('--bubble-radius', `${s.prefs?.bubble_radius || 16}px`);
    document.documentElement.style.setProperty('--wp-opacity', String((s.prefs?.wallpaper_opacity ?? 7) / 100));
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
      if (s.has_pin) setLocked(true);
      if (s.mode) {
        try {
          const list = await invoke<ChatDialog[]>('get_dialogs');
          setDialogs(list);
          if (list.length > 0) {
            setActiveId(list[0].id);
            isAtBottomRef.current = true;
            forceBottomUntilRef.current = Date.now() + 2000;
            if (s.mode === 'user') {
              setLoadingChat(true);
              try {
                const msgs = await invoke<ChatMessage[]>('get_chat_messages', { chatId: list[0].id });
                setDialogs((prev) => prev.map((x) => (x.id === list[0].id ? { ...x, messages: msgs } : x)));
              } catch (e) {
                showToast(String(e));
              } finally {
                setLoadingChat(false);
                setTimeout(() => snapToBottom(false), 20);
              }
            }
          }
        } catch (e) {
          showToast(String(e));
        }
      }
    })();
  }, []);

  useEffect(() => {
    if (!session?.has_pin || !session.prefs?.auto_lock_mins || session.prefs.auto_lock_mins <= 0 || locked) return;
    let timer = setTimeout(() => setLocked(true), session.prefs.auto_lock_mins * 60_000);
    const reset = () => {
      clearTimeout(timer);
      timer = setTimeout(() => setLocked(true), session.prefs.auto_lock_mins * 60_000);
    };
    window.addEventListener('mousemove', reset);
    window.addEventListener('keydown', reset);
    window.addEventListener('mousedown', reset);
    return () => {
      clearTimeout(timer);
      window.removeEventListener('mousemove', reset);
      window.removeEventListener('keydown', reset);
      window.removeEventListener('mousedown', reset);
    };
  }, [session?.has_pin, session?.prefs?.auto_lock_mins, locked]);

  useEffect(() => {
    if (!isRecording) {
      setRecordSecs(0);
      return;
    }
    const timer = setInterval(() => setRecordSecs((s) => s + 1), 1000);
    return () => clearInterval(timer);
  }, [isRecording]);

  // Background silent auto-sync for Rubika live user sessions
  useEffect(() => {
    if (session?.mode !== 'user') return;
    const syncOnce = async () => {
      if (document.visibilityState !== 'visible' || syncInFlightRef.current) return;
      syncInFlightRef.current = true;
      try {
        const list = await invoke<ChatDialog[]>('get_dialogs');
        const curId = activeIdRef.current;
        let freshMsgs: ChatMessage[] | null = null;
        if (curId) {
          freshMsgs = await invoke<ChatMessage[]>('get_chat_messages', { chatId: curId });
        }
        setDialogs(
          list.map((d) => {
            if (d.id === curId && freshMsgs) {
              return { ...d, messages: freshMsgs, unread: 0 };
            }
            return d;
          })
        );
      } catch {
        // Silent background sync error; manual refresh shows toasts
      } finally {
        syncInFlightRef.current = false;
      }
    };
    const timer = setInterval(() => void syncOnce(), 8000);
    return () => clearInterval(timer);
  }, [session?.mode]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.altKey && e.key.toLowerCase() === 'x') {
        e.preventDefault();
        setDecoyOpen((v) => !v);
        return;
      }
      if (e.altKey && e.key.toLowerCase() === 's') {
        e.preventDefault();
        updatePower({ ...power, streamerMode: !power.streamerMode });
        showToast(!power.streamerMode ? 'حالت استریمر فعال شد 🎭' : 'حالت استریمر غیرفعال شد');
        return;
      }
      if (e.key === 'Escape') {
        if (decoyOpen) return setDecoyOpen(false);
        if (cmdOpen) return setCmdOpen(false);
        if (bookmarksOpen) return setBookmarksOpen(false);
        if (snippetsOpen) return setSnippetsOpen(false);
        if (showScheduleMenu) return setShowScheduleMenu(false);
        if (lightbox) return setLightbox(null);
        if (contextMenu) return setContextMenu(null);
        if (pendingUrl) return setPendingUrl(null);
        if (forwardMsg) return setForwardMsg(null);
        if (showSettings) return setShowSettings(false);
        if (showPrivacy) return setShowPrivacy(false);
        if (showInfoPanel) return setShowInfoPanel(false);
        if (showNavDrawer) return setShowNavDrawer(false);
        if (showEmojis) return setShowEmojis(false);
        if (chatSearchOpen) {
          setChatSearchOpen(false);
          setChatSearchQuery('');
          setMediaFilter('all');
          return;
        }
        if (editingMsg) return setEditingMsg(null);
        if (replyToMsg) return setReplyToMsg(null);
      }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f' && activeIdRef.current) {
        e.preventDefault();
        setChatSearchOpen(true);
        setTimeout(() => chatSearchInputRef.current?.focus(), 20);
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setCmdOpen((v) => !v);
      } else if (e.altKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
        const list = sortedFilteredDialogsRef.current;
        if (list.length > 0) {
          e.preventDefault();
          const curIdx = list.findIndex((d) => d.id === activeIdRef.current);
          const step = e.key === 'ArrowDown' ? 1 : -1;
          const nextIdx = curIdx < 0 ? 0 : (curIdx + step + list.length) % list.length;
          void selectChatRef.current(list[nextIdx].id);
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [
    decoyOpen,
    cmdOpen,
    bookmarksOpen,
    snippetsOpen,
    showScheduleMenu,
    power,
    updatePower,
    showToast,
    lightbox,
    contextMenu,
    pendingUrl,
    forwardMsg,
    showSettings,
    showPrivacy,
    showInfoPanel,
    showNavDrawer,
    showEmojis,
    chatSearchOpen,
    editingMsg,
    replyToMsg,
  ]);

  const unreadByFolder = useMemo(() => {
    const map: Record<string, number> = { all: 0, unread: 0, fav: 0, private: 0, group: 0, channel: 0, bot: 0 };
    for (const d of dialogs) {
      if (d.unread > 0) {
        map.all += d.unread;
        map.unread += d.unread;
        if (favoriteChats[d.id]) map.fav += d.unread;
        if (d.category in map) map[d.category] += d.unread;
      }
    }
    return map;
  }, [dialogs, favoriteChats]);

  const sortedFilteredDialogs = useMemo(() => {
    const filtered = dialogs.filter((d) => {
      if (folder === 'unread' && d.unread <= 0) return false;
      else if (folder === 'fav' && !favoriteChats[d.id]) return false;
      else if (folder !== 'all' && folder !== 'unread' && folder !== 'fav' && d.category !== folder) return false;
      if (search.trim()) {
        const q = search.trim().toLowerCase();
        return d.title.toLowerCase().includes(q) || d.last_message.toLowerCase().includes(q);
      }
      return true;
    });
    return [...filtered].sort((a, b) => {
      const favDiff = Number(Boolean(favoriteChats[b.id])) - Number(Boolean(favoriteChats[a.id]));
      if (favDiff !== 0) return favDiff;
      return Number(Boolean(b.pinned)) - Number(Boolean(a.pinned));
    });
  }, [dialogs, folder, search, favoriteChats]);

  const activeChat = useMemo(
    () => dialogs.find((d) => d.id === activeId) ?? sortedFilteredDialogs[0] ?? null,
    [dialogs, activeId, sortedFilteredDialogs]
  );
  const sortedFilteredDialogsRef = useRef<ChatDialog[]>([]);
  sortedFilteredDialogsRef.current = sortedFilteredDialogs;
  const selectChatRef = useRef<(id: string) => Promise<void> | void>(() => {});

  const draft = activeChat ? drafts[activeChat.id] ?? '' : '';

  const setCurrentDraft = (val: string) => {
    if (!activeChat) return;
    setDrafts((prev) => ({ ...prev, [activeChat.id]: val }));
    if (composerRef.current) {
      composerRef.current.style.height = 'auto';
      composerRef.current.style.height = `${Math.min(130, composerRef.current.scrollHeight)}px`;
    }
  };

  const messages = activeChat?.messages ?? [];

  useEffect(() => {
    if (activeChat?.id && activeChat.messages.length > 0) {
      syncVaultForChat(activeChat.id, activeChat.messages);
    }
  }, [activeChat?.id, activeChat?.messages, syncVaultForChat]);

  const visibleMessages = useMemo(() => {
    if (mediaFilter === 'all') return messages;
    return messages.filter((m) => {
      if (mediaFilter === 'photo') return Boolean(m.media && ['photo', 'gif', 'sticker', 'video'].includes(m.media.kind));
      if (mediaFilter === 'audio') return Boolean(m.is_voice || (m.media && ['voice', 'audio'].includes(m.media.kind)));
      if (mediaFilter === 'file') return Boolean(m.media && !['photo', 'gif', 'sticker', 'video', 'voice', 'audio'].includes(m.media.kind));
      if (mediaFilter === 'link') return /https?:\/\/[^\s]+/i.test(m.text);
      return true;
    });
  }, [messages, mediaFilter]);

  const snippetSuggestions = useMemo(() => {
    if (!draft.startsWith('/')) return [];
    const q = draft.slice(1).trim().toLowerCase();
    return snippets
      .filter((s) => !q || s.trigger.toLowerCase().includes(q) || s.title.toLowerCase().includes(q))
      .slice(0, 6);
  }, [draft, snippets]);

  const sendDirectTextToChat = useCallback(
    async (targetChatId: string, text: string) => {
      const msg = await invoke<ChatMessage>('send_chat_message', {
        chatId: targetChatId,
        text,
        replyTo: null,
      });
      setNewMsgIds((prev) => ({ ...prev, [msg.id]: true }));
      if (session?.prefs?.sound_enabled) playSubtlePop();
      setDialogs((prev) =>
        prev.map((d) =>
          d.id === targetChatId
            ? { ...d, last_message: msg.text, last_time: msg.time, messages: [...d.messages, msg] }
            : d,
        ),
      );
    },
    [session?.prefs?.sound_enabled],
  );

  useEffect(() => {
    if (scheduledQueue.length === 0) return;
    const interval = setInterval(() => {
      const now = Date.now();
      setClockTick((t) => t + 1);
      setScheduledQueue((prev) => {
        const due = prev.filter((item) => item.sendAt <= now);
        if (due.length === 0) return prev;
        for (const item of due) {
          void sendDirectTextToChat(item.chatId, item.text)
            .then(() => showToast(`پیام زمان‌بندی‌شده به ${item.chatTitle} ارسال شد ⏰`))
            .catch((err) => showToast(String(err)));
        }
        return prev.filter((item) => item.sendAt > now);
      });
    }, 1000);
    return () => clearInterval(interval);
  }, [scheduledQueue.length, sendDirectTextToChat, showToast]);

  const scheduleCurrentDraft = (delayMins: number) => {
    if (!activeChat) return;
    const trimmed = draft.trim();
    if (!trimmed) return;
    setScheduledQueue((prev) => [
      ...prev,
      {
        id: `sched-${Date.now()}`,
        chatId: activeChat.id,
        chatTitle: activeChat.title,
        text: trimmed,
        sendAt: Date.now() + delayMins * 60_000,
      },
    ]);
    setCurrentDraft('');
    setShowScheduleMenu(false);
    showToast(`پیام برای ${delayMins} دقیقه دیگر زمان‌بندی شد ⏰`);
  };

  const searchMatches = useMemo(() => {
    const q = chatSearchQuery.trim().toLowerCase();
    if (!q) return [];
    return visibleMessages.filter((m) => m.text.toLowerCase().includes(q)).map((m) => m.id);
  }, [visibleMessages, chatSearchQuery]);

  const pinnedMessage = useMemo(() => {
    if (!activeChat || messages.length === 0) return null;
    const customId = pinnedMsgByChat[activeChat.id];
    if (customId === '__NONE__') return null;
    if (customId) return messages.find((m) => m.id === customId) ?? null;
    return activeChat.category === 'channel' || activeChat.category === 'group' ? messages[0] : null;
  }, [activeChat, messages, pinnedMsgByChat]);

  const jumpToMessage = useCallback((msgId: string) => {
    const el = document.getElementById(`msg-${msgId}`);
    if (el) {
      el.scrollIntoView({ behavior: 'smooth', block: 'center' });
      setFlashedMsgId(msgId);
      setTimeout(() => setFlashedMsgId((prev) => (prev === msgId ? null : prev)), 1300);
    }
  }, []);

  useEffect(() => {
    if (searchMatches.length > 0) {
      const lastIdx = searchMatches.length - 1;
      setSearchHitIndex(lastIdx);
      jumpToMessage(searchMatches[lastIdx]);
    } else {
      setSearchHitIndex(0);
    }
  }, [searchMatches, jumpToMessage]);

  useLayoutEffect(() => {
    if (!activeChat?.id || section !== 'messenger') return;
    if (isAtBottomRef.current || Date.now() < forceBottomUntilRef.current) {
      snapToBottom(false);
      const raf = requestAnimationFrame(() => {
        if (isAtBottomRef.current || Date.now() < forceBottomUntilRef.current) snapToBottom(false);
      });
      return () => cancelAnimationFrame(raf);
    }
  }, [activeChat?.id, loadingChat, messages.length, section, snapToBottom]);

  useEffect(() => {
    const col = messagesColRef.current;
    if (!col || typeof ResizeObserver === 'undefined') return;
    const ro = new ResizeObserver(() => {
      if (isAtBottomRef.current || Date.now() < forceBottomUntilRef.current) snapToBottom(false);
    });
    ro.observe(col);
    return () => ro.disconnect();
  }, [activeChat?.id, section, snapToBottom]);

  const selectChat = async (id: string, modeOverride?: string) => {
    setSection('messenger');
    setActiveId(id);
    setMobileInChat(true);
    setMobileTab('chats');
    setChatSearchOpen(false);
    setChatSearchQuery('');
    setReplyToMsg(null);
    setEditingMsg(null);
    setShowEmojis(false);
    setIsRecording(false);
    lockBottomWindow(2000);
    setDialogs((prev) => prev.map((x) => (x.id === id ? { ...x, unread: 0 } : x)));
    const effectiveMode = modeOverride ?? session?.mode;
    if (effectiveMode === 'user') {
      setLoadingChat(true);
      try {
        const msgs = await invoke<ChatMessage[]>('get_chat_messages', { chatId: id });
        setDialogs((prev) => prev.map((x) => (x.id === id ? { ...x, messages: msgs } : x)));
      } catch (e) {
        showToast(String(e));
      } finally {
        setLoadingChat(false);
        setTimeout(() => {
          if (isAtBottomRef.current || Date.now() < forceBottomUntilRef.current) snapToBottom(false);
        }, 20);
      }
    }
    setTimeout(() => composerRef.current?.focus(), 60);
  };
  selectChatRef.current = selectChat;

  const handleLoadMore = async () => {
    if (!activeChat || session?.mode !== 'user' || loadingMoreRef.current) return;
    if (hasMoreByChat[activeChat.id] === false || activeChat.messages.length === 0) return;
    loadingMoreRef.current = true;
    setLoadingMore(true);
    const targetId = activeChat.id;
    const prevLen = activeChat.messages.length;
    const box = scrollBoxRef.current;
    const prevHeight = box?.scrollHeight ?? 0;
    const prevTop = box?.scrollTop ?? 0;
    isAtBottomRef.current = false;
    forceBottomUntilRef.current = 0;
    try {
      const nextMsgs = await invoke<ChatMessage[]>('load_more_messages', { chatId: targetId });
      if (nextMsgs.length <= prevLen) {
        setHasMoreByChat((prev) => ({ ...prev, [targetId]: false }));
      }
      setDialogs((prev) => prev.map((d) => (d.id === targetId ? { ...d, messages: nextMsgs } : d)));
      requestAnimationFrame(() => {
        const b = scrollBoxRef.current;
        if (b) {
          b.scrollTop = prevTop + (b.scrollHeight - prevHeight);
        }
      });
    } catch (e) {
      showToast(String(e));
    } finally {
      loadingMoreRef.current = false;
      setLoadingMore(false);
    }
  };

  const openSavedMessages = () => {
    const saved = dialogs.find((d) => d.id === 'saved' || d.title.includes('ذخیره'));
    if (saved) void selectChat(saved.id);
    else if (dialogs.length > 0) void selectChat(dialogs[0].id);
  };

  const toggleTheme = async () => {
    const next = theme === 'light' ? 'dark' : 'light';
    setTheme(next);
    document.documentElement.setAttribute('data-theme', next);
    try {
      await invoke('save_theme_pref', { theme: next });
      if (session) setSession({ ...session, theme: next });
    } catch (err) {
      showToast(String(err));
    }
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
    try {
      const list = preloaded ?? (await invoke<ChatDialog[]>('get_dialogs'));
      setDialogs(list);
      if (list.length > 0) await selectChat(list[0].id, nextS.mode);
    } catch (e) {
      showToast(String(e));
    }
    showToast(`خوش آمدید، ${displayName}`);
  };

  const submitMessage = async () => {
    if (!activeChat) return;
    const trimmed = draft.trim();
    if (!trimmed) return;

    if (editingMsg) {
      try {
        const nextDialogs = await invoke<ChatDialog[]>('edit_chat_message', {
          chatId: activeChat.id,
          messageId: editingMsg.id,
          newText: trimmed,
        });
        setDialogs(nextDialogs);
        setEditedIds((prev) => ({ ...prev, [editingMsg.id]: true }));
        setEditingMsg(null);
        setCurrentDraft('');
        showToast('پیام ویرایش شد');
      } catch (err) {
        showToast(String(err));
      }
      return;
    }

    const targetChatId = activeChat.id;
    const tempId = `tmp-${Date.now()}`;
    const replySnippet = replyToMsg ? `${replyToMsg.sender}: ${replyToMsg.text.slice(0, 56)}` : null;
    const nowTime = new Date().toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });

    const optimisticMsg: ChatMessage = {
      id: tempId,
      sender: 'شما',
      text: trimmed,
      time: nowTime,
      outgoing: true,
      status: 'sending',
      reply_to: replySnippet,
      reactions: [],
    };

    setCurrentDraft('');
    if (composerRef.current) composerRef.current.style.height = 'auto';
    setShowEmojis(false);
    setReplyToMsg(null);
    setNewMsgIds((prev) => ({ ...prev, [tempId]: true }));
    if (session?.prefs?.sound_enabled) playSubtlePop();
    lockBottomWindow(1200);

    setDialogs((prev) =>
      prev.map((d) =>
        d.id === targetChatId
          ? { ...d, last_message: trimmed, last_time: nowTime, messages: [...d.messages, optimisticMsg] }
          : d
      )
    );

    try {
      const msg = await invoke<ChatMessage>('send_chat_message', {
        chatId: targetChatId,
        text: trimmed,
        replyTo: replySnippet,
      });
      setDialogs((prev) =>
        prev.map((d) =>
          d.id === targetChatId
            ? { ...d, last_message: msg.text, last_time: msg.time, messages: d.messages.map((m) => (m.id === tempId ? msg : m)) }
            : d
        )
      );
      setPrivacy(await invoke<PrivacySnapshot>('get_privacy_snapshot'));
    } catch (err) {
      setDialogs((prev) =>
        prev.map((d) =>
          d.id === targetChatId ? { ...d, messages: d.messages.filter((m) => m.id !== tempId) } : d
        )
      );
      setDrafts((prev) => ({ ...prev, [targetChatId]: trimmed }));
      showToast(String(err));
    }
  };

  const handleSendVoiceNote = async () => {
    if (!activeChat) return;
    const dur = Math.max(1, recordSecs);
    setIsRecording(false);
    const label = `🎤 پیام صوتی (${Math.floor(dur / 60)}:${String(dur % 60).padStart(2, '0')})`;
    lockBottomWindow(1200);
    try {
      const msg = await invoke<ChatMessage>('send_chat_message', {
        chatId: activeChat.id,
        text: label,
        replyTo: null,
      });
      setNewMsgIds((prev) => ({ ...prev, [msg.id]: true }));
      if (session?.prefs?.sound_enabled) playSubtlePop();
      setDialogs((prev) =>
        prev.map((d) =>
          d.id === activeChat.id
            ? { ...d, last_message: label, last_time: msg.time, messages: [...d.messages, msg] }
            : d
        )
      );
    } catch (err) {
      showToast(String(err));
    }
  };

  const uploadLocalFile = (file: File) => {
    if (!activeChat) return;
    if (file.size > 20 * 1024 * 1024) {
      showToast('حداکثر حجم فایل ارسالی ۲۰ مگابایت است');
      return;
    }
    const targetChatId = activeChat.id;
    const caption = draft.trim();
    void (async () => {
      try {
        const prepared = await prepareUploadFile(file, power.stripExif);
        if (prepared.stripped) {
          updatePower({ ...power, exifStrippedCount: power.exifStrippedCount + 1 });
          showToast(`متادیتا و EXIF تصویر پاک‌سازی شد 🛡️ در حال ارسال ${file.name}...`);
        } else {
          showToast(`در حال ارسال ${file.name}...`);
        }
        lockBottomWindow(1500);
        const msg = await invoke<ChatMessage>('send_rubika_file', {
          chatId: targetChatId,
          fileName: file.name,
          mimeType: prepared.mimeType,
          base64Data: prepared.base64Data,
          caption,
        });
        setCurrentDraft('');
        setNewMsgIds((prev) => ({ ...prev, [msg.id]: true }));
        if (session?.prefs?.sound_enabled) playSubtlePop();
        setDialogs((prev) =>
          prev.map((d) =>
            d.id === targetChatId
              ? { ...d, last_message: `📎 ${file.name}`, last_time: msg.time, messages: [...d.messages, msg] }
              : d
          )
        );
      } catch (err) {
        showToast(String(err));
      }
    })();
  };

  const handleFileChosen = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = '';
    if (file) uploadLocalFile(file);
  };

  const handleReaction = async (messageId: string, emoji: string) => {
    if (!activeChat) return;
    try {
      setDialogs(
        await invoke<ChatDialog[]>('toggle_reaction', {
          chatId: activeChat.id,
          messageId,
          emoji,
        })
      );
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleDeleteMessage = async (msg: ChatMessage) => {
    if (!activeChat) return;
    try {
      setDialogs(
        await invoke<ChatDialog[]>('delete_chat_message', {
          chatId: activeChat.id,
          messageId: msg.id,
        })
      );
      showToast('پیام حذف شد');
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleToggleChatPin = async (dialog: ChatDialog) => {
    try {
      setDialogs(await invoke<ChatDialog[]>('toggle_chat_pin', { chatId: dialog.id }));
      showToast(dialog.pinned ? 'سنجاق گفتگو برداشته شد' : 'گفتگو در بالا سنجاق شد');
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleForwardTarget = async (targetChatId: string) => {
    if (!activeChat || !forwardMsg) return;
    try {
      const next = await invoke<ChatDialog[]>('forward_chat_message', {
        sourceChatId: activeChat.id,
        targetChatId,
        messageId: forwardMsg.id,
      });
      setDialogs(next);
      setForwardMsg(null);
      await selectChat(targetChatId);
      showToast('پیام هدایت شد');
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleRefresh = async () => {
    try {
      const list = await invoke<ChatDialog[]>('get_dialogs');
      setDialogs(list);
      setPrivacy(await invoke<PrivacySnapshot>('get_privacy_snapshot'));
      if (activeChat && session?.mode === 'user') {
        setLoadingChat(true);
        try {
          const msgs = await invoke<ChatMessage[]>('get_chat_messages', { chatId: activeChat.id });
          setDialogs((prev) => prev.map((x) => (x.id === activeChat.id ? { ...x, messages: msgs } : x)));
        } finally {
          setLoadingChat(false);
        }
      }
      showToast('گفتگوهای روبیکا همگام‌سازی شدند');
    } catch (e) {
      showToast(String(e));
    }
  };

  const handleLogout = async () => {
    try {
      await invoke('wipe_local_data');
      setSession(await invoke<StoredSession>('get_session_info'));
      setDialogs([]);
      setLocked(false);
      setShowPrivacy(false);
      setShowSettings(false);
      setShowNavDrawer(false);
    } catch (err) {
      showToast(String(err));
    }
  };

  const togglePrivacyBlur = async () => {
    if (!session) return;
    try {
      const nextPrefs = { ...session.prefs, privacy_blur: !session.prefs.privacy_blur };
      const updated = await invoke<StoredSession>('save_preferences', { prefs: nextPrefs });
      setSession(updated);
      applyPrefs(updated);
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleQuickLock = () => {
    if (session?.has_pin) {
      setLocked(true);
    } else {
      showToast('برای قفل فوری، ابتدا در تنظیمات → حریم خصوصی یک رمز عبور تنظیم کنید');
      if (session?.mode) setShowSettings(true);
    }
  };

  const handleStartVoiceChat = async (chatId: string) => {
    try {
      const vc = await invoke<RubikaVoiceChatSession>('start_rubika_voice_chat', { chatId });
      setActiveVc(vc);
    } catch (err) {
      showToast(String(err));
      setShowCallsModal(true);
    }
  };

  const handleOpenExternalLink = (url: string) => {
    if (/^https?:\/\/(web\.)?rubika\.ir(\/|$)/i.test(url.trim())) {
      void invoke('open_rubika_web_window', { url: url.trim() }).catch((err) => showToast(String(err)));
      return;
    }
    if (session?.prefs?.guard_links ?? true) setPendingUrl(url);
    else window.open(url, '_blank', 'noopener,noreferrer');
  };

  const prefs = session?.prefs;
  const animClass = prefs && prefs.animations_enabled === false ? 'no-anim' : '';
  const hoverClass = prefs && prefs.show_hover_tools === false ? 'hide-hover-tools' : '';
  const blurClass = prefs?.privacy_blur ? 'privacy-veil' : '';
  const streamerClass = power.streamerMode ? 'streamer-mode' : '';
  const spoilerClass = power.spoilerMedia ? 'spoiler-media-on' : '';

  const toggleGhostQuick = async () => {
    if (!privacy) return;
    try {
      const next = await invoke<PrivacySnapshot>('set_privacy_options', {
        ghostMode: !privacy.ghost_mode,
        stripFingerprints: privacy.strip_fingerprints,
      });
      setPrivacy(next);
      showToast(next.ghost_mode ? 'حالت روح فعال شد 👻' : 'حالت روح غیرفعال شد');
    } catch (err) {
      showToast(String(err));
    }
  };

  const paletteActions: PaletteAction[] = [
    {
      id: 'theme',
      label: theme === 'dark' ? 'تغییر به پوسته روشن' : 'تغییر به پوسته تاریک',
      hint: 'تغییر فوری روشنایی محیط',
      keywords: 'theme dark light پوسته تاریک روشن',
      icon: 'theme',
      onRun: () => void toggleTheme(),
    },
    {
      id: 'ghost',
      label: privacy?.ghost_mode ? 'غیرفعال کردن حالت روح' : 'فعال کردن حالت روح (Ghost Mode)',
      hint: 'مخفی‌سازی تیک خواندن و وضعیت تایپ',
      keywords: 'ghost روح حریم خصوصی',
      icon: 'ghost',
      onRun: () => void toggleGhostQuick(),
    },
    {
      id: 'streamer',
      label: power.streamerMode ? 'خروج از حالت استریمر' : 'فعال کردن حالت استریمر (Alt+S)',
      hint: 'محو کردن پیش‌نمایش پیام‌ها و شناسه‌ها',
      keywords: 'streamer privacy استریمر مخفی',
      icon: 'streamer',
      onRun: () => {
        updatePower({ ...power, streamerMode: !power.streamerMode });
        showToast(!power.streamerMode ? 'حالت استریمر فعال شد 🎭' : 'حالت استریمر غیرفعال شد');
      },
    },
    {
      id: 'spoiler',
      label: power.spoilerMedia ? 'غیرفعال کردن محافظ اسپویلر رسانه‌ها' : 'فعال کردن محافظ اسپویلر رسانه‌ها',
      hint: 'تار کردن خودکار عکس‌ها تا زمان رفتن ماوس',
      keywords: 'spoiler blur media اسپویلر تار',
      icon: 'spoiler',
      onRun: () => {
        updatePower({ ...power, spoilerMedia: !power.spoilerMedia });
        showToast(!power.spoilerMedia ? 'محافظ اسپویلر فعال شد' : 'محافظ اسپویلر غیرفعال شد');
      },
    },
    {
      id: 'decoy',
      label: 'فعال کردن پرده اضطراری (Boss Key — Alt+X)',
      hint: 'نمایش صفحه یادداشت‌نویس بی‌خطر',
      keywords: 'boss decoy panic پرده اضطراری',
      icon: 'decoy',
      onRun: () => setDecoyOpen(true),
    },
    {
      id: 'bookmarks',
      label: `باز کردن پیام‌های نشان‌شده (${bookmarks.length})`,
      hint: 'مشاهده پیام‌های ذخیره‌شده محلی',
      keywords: 'bookmark star نشان‌شده',
      icon: 'bookmarks',
      onRun: () => setBookmarksOpen(true),
    },
    {
      id: 'snippets',
      label: 'مدیریت پاسخ‌های آماده (/snippets)',
      hint: 'ویرایش و درج متن‌های پرکاربرد',
      keywords: 'snippet template پاسخ آماده',
      icon: 'snippets',
      onRun: () => setSnippetsOpen(true),
    },
    ...(activeChat
      ? [
          {
            id: 'export',
            label: `خروجی Markdown از «${activeChat.title}»`,
            hint: 'ذخیره تاریخچه گفتگو روی سیستم',
            keywords: 'export markdown backup خروجی',
            icon: 'export' as const,
            onRun: () => {
              exportChatToMarkdown(activeChat);
              showToast('خروجی Markdown گفتگو دانلود شد');
            },
          },
        ]
      : []),
    {
      id: 'calls',
      label: 'تماس‌ها و ویس‌چت روبیکا',
      hint: 'شروع یا پیوستن به ویس‌چت و تماس وب',
      keywords: 'call voice video تماس',
      icon: 'calls',
      onRun: () => setShowCallsModal(true),
    },
    {
      id: 'settings',
      label: 'تنظیمات و استودیو پس‌زمینه زنده',
      hint: 'شخصی‌سازی ظاهر، EXIF و امنیت',
      keywords: 'settings wallpaper تنظیمات پس‌زمینه',
      icon: 'settings',
      onRun: () => setShowSettings(true),
    },
    {
      id: 'privacy',
      label: 'گزارش زنده فایروال و ردیاب‌ها',
      hint: `${privacy?.blocked_count ?? 0} درخواست مسدودشده`,
      keywords: 'firewall privacy فایروال سپر',
      icon: 'privacy',
      onRun: () => setShowPrivacy(true),
    },
    {
      id: 'lock',
      label: 'قفل فوری برنامه',
      hint: 'نمایش صفحه رمز عبور محلی',
      keywords: 'lock pin قفل',
      icon: 'lock',
      onRun: handleQuickLock,
    },
  ];

  if (!session || !session.mode) {
    return (
      <div className={`app-frame ${animClass}`}>
        <TitleBar
          title="روبیکا دسکتاپ — Rubika Client"
          brand="rubika"
          appIcon={power.appIcon || 'jewel'}
          blockedCount={privacy?.blocked_count}
          showStatus={prefs?.show_titlebar_status ?? true}
          privacyBlur={Boolean(prefs?.privacy_blur)}
          streamerMode={power.streamerMode}
          hasPin={Boolean(session?.has_pin)}
          onTogglePrivacyBlur={() => void togglePrivacyBlur()}
          onToggleStreamerMode={() => updatePower({ ...power, streamerMode: !power.streamerMode })}
          onActivateDecoy={() => setDecoyOpen(true)}
          onOpenCommandPalette={() => setCmdOpen(true)}
          onQuickLock={handleQuickLock}
        />
        <div className="app-viewport">
          <LoginView onAuthenticated={handleAuthenticated} />
        </div>
        {locked && (
          <LockScreen appName="روبیکا" onUnlocked={() => setLocked(false)} onPanicWipe={() => void handleLogout()} />
        )}
        <DecoyScreen open={decoyOpen} onExit={() => setDecoyOpen(false)} />
        {toast && <div className="toast-banner">{toast}</div>}
      </div>
    );
  }

  const wallpaperClass = `wallpaper-${session.prefs?.wallpaper || 'caspian_aurora'}`;
  const activeChatVault = activeChat ? vault[activeChat.id] : undefined;
  const activeScheduled = activeChat ? scheduledQueue.filter((s) => s.chatId === activeChat.id) : [];
  const mobileClass = isMobileLayout ? 'mobile-mode' : '';
  const nativeMobileClass = isNativeMobile ? 'native-mobile' : '';
  const mobilePreviewClass = mobilePreview && !isNativeMobile && !isNarrowViewport ? 'mobile-preview-desktop' : '';

  const handleMobileTab = (tab: MobileTab) => {
    setMobileTab(tab);
    if (tab === 'chats') {
      setMobileInChat(false);
    } else if (tab === 'calls') {
      setShowCallsModal(true);
    } else if (tab === 'bookmarks') {
      setBookmarksOpen(true);
    } else if (tab === 'security') {
      setMobileSecOpen(true);
    } else if (tab === 'settings') {
      setShowSettings(true);
    }
  };

  return (
    <div className={`app-frame ${animClass} ${hoverClass} ${blurClass} ${streamerClass} ${spoilerClass} ${mobileClass} ${nativeMobileClass} ${mobilePreviewClass}`}>
      <TitleBar
        title="روبیکا دسکتاپ — Rubika Client"
        brand="rubika"
        appIcon={power.appIcon || 'jewel'}
        blockedCount={privacy?.blocked_count}
        showStatus={session.prefs?.show_titlebar_status ?? true}
        privacyBlur={Boolean(session.prefs?.privacy_blur)}
        streamerMode={power.streamerMode}
        mobilePreview={mobilePreview}
        hasPin={Boolean(session.has_pin)}
        onTogglePrivacyBlur={() => void togglePrivacyBlur()}
        onToggleStreamerMode={() => {
          updatePower({ ...power, streamerMode: !power.streamerMode });
          showToast(!power.streamerMode ? 'حالت استریمر فعال شد 🎭' : 'حالت استریمر غیرفعال شد');
        }}
        onToggleMobilePreview={() => {
          setMobilePreview((v) => !v);
          setMobileInChat(false);
        }}
        onActivateDecoy={() => setDecoyOpen(true)}
        onOpenCommandPalette={() => setCmdOpen(true)}
        onQuickLock={handleQuickLock}
      />
      <div
        className={`tg-shell app-viewport ${session.prefs?.compact_mode ? 'compact' : ''} ${mobileInChat ? 'mobile-in-chat' : ''}`}
        onClick={() => {
          setContextMenu(null);
          setShowScheduleMenu(false);
        }}
      >
      <aside className="tg-sidebar">
        <div className="tg-sidebar-head">
          <button className="icon-btn" onClick={() => setShowNavDrawer(true)} title="منو">
            <Menu size={20} />
          </button>

          <div className="tg-search-pill">
            <Search size={15} />
            <input
              ref={searchInputRef}
              placeholder="جستجو"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
            />
            {search && (
              <button className="tg-clear-btn" onClick={() => setSearch('')}>
                <X size={13} />
              </button>
            )}
          </div>

          <button
            className="icon-btn"
            onClick={() => setBookmarksOpen(true)}
            title={`پیام‌های نشان‌شده (${bookmarks.length})`}
          >
            <Bookmark size={17} />
          </button>

          <button className="shield-chip" onClick={() => setShowPrivacy(true)} title="سپر حریم خصوصی">
            <ShieldCheck size={14} />
            <span>{privacy?.blocked_count ?? 0}</span>
          </button>
        </div>

        <div className="rubika-mode-bar">
          <button className={`mode-pill ${section === 'messenger' ? 'active' : ''}`} onClick={() => setSection('messenger')}>
            <MessageSquare size={13} />
            <span>پیام‌رسان</span>
          </button>
          <button className={`mode-pill ${section === 'rubino' ? 'active' : ''}`} onClick={() => setSection('rubino')}>
            <Film size={13} />
            <span>روبینو</span>
          </button>
          <button className={`mode-pill ${section === 'vitrin' ? 'active' : ''}`} onClick={() => setSection('vitrin')}>
            <LayoutGrid size={13} />
            <span>ویترین</span>
          </button>
        </div>

        <div className="tg-folder-strip">
          {FOLDERS.map((f) => {
            const count = unreadByFolder[f.id] ?? 0;
            return (
              <button
                key={f.id}
                className={`tg-folder-tab ${folder === f.id ? 'active' : ''}`}
                onClick={() => setFolder(f.id)}
              >
                <span>{f.label}</span>
                {count > 0 && <span className="tg-folder-count">{count}</span>}
              </button>
            );
          })}
        </div>

        <div className="tg-dialog-list">
          {sortedFilteredDialogs.map((d) => {
            const chatDraft = drafts[d.id]?.trim();
            const isMuted = Boolean(mutedChats[d.id]);
            const isFav = Boolean(favoriteChats[d.id]);
            const lastMsg = d.messages[d.messages.length - 1];
            const isSaved = d.id === 'saved';

            return (
              <div
                key={d.id}
                className={`tg-dialog-row ${activeChat?.id === d.id && section === 'messenger' ? 'active' : ''}`}
                onClick={() => void selectChat(d.id)}
                onContextMenu={(e) => {
                  e.preventDefault();
                  e.stopPropagation();
                  setContextMenu({ kind: 'dialog', x: e.clientX, y: e.clientY, dialog: d, isMuted, isFavorite: isFav });
                }}
              >
                <PeerAvatar
                  dialog={d}
                  className="avatar-circle tg-dialog-avatar"
                  isSaved={isSaved}
                  showOnline
                />

                <div className="tg-dialog-body">
                  <div className="tg-dialog-top">
                    <span className="tg-dialog-name">
                      <span className="tg-dialog-name-text">{d.title}</span>
                      <PeerBadges dialog={d} iconSize={14} />
                      {isMuted && <BellOff size={12} className="tg-muted-icon" />}
                    </span>
                    <span className="tg-dialog-time-wrap">
                      {lastMsg?.outgoing &&
                        (lastMsg.status === 'sending' ? (
                          <Check size={13} className="tg-row-tick" />
                        ) : (
                          <CheckCheck size={13} className="tg-row-tick" />
                        ))}
                      <span className="tg-dialog-time">{d.last_time}</span>
                    </span>
                  </div>

                  <div className="tg-dialog-bottom">
                    <span className="tg-dialog-preview streamer-redact">
                      {chatDraft ? (
                        <>
                          <span className="tg-draft-label">پیش‌نویس: </span>
                          <span>{chatDraft}</span>
                        </>
                      ) : (
                        d.last_message || 'بدون پیام'
                      )}
                    </span>
                    <div className="tg-dialog-badges">
                      {isFav && <Star size={12} className="tg-fav-glyph" fill="currentColor" />}
                      {d.pinned && <Pin size={12} className="tg-pin-glyph" />}
                      {d.unread > 0 && (
                        <span className={`tg-unread-pill ${isMuted ? 'muted' : ''}`}>{d.unread}</span>
                      )}
                    </div>
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      </aside>

      <main
        className={`tg-stage ${wallpaperClass}`}
        onTouchStart={(e) => {
          if (!isMobileLayout || !mobileInChat) return;
          const t = e.touches[0];
          if (t) touchStartRef.current = { x: t.clientX, y: t.clientY };
        }}
        onTouchEnd={(e) => {
          const start = touchStartRef.current;
          touchStartRef.current = null;
          if (!start || !isMobileLayout || !mobileInChat) return;
          const t = e.changedTouches[0];
          if (!t) return;
          const dx = t.clientX - start.x;
          const dy = Math.abs(t.clientY - start.y);
          if (dx < -76 && dy < 48 && start.x > window.innerWidth - 72) {
            setMobileInChat(false);
          }
        }}
        onDragOver={(e) => {
          if (activeChat && section === 'messenger' && e.dataTransfer.types.includes('Files')) {
            e.preventDefault();
            setIsDragOver(true);
          }
        }}
        onDragLeave={() => setIsDragOver(false)}
        onDrop={(e) => {
          e.preventDefault();
          setIsDragOver(false);
          const f = e.dataTransfer.files?.[0];
          if (f && activeChat && section === 'messenger') uploadLocalFile(f);
        }}
      >
        <LivingWallpaper prefs={session.prefs} power={power} theme={theme} />
        {isDragOver && (
          <div className="tg-drop-overlay">
            <div className="tg-drop-card">
              <UploadCloud size={34} color="var(--tg-accent)" />
              <span>فایل را اینجا رها کنید تا ارسال شود</span>
            </div>
          </div>
        )}
        {section !== 'messenger' ? (
          <div className="tg-subview-stage">
            <div className="tg-subview-card">
              <div style={{ display: 'flex', alignItems: 'center', gap: 10, marginBottom: 12 }}>
                {section === 'rubino' ? <Film size={22} color="var(--tg-accent)" /> : <LayoutGrid size={22} color="var(--tg-accent)" />}
                <h2 style={{ fontSize: '1.1rem', fontWeight: 800 }}>
                  {section === 'rubino' ? 'روبینو بدون تبلیغات و ردیاب' : 'ویترین خدمات امن روبیکا'}
                </h2>
              </div>
              <p style={{ fontSize: '0.86rem', color: 'var(--text-secondary)', lineHeight: 1.75 }}>
                {section === 'rubino'
                  ? 'درخواست‌های ردیابی Adivery، Tapsell و آمارگیرهای رفتار کاربر توسط هسته Rust مسدود شده‌اند تا مرور روبینو سبک و امن بماند.'
                  : 'سرویس‌های کاربردی روبیکا بدون اسکریپت‌های تبلیغاتی ثالث و با کمترین سطح دسترسی اجرا می‌شوند.'}
              </p>
              <button className="btn-primary" style={{ marginTop: 18, maxWidth: 220 }} onClick={() => setSection('messenger')}>
                بازگشت به پیام‌رسان
              </button>
            </div>
          </div>
        ) : activeChat ? (
          <>
            <header className="tg-chat-header">
              <button
                type="button"
                className="icon-btn mob-back-btn"
                onClick={() => setMobileInChat(false)}
                title="بازگشت به گفتگوها"
                aria-label="بازگشت"
              >
                <ArrowRight size={20} />
              </button>
              <div
                className="tg-chat-header-peer"
                onClick={() => setShowInfoPanel((v) => !v)}
                title="کلیک برای مشاهده اطلاعات گفتگو"
              >
                <PeerAvatar
                  dialog={activeChat}
                  className="avatar-circle"
                  size={40}
                  iconSize={18}
                  isSaved={activeChat.id === 'saved'}
                />
                <div style={{ minWidth: 0 }}>
                  <div className="tg-peer-title">
                    <span>{activeChat.title}</span>
                    <PeerBadges dialog={activeChat} iconSize={15} />
                  </div>
                  <div className="tg-peer-sub">
                    {activeChat.online ? <span className="tg-online-text">{activeChat.subtitle}</span> : activeChat.subtitle}
                    {' • '}
                    <span>{privacy?.ghost_mode ? 'حالت روح فعال' : 'عادی'}</span>
                  </div>
                </div>
              </div>

              <div className="tg-header-actions">
                <button
                  className="icon-btn"
                  onClick={() => void handleStartVoiceChat(activeChat.id)}
                  title="شروع / پیوستن به ویس‌چت زنده"
                >
                  <Radio size={17} />
                </button>
                <button
                  className="icon-btn"
                  onClick={() => setShowCallsModal(true)}
                  title="تماس‌ها و پخش زنده روبیکا"
                >
                  <Phone size={17} />
                </button>
                <button className={`icon-btn ${chatSearchOpen ? 'is-on' : ''}`} onClick={() => setChatSearchOpen((v) => !v)} title="جستجو (Ctrl+F)">
                  <Search size={18} />
                </button>
                <button className="icon-btn" onClick={() => void handleRefresh()} title="همگام‌سازی">
                  <RefreshCw size={17} className={loadingChat ? 'spin' : ''} />
                </button>
                <button className={`icon-btn ${showInfoPanel ? 'is-on' : ''}`} onClick={() => setShowInfoPanel((v) => !v)} title="اطلاعات گفتگو">
                  <PanelRight size={18} />
                </button>
              </div>
            </header>

            {pinnedMessage && (
              <div className="tg-pinned-bar" onClick={() => jumpToMessage(pinnedMessage.id)}>
                <div className="tg-pinned-stripe" />
                <div className="tg-pinned-content">
                  <div className="tg-pinned-label">پیام سنجاق‌شده</div>
                  <div className="tg-pinned-text">
                    {pinnedMessage.text || pinnedMessage.media?.file_name || 'پیام رسانه‌ای'}
                  </div>
                </div>
                <button
                  className="icon-btn"
                  style={{ width: 28, height: 28 }}
                  onClick={(e) => {
                    e.stopPropagation();
                    setPinnedMsgByChat((prev) => ({ ...prev, [activeChat.id]: '__NONE__' }));
                  }}
                >
                  <X size={14} />
                </button>
              </div>
            )}

            {chatSearchOpen && (
              <div className="tg-inchat-search">
                <Search size={15} color="var(--text-muted)" />
                <input
                  ref={chatSearchInputRef}
                  placeholder="جستجو در پیام‌های این گفتگو..."
                  value={chatSearchQuery}
                  onChange={(e) => setChatSearchQuery(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' && searchMatches.length > 0) {
                      e.preventDefault();
                      const nextIdx = (searchHitIndex - 1 + searchMatches.length) % searchMatches.length;
                      setSearchHitIndex(nextIdx);
                      jumpToMessage(searchMatches[nextIdx]);
                    }
                  }}
                  autoFocus
                />
                {chatSearchQuery && (
                  <span style={{ fontSize: '0.74rem', color: 'var(--text-secondary)', whiteSpace: 'nowrap' }}>
                    {searchMatches.length > 0 ? `${searchHitIndex + 1} از ${searchMatches.length}` : '۰ مورد'}
                  </span>
                )}
                {searchMatches.length > 1 && (
                  <>
                    <button
                      className="icon-btn"
                      style={{ width: 28, height: 28 }}
                      onClick={() => {
                        const nextIdx = (searchHitIndex - 1 + searchMatches.length) % searchMatches.length;
                        setSearchHitIndex(nextIdx);
                        jumpToMessage(searchMatches[nextIdx]);
                      }}
                    >
                      <ChevronUp size={15} />
                    </button>
                    <button
                      className="icon-btn"
                      style={{ width: 28, height: 28 }}
                      onClick={() => {
                        const nextIdx = (searchHitIndex + 1) % searchMatches.length;
                        setSearchHitIndex(nextIdx);
                        jumpToMessage(searchMatches[nextIdx]);
                      }}
                    >
                      <ChevronDown size={15} />
                    </button>
                  </>
                )}
                <button
                  className="icon-btn"
                  style={{ width: 28, height: 28 }}
                  onClick={() => {
                    setChatSearchOpen(false);
                    setChatSearchQuery('');
                    setMediaFilter('all');
                  }}
                >
                  <X size={15} />
                </button>
              </div>
            )}

            {chatSearchOpen && (
              <div className="tg-media-filter-bar">
                {(
                  [
                    { id: 'all', label: 'همه' },
                    { id: 'photo', label: 'تصویر و ویدیو' },
                    { id: 'audio', label: 'صوت' },
                    { id: 'file', label: 'فایل' },
                    { id: 'link', label: 'لینک' },
                  ] as const
                ).map((chip) => (
                  <button
                    key={chip.id}
                    type="button"
                    className={`tg-filter-chip ${mediaFilter === chip.id ? 'active' : ''}`}
                    onClick={() => setMediaFilter(chip.id)}
                  >
                    {chip.label}
                  </button>
                ))}
              </div>
            )}

            <div
              ref={scrollBoxRef}
              className="tg-messages-scroll"
              onScroll={(e) => {
                const el = e.currentTarget;
                const distFromBottom = el.scrollHeight - el.scrollTop - el.clientHeight;
                isAtBottomRef.current = distFromBottom < 48;
                setShowScrollBottom(distFromBottom > 180);
                if (distFromBottom < 48) setUnreadWhileUp(0);
                if (
                  el.scrollTop < 70 &&
                  session.mode === 'user' &&
                  messages.length >= 20 &&
                  hasMoreByChat[activeChat.id] !== false &&
                  !loadingMoreRef.current
                ) {
                  void handleLoadMore();
                }
              }}
            >
              <div ref={messagesColRef} className="tg-messages-col">
                <div className="tg-messages-spacer" />
                {loadingChat && messages.length === 0 && (
                  <div className="skeleton-stack">
                    <div className="skeleton-bubble" style={{ width: '48%' }} />
                    <div className="skeleton-bubble out" style={{ width: '56%' }} />
                    <div className="skeleton-bubble" style={{ width: '38%' }} />
                  </div>
                )}
                {!loadingChat && messages.length === 0 && (
                  <div className="tg-date-pill">هنوز پیامی در این گفتگو نیست</div>
                )}
                {messages.length > 0 && session.mode === 'user' && (
                  loadingMore ? (
                    <div className="tg-date-pill">در حال بارگذاری پیام‌های قدیمی‌تر...</div>
                  ) : hasMoreByChat[activeChat.id] === false ? (
                    <div className="tg-date-pill">ابتدای تاریخچه گفتگو</div>
                  ) : (
                    <button type="button" className="tg-load-more-pill" onClick={() => void handleLoadMore()}>
                      بارگذاری پیام‌های قدیمی‌تر
                    </button>
                  )
                )}
                {messages.length > 0 && session.mode !== 'user' && (
                  <div className="tg-date-pill">تاریخچه گفتگو</div>
                )}

                {visibleMessages.map((m, idx) => {
                  const prev = idx > 0 ? visibleMessages[idx - 1] : null;
                  const next = idx < visibleMessages.length - 1 ? visibleMessages[idx + 1] : null;
                  const isFirstInGroup = !prev || prev.outgoing !== m.outgoing || prev.sender !== m.sender;
                  const isLastInGroup = !next || next.outgoing !== m.outgoing || next.sender !== m.sender;
                  const isForwarded = m.text.startsWith('↪ هدایت‌شده از ');
                  const [fwdHead, ...fwdBody] = isForwarded ? m.text.split('\n') : ['', m.text];
                  const displayBody = isForwarded ? fwdBody.join('\n') : m.text;
                  const voiceMatch = displayBody.match(/^🎤 پیام صوتی \((.+)\)$/);
                  const isPlaying = playingVoiceId === m.id;
                  const isPinnedThis = pinnedMessage?.id === m.id;
                  const isBookmarked = bookmarks.some((b) => b.chatId === activeChat.id && b.messageId === m.id);
                  const editHistory = activeChatVault?.edits[m.id] ?? [];
                  const isNewMsg = Boolean(newMsgIds[m.id]);

                  return (
                    <div
                      id={`msg-${m.id}`}
                      key={m.id}
                      className={`tg-msg-row ${m.outgoing ? 'outgoing' : 'incoming'} ${
                        isFirstInGroup ? 'group-start' : 'group-mid'
                      } ${isLastInGroup ? 'group-end' : ''} ${isNewMsg ? 'is-new' : ''} ${
                        flashedMsgId === m.id ? 'tg-flash' : ''
                      }`}
                      onDoubleClick={() => {
                        setEditingMsg(null);
                        setReplyToMsg(m);
                        composerRef.current?.focus();
                      }}
                      onTouchStart={(e) => {
                        const t = e.touches[0];
                        if (t) msgSwipeRef.current = { x: t.clientX, y: t.clientY, msg: m };
                      }}
                      onTouchEnd={(e) => {
                        const st = msgSwipeRef.current;
                        msgSwipeRef.current = null;
                        if (!st) return;
                        const t = e.changedTouches[0];
                        if (!t) return;
                        const dx = t.clientX - st.x;
                        const dy = Math.abs(t.clientY - st.y);
                        if (dx > 58 && dy < 36) {
                          try {
                            navigator.vibrate?.(12);
                          } catch {}
                          setEditingMsg(null);
                          setReplyToMsg(st.msg);
                          composerRef.current?.focus();
                        }
                      }}
                      onContextMenu={(e) => {
                        e.preventDefault();
                        e.stopPropagation();
                        setContextMenu({
                          kind: 'message',
                          x: e.clientX,
                          y: e.clientY,
                          message: m,
                          isPinned: isPinnedThis,
                          isBookmarked,
                        });
                      }}
                    >
                      <div className={`tg-bubble ${isLastInGroup ? 'with-tail' : ''}`}>
                        {!m.outgoing && isFirstInGroup && activeChat.category !== 'private' && (
                          <div className="tg-msg-sender">{m.sender}</div>
                        )}
                        {isForwarded && <div className="tg-fwd-header">{fwdHead}</div>}
                        {m.reply_to && (
                          <div
                            className="tg-reply-quote"
                            onClick={() => {
                              const match = messages.find(
                                (cand) => cand.id !== m.id && cand.text && m.reply_to?.includes(cand.text.slice(0, 18))
                              );
                              if (match) jumpToMessage(match.id);
                            }}
                          >
                            {m.reply_to}
                          </div>
                        )}

                        {m.media && (
                          <MediaBubble
                            media={m.media}
                            autoLoad={session.prefs?.auto_load_media ?? true}
                            onOpenLightbox={(src, name) => setLightbox({ src, name })}
                            onToast={showToast}
                          />
                        )}

                        {(voiceMatch || (m.is_voice && !m.media)) ? (
                          <div className={`voice-bar ${isPlaying ? 'playing' : ''}`}>
                            <button
                              type="button"
                              className="voice-play-btn"
                              onClick={() => {
                                if (isPlaying) setPlayingVoiceId(null);
                                else {
                                  setPlayingVoiceId(m.id);
                                  setTimeout(() => setPlayingVoiceId((cur) => (cur === m.id ? null : cur)), 3800);
                                }
                              }}
                            >
                              {isPlaying ? <Pause size={14} fill="#fff" /> : <Play size={14} fill="#fff" />}
                            </button>
                            <div className="voice-waves">
                              {[9, 17, 11, 21, 15, 10, 19, 23, 14, 18, 11, 16, 12, 19].map((h, i) => (
                                <span key={i} className={isPlaying ? 'wave-active' : ''} style={{ height: h }} />
                              ))}
                            </div>
                            <span style={{ fontSize: '0.72rem', color: 'var(--text-secondary)' }}>
                              {voiceMatch ? voiceMatch[1] : m.voice_duration || '0:15'}
                            </span>
                          </div>
                        ) : displayBody ? (
                          <div className="tg-msg-text">
                            {renderRichMessageText(displayBody, chatSearchQuery, handleOpenExternalLink)}
                          </div>
                        ) : null}

                        <div className="tg-msg-meta">
                          {m.reactions.length > 0 && (
                            <div className="tg-reactions-row">
                              {m.reactions.map((r) => (
                                <button
                                  key={r.emoji}
                                  className={`tg-reaction-pill ${r.me ? 'me' : ''}`}
                                  onClick={() => void handleReaction(m.id, r.emoji)}
                                >
                                  <span>{r.emoji}</span>
                                  <span>{r.count}</span>
                                </button>
                              ))}
                            </div>
                          )}
                          <span className="tg-msg-time">
                            {editHistory.length > 0 && (
                              <button
                                type="button"
                                className="tg-edit-hist-btn"
                                onClick={(e) => {
                                  e.stopPropagation();
                                  setOpenEditHistoryId((cur) => (cur === m.id ? null : m.id));
                                }}
                                title="مشاهده متن قبلی پیش از ویرایش"
                              >
                                <History size={11} />
                                <span>نسخه قبلی</span>
                              </button>
                            )}
                            {editedIds[m.id] && <span className="tg-edited-tag">ویرایش‌شده</span>}
                            {isBookmarked && <Bookmark size={11} fill="currentColor" color="var(--tg-accent)" />}
                            <span>{m.time}</span>
                            {m.outgoing &&
                              (m.status === 'sending' ? (
                                <Check size={14} className="tg-status-pending" />
                              ) : (
                                <CheckCheck size={14} className="tg-status-tick" />
                              ))}
                          </span>
                        </div>

                        {openEditHistoryId === m.id && editHistory.length > 0 && (
                          <div className="tg-edit-hist-box">
                            <div className="tg-edit-hist-title">تاریخچه محلی ویرایش‌ها:</div>
                            {editHistory.map((h, hi) => (
                              <div key={hi} className="tg-edit-hist-item">
                                <span className="tg-edit-hist-time">{h.editedAt}:</span> {h.previousText}
                              </div>
                            ))}
                          </div>
                        )}

                        {isLastInGroup && (
                          <svg className="tg-bubble-tail" viewBox="0 0 11 20" width="11" height="20" aria-hidden="true">
                            <path d="M0 0C0 10.5 4.2 16.5 11 20H0V0Z" fill="currentColor" />
                          </svg>
                        )}
                      </div>

                      <div className="tg-hover-tools">
                        <button
                          className="tg-hover-btn"
                          onClick={() => {
                            setEditingMsg(null);
                            setReplyToMsg(m);
                            composerRef.current?.focus();
                          }}
                          title="پاسخ"
                        >
                          <Reply size={13} />
                        </button>
                        <button
                          className={`tg-hover-btn ${isBookmarked ? 'active' : ''}`}
                          onClick={() => {
                            toggleBookmarkMessage(activeChat, m);
                            showToast(isBookmarked ? 'از نشان‌شده‌ها حذف شد' : 'در نشان‌شده‌های محلی ذخیره شد 🔖');
                          }}
                          title={isBookmarked ? 'حذف نشانک' : 'نشان کردن محلی'}
                        >
                          <Bookmark size={13} fill={isBookmarked ? 'currentColor' : 'none'} />
                        </button>
                        <button className="tg-hover-btn" onClick={() => setForwardMsg(m)} title="هدایت">
                          <Forward size={13} />
                        </button>
                        <button
                          className="tg-hover-btn"
                          onClick={(e) => {
                            e.stopPropagation();
                            const r = e.currentTarget.getBoundingClientRect();
                            setContextMenu({
                              kind: 'message',
                              x: r.left,
                              y: r.bottom + 4,
                              message: m,
                              isPinned: isPinnedThis,
                              isBookmarked,
                            });
                          }}
                          title="گزینه‌های بیشتر"
                        >
                          <MoreVertical size={13} />
                        </button>
                      </div>
                    </div>
                  );
                })}
              </div>
            </div>

            {showScrollBottom && (
              <button
                className="tg-scroll-bottom"
                onClick={() => {
                  isAtBottomRef.current = true;
                  setShowScrollBottom(false);
                  setUnreadWhileUp(0);
                  snapToBottom(true);
                }}
              >
                {unreadWhileUp > 0 && <span className="tg-scroll-badge">{unreadWhileUp}</span>}
                <ArrowDown size={19} />
              </button>
            )}

            <div className="tg-composer-dock">
              <div className="tg-composer-shell">
                {showEmojis && (
                  <div className="tg-emoji-drawer" onClick={(e) => e.stopPropagation()}>
                    {EMOJI_GROUPS.map((grp) => (
                      <div key={grp.label} style={{ marginBottom: 8 }}>
                        <div className="tg-emoji-title">{grp.label}</div>
                        <div className="tg-emoji-grid">
                          {grp.emojis.map((em) => (
                            <button
                              key={em}
                              type="button"
                              className="emoji-btn"
                              onClick={() => {
                                setCurrentDraft(draft + em);
                                composerRef.current?.focus();
                              }}
                            >
                              {em}
                            </button>
                          ))}
                        </div>
                      </div>
                    ))}
                  </div>
                )}

                {snippetSuggestions.length > 0 && (
                  <div className="tg-snippet-popup" onClick={(e) => e.stopPropagation()}>
                    {snippetSuggestions.map((s) => (
                      <button
                        key={s.id}
                        type="button"
                        className="tg-snippet-item"
                        onClick={() => {
                          setCurrentDraft(s.body);
                          composerRef.current?.focus();
                        }}
                      >
                        <span className="snip-trigger" dir="ltr">/{s.trigger}</span>
                        <span className="tg-snippet-preview">{s.body}</span>
                      </button>
                    ))}
                  </div>
                )}

                {activeScheduled.length > 0 && (
                  <div className="tg-sched-bar">
                    <Clock size={14} color="var(--tg-accent)" />
                    <div className="tg-sched-list">
                      {activeScheduled.map((item) => {
                        const remSecs = Math.max(0, Math.ceil((item.sendAt - Date.now()) / 1000));
                        const mins = Math.floor(remSecs / 60);
                        const secs = String(remSecs % 60).padStart(2, '0');
                        return (
                          <div key={item.id} className="tg-sched-item">
                            <span className="tg-sched-text">{item.text}</span>
                            <span className="tg-sched-timer" dir="ltr">{mins}:{secs}</span>
                            <button
                              type="button"
                              className="tg-sched-btn"
                              onClick={() => {
                                setScheduledQueue((prev) => prev.filter((x) => x.id !== item.id));
                                void sendDirectTextToChat(item.chatId, item.text);
                              }}
                              title="ارسال فوری"
                            >
                              ارسال الان
                            </button>
                            <button
                              type="button"
                              className="icon-btn"
                              style={{ width: 22, height: 22 }}
                              onClick={() => setScheduledQueue((prev) => prev.filter((x) => x.id !== item.id))}
                              title="لغو"
                            >
                              <X size={12} />
                            </button>
                          </div>
                        );
                      })}
                    </div>
                  </div>
                )}

                {(replyToMsg || editingMsg) && (
                  <div className="tg-composer-banner">
                    <div className="tg-composer-banner-bar" />
                    {editingMsg ? <Pencil size={15} color="var(--tg-accent)" /> : <Reply size={15} color="var(--tg-accent)" />}
                    <div className="tg-composer-banner-copy">
                      <div className="tg-composer-banner-title">
                        {editingMsg ? 'ویرایش پیام' : `پاسخ به ${replyToMsg?.sender}`}
                      </div>
                      <div className="tg-composer-banner-text">
                        {editingMsg
                          ? editingMsg.text
                          : replyToMsg?.text || replyToMsg?.media?.file_name || 'پیام رسانه‌ای'}
                      </div>
                    </div>
                    <button
                      type="button"
                      className="icon-btn"
                      style={{ width: 28, height: 28 }}
                      onClick={() => {
                        setReplyToMsg(null);
                        setEditingMsg(null);
                      }}
                    >
                      <X size={15} />
                    </button>
                  </div>
                )}

                {isRecording ? (
                  <div className="tg-recording-row">
                    <button type="button" className="icon-btn" style={{ color: '#e53935' }} onClick={() => setIsRecording(false)}>
                      <Trash2 size={18} />
                    </button>
                    <div className="tg-recording-status">
                      <span className="tg-rec-dot" />
                      <span className="tg-rec-timer">
                        {Math.floor(recordSecs / 60)}:{String(recordSecs % 60).padStart(2, '0')}
                      </span>
                      <span style={{ color: 'var(--text-secondary)', fontSize: '0.8rem' }}>در حال ضبط پیام صوتی...</span>
                    </div>
                    <button type="button" className="tg-action-fab send-mode" onClick={() => void handleSendVoiceNote()}>
                      <Send size={18} />
                    </button>
                  </div>
                ) : (
                  <div className="tg-composer-row">
                    <button type="button" className="icon-btn" onClick={() => setShowEmojis((v) => !v)} title="شکلک‌ها">
                      <Smile size={20} />
                    </button>
                    <textarea
                      ref={composerRef}
                      rows={1}
                      className="tg-composer-textarea"
                      placeholder="پیام..."
                      value={draft}
                      onChange={(e) => setCurrentDraft(e.target.value)}
                      onPaste={(e) => {
                        const file = e.clipboardData?.files?.[0];
                        if (file) {
                          e.preventDefault();
                          uploadLocalFile(file);
                        }
                      }}
                      onKeyDown={(e) => {
                        if (e.key === 'Enter' && (session.prefs?.send_on_enter ?? true) && !e.shiftKey) {
                          e.preventDefault();
                          void submitMessage();
                        } else if (e.key === 'ArrowUp' && !draft.trim() && activeChat) {
                          const lastOwn = [...activeChat.messages].reverse().find((m) => m.outgoing && m.text);
                          if (lastOwn) {
                            e.preventDefault();
                            setReplyToMsg(null);
                            setEditingMsg(lastOwn);
                            setCurrentDraft(lastOwn.text);
                          }
                        }
                      }}
                    />
                    <button
                      type="button"
                      className="icon-btn"
                      onClick={() => setSnippetsOpen(true)}
                      title="پاسخ‌های آماده (یا تایپ / در پیام)"
                    >
                      <Zap size={18} />
                    </button>
                    <button type="button" className="icon-btn" onClick={() => fileInputRef.current?.click()} title="پیوست فایل یا تصویر (با حذف خودکار EXIF)">
                      <Paperclip size={19} />
                    </button>
                    {draft.trim() && !editingMsg && (
                      <div style={{ position: 'relative' }}>
                        <button
                          type="button"
                          className={`icon-btn ${showScheduleMenu ? 'is-on' : ''}`}
                          onClick={(e) => {
                            e.stopPropagation();
                            setShowScheduleMenu((v) => !v);
                          }}
                          title="ارسال زمان‌بندی‌شده"
                        >
                          <Clock size={18} />
                        </button>
                        {showScheduleMenu && (
                          <div className="tg-sched-menu" onClick={(e) => e.stopPropagation()}>
                            <div className="tg-sched-menu-title">زمان‌بندی ارسال</div>
                            {[1, 5, 15, 30].map((m) => (
                              <button key={m} type="button" className="tg-ctx-item" onClick={() => scheduleCurrentDraft(m)}>
                                <Clock size={14} />
                                <span>{m} دقیقه دیگر</span>
                              </button>
                            ))}
                          </div>
                        )}
                      </div>
                    )}
                    <input
                      ref={fileInputRef}
                      type="file"
                      style={{ display: 'none' }}
                      onChange={handleFileChosen}
                    />
                    {draft.trim() || editingMsg ? (
                      <button type="button" className="tg-action-fab send-mode" onClick={() => void submitMessage()}>
                        {editingMsg ? <Check size={19} /> : <Send size={18} />}
                      </button>
                    ) : (
                      <button type="button" className="tg-action-fab mic-mode" onClick={() => setIsRecording(true)} title="پیام صوتی">
                        <Mic size={19} />
                      </button>
                    )}
                  </div>
                )}
              </div>
            </div>
          </>
        ) : (
          <div className="tg-empty-stage">
            <EmptyStageArt
              brand="rubika"
              iconId={power.appIcon || 'jewel'}
              blockedCount={privacy?.blocked_count ?? 0}
              onOpenCommandPalette={() => setCmdOpen(true)}
              onOpenSettings={() => setShowSettings(true)}
              onOpenPrivacy={() => setShowPrivacy(true)}
            />
          </div>
        )}
      </main>

      {activeChat && section === 'messenger' && (
        <ChatInfoPanel
          chat={activeChat}
          open={showInfoPanel}
          muted={Boolean(mutedChats[activeChat.id])}
          privacy={privacy}
          localNote={chatNotes[activeChat.id] ?? ''}
          deletedArchive={activeChatVault?.deleted ?? []}
          onChangeLocalNote={(note) => updateChatNote(activeChat.id, note)}
          onClose={() => setShowInfoPanel(false)}
          onToggleMute={() => {
            setMutedChats((prev) => ({ ...prev, [activeChat.id]: !prev[activeChat.id] }));
            showToast(mutedChats[activeChat.id] ? 'اعلان‌ها فعال شد' : 'گفتگو بی‌صدا شد');
          }}
          onTogglePinChat={() => void handleToggleChatPin(activeChat)}
          onOpenSearch={() => setChatSearchOpen(true)}
          onOpenPrivacy={() => setShowPrivacy(true)}
          onJumpToMessage={(msgId) => jumpToMessage(msgId)}
          onToast={showToast}
        />
      )}

      <NavDrawer
        open={showNavDrawer}
        session={session}
        privacy={privacy}
        theme={theme}
        section={section}
        onClose={() => setShowNavDrawer(false)}
        onToggleTheme={() => void toggleTheme()}
        onSelectSection={setSection}
        onOpenSaved={openSavedMessages}
        onOpenCalls={() => setShowCallsModal(true)}
        onOpenSettings={() => setShowSettings(true)}
        onOpenPrivacy={() => setShowPrivacy(true)}
        onServiceToast={showToast}
        onLogout={() => void handleLogout()}
      />

      <ContextMenu
        menu={contextMenu}
        quickReactions={QUICK_REACTIONS}
        onClose={() => setContextMenu(null)}
        onReact={(msgId, emoji) => void handleReaction(msgId, emoji)}
        onReply={(msg) => {
          setEditingMsg(null);
          setReplyToMsg(msg);
          composerRef.current?.focus();
        }}
        onEdit={(msg) => {
          setReplyToMsg(null);
          setEditingMsg(msg);
          setCurrentDraft(msg.text);
          composerRef.current?.focus();
        }}
        onCopy={(msg) => {
          void navigator.clipboard.writeText(msg.text || msg.media?.file_name || '');
          showToast('متن پیام کپی شد');
        }}
        onBookmark={(msg) => {
          if (!activeChat) return;
          const exists = bookmarks.some((b) => b.chatId === activeChat.id && b.messageId === msg.id);
          toggleBookmarkMessage(activeChat, msg);
          showToast(exists ? 'از نشان‌شده‌ها حذف شد' : 'در نشان‌شده‌های محلی ذخیره شد 🔖');
        }}
        onPinMessage={(msg) => {
          if (!activeChat) return;
          const isSame = pinnedMessage?.id === msg.id;
          setPinnedMsgByChat((prev) => ({ ...prev, [activeChat.id]: isSame ? '__NONE__' : msg.id }));
          showToast(isSame ? 'سنجاق پیام برداشته شد' : 'پیام سنجاق شد');
        }}
        onForward={(msg) => setForwardMsg(msg)}
        onDelete={(msg) => void handleDeleteMessage(msg)}
        onToggleChatPin={(d) => void handleToggleChatPin(d)}
        onToggleChatFavorite={(d) => {
          toggleFavoriteChat(d);
          showToast(favoriteChats[d.id] ? 'از علاقه‌مندی‌ها حذف شد' : 'به علاقه‌مندی محلی اضافه شد ⭐');
        }}
        onToggleChatMute={(d) => {
          setMutedChats((prev) => ({ ...prev, [d.id]: !prev[d.id] }));
          showToast(mutedChats[d.id] ? 'اعلان گفتگو فعال شد' : 'گفتگو بی‌صدا شد');
        }}
        onMarkChatRead={(d) => {
          setDialogs((prev) => prev.map((x) => (x.id === d.id ? { ...x, unread: x.unread > 0 ? 0 : 1 } : x)));
        }}
        onOpenDialogInfo={(d) => {
          void selectChat(d.id);
          setShowInfoPanel(true);
        }}
      />

      {forwardMsg && (
        <ForwardModal
          message={forwardMsg}
          dialogs={dialogs}
          onClose={() => setForwardMsg(null)}
          onSelectTarget={(targetId) => void handleForwardTarget(targetId)}
        />
      )}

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
          brand="rubika"
          session={session}
          privacy={privacy}
          power={power}
          theme={theme}
          onClose={() => setShowSettings(false)}
          onToggleTheme={toggleTheme}
          onUpdateSession={(nextS) => {
            setSession(nextS);
            applyPrefs(nextS);
          }}
          onUpdatePrivacy={setPrivacy}
          onUpdatePower={updatePower}
          onOpenPrivacyDrawer={() => setShowPrivacy(true)}
          onLockNow={() => setLocked(true)}
          onToast={showToast}
          onLogout={handleLogout}
        />
      )}

      <CommandPalette
        open={cmdOpen}
        dialogs={dialogs}
        theme={theme}
        actions={paletteActions}
        onClose={() => setCmdOpen(false)}
        onSelectChat={(chatId) => void selectChat(chatId)}
      />

      <BookmarksDrawer
        open={bookmarksOpen}
        bookmarks={bookmarks}
        onClose={() => setBookmarksOpen(false)}
        onJump={(chatId, msgId) => {
          setSection('messenger');
          void selectChat(chatId).then(() => setTimeout(() => jumpToMessage(msgId), 140));
        }}
        onRemove={(id) => {
          const next = bookmarks.filter((b) => b.id !== id);
          setBookmarks(next);
          saveBookmarks(APP_STORAGE_KEY, next);
        }}
      />

      <SnippetsModal
        open={snippetsOpen}
        snippets={snippets}
        onClose={() => setSnippetsOpen(false)}
        onSave={updateSnippets}
        onInsert={(body) => {
          setCurrentDraft(draft ? `${draft} ${body}` : body);
          composerRef.current?.focus();
        }}
      />

      <DecoyScreen open={decoyOpen} onExit={() => setDecoyOpen(false)} />

      <MobileBottomDock
        activeTab={mobileTab}
        unreadTotal={unreadByFolder.all}
        bookmarksCount={bookmarks.length}
        blockedCount={privacy?.blocked_count ?? 0}
        hidden={!isMobileLayout || mobileInChat}
        onSelect={handleMobileTab}
      />

      <MobileSecuritySheet
        open={mobileSecOpen}
        privacy={privacy}
        power={power}
        screenProtected={screenProtected}
        hasPin={Boolean(session.has_pin)}
        onClose={() => {
          setMobileSecOpen(false);
          setMobileTab('chats');
        }}
        onToggleGhost={() => void toggleGhostQuick()}
        onUpdatePower={updatePower}
        onToggleScreenProtection={() => void toggleScreenProtection()}
        onActivateDecoy={() => setDecoyOpen(true)}
        onQuickLock={handleQuickLock}
        onOpenFirewallLog={() => setShowPrivacy(true)}
      />

      {pendingUrl && (
        <LinkGuardModal rawUrl={pendingUrl} onClose={() => setPendingUrl(null)} onToast={showToast} />
      )}

      {showCallsModal && (
        <RubikaCallsModal
          activeChat={activeChat}
          dialogs={dialogs}
          onClose={() => setShowCallsModal(false)}
          onStartVoiceChat={(cid) => void handleStartVoiceChat(cid)}
          onOpenChat={(cid) => void selectChat(cid)}
          onToast={showToast}
        />
      )}

      {activeVc && (
        <RubikaVoiceChatOverlay
          vcSession={activeVc}
          onEnded={() => setActiveVc(null)}
          onToast={showToast}
        />
      )}

      {locked && (
        <LockScreen appName="روبیکا" onUnlocked={() => setLocked(false)} onPanicWipe={() => void handleLogout()} />
      )}

      {lightbox && (
        <div className="lightbox-backdrop" onClick={() => setLightbox(null)}>
          <div className="lightbox-card" onClick={(e) => e.stopPropagation()}>
            <div className="lightbox-bar">
              <span>{lightbox.name}</span>
              <div style={{ display: 'flex', gap: 8 }}>
                <a href={lightbox.src} download={lightbox.name} className="icon-btn" style={{ color: '#fff' }}>
                  <Download size={18} />
                </a>
                <button className="icon-btn" style={{ color: '#fff' }} onClick={() => setLightbox(null)}>
                  <X size={18} />
                </button>
              </div>
            </div>
            <img src={lightbox.src} alt={lightbox.name} className="lightbox-img" />
          </div>
        </div>
      )}

      {toast && <div className="toast-banner">{toast}</div>}
      </div>
    </div>
  );
}

export default App;
