import type { ChatDialog, ChatMessage } from '../types';

export interface ClientPowerSettings {
  stripExif: boolean;
  exifStrippedCount: number;
  antiDeleteEnabled: boolean;
  spoilerMedia: boolean;
  streamerMode: boolean;
  wallpaperMotion: boolean;
  wallpaperDim: number; // 0..60
  wallpaperBlur: number; // 0..16
  customWallpaperUrl: string;
  themeSkin: 'atelier' | 'liquid_glass' | 'noir_oled' | 'editorial_paper' | 'cyber_prism' | 'nordic_frost';
  appIcon: 'jewel' | 'obsidian' | 'gold' | 'glass' | 'aurora' | 'mono';
}

export interface BookmarkItem {
  id: string;
  chatId: string;
  chatTitle: string;
  messageId: string;
  sender: string;
  text: string;
  time: string;
  savedAt: string;
}

export interface QuickSnippet {
  id: string;
  trigger: string; // e.g. "سلام" -> invoked via /سلام
  title: string;
  body: string;
}

export interface VaultDeletedEntry {
  messageId: string;
  sender: string;
  text: string;
  time: string;
  detectedAt: string;
}

export interface VaultEditEntry {
  previousText: string;
  editedAt: string;
}

export interface ChatVaultState {
  seen: Record<string, { sender: string; text: string; time: string }>;
  deleted: VaultDeletedEntry[];
  edits: Record<string, VaultEditEntry[]>;
}

export interface ScheduledMessage {
  id: string;
  chatId: string;
  chatTitle: string;
  text: string;
  sendAt: number;
}

const DEFAULT_POWER_SETTINGS: ClientPowerSettings = {
  stripExif: true,
  exifStrippedCount: 0,
  antiDeleteEnabled: true,
  spoilerMedia: false,
  streamerMode: false,
  wallpaperMotion: true,
  wallpaperDim: 0,
  wallpaperBlur: 0,
  customWallpaperUrl: '',
  themeSkin: 'liquid_glass',
  appIcon: 'jewel',
};

const DEFAULT_SNIPPETS: QuickSnippet[] = [
  {
    id: 'snip-greet',
    trigger: 'سلام',
    title: 'احوال‌پرسی رسمی',
    body: 'سلام وقت بخیر، امیدوارم حالتون عالی باشه 🌱',
  },
  {
    id: 'snip-busy',
    trigger: 'جلسه',
    title: 'پاسخ سریع در جلسه',
    body: 'الان در جلسه هستم، تا دقایقی دیگر با شما تماس می‌گیرم 🙏',
  },
  {
    id: 'snip-ok',
    trigger: 'تایید',
    title: 'تایید و پیگیری',
    body: 'دریافت شد، بررسی می‌کنم و نتیجه رو همین‌جا اطلاع میدم ✅',
  },
  {
    id: 'snip-thanks',
    trigger: 'ممنون',
    title: 'تشکر گرم',
    body: 'بسیار سپاسگزارم از لطف و پیگیری شما ✨',
  },
];

function safeReadJson<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    if (!raw) return fallback;
    return JSON.parse(raw) as T;
  } catch {
    return fallback;
  }
}

function safeWriteJson(key: string, value: unknown): void {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // localStorage quota exceeded or unavailable
  }
}

export function loadPowerSettings(appKey: string): ClientPowerSettings {
  const saved = safeReadJson<Partial<ClientPowerSettings>>(`${appKey}_power_settings_v1`, {});
  return { ...DEFAULT_POWER_SETTINGS, ...saved };
}

export function savePowerSettings(appKey: string, settings: ClientPowerSettings): void {
  safeWriteJson(`${appKey}_power_settings_v1`, settings);
}

export function loadBookmarks(appKey: string): BookmarkItem[] {
  return safeReadJson<BookmarkItem[]>(`${appKey}_bookmarks_v1`, []);
}

export function saveBookmarks(appKey: string, items: BookmarkItem[]): void {
  safeWriteJson(`${appKey}_bookmarks_v1`, items.slice(0, 200));
}

export function loadChatNotes(appKey: string): Record<string, string> {
  return safeReadJson<Record<string, string>>(`${appKey}_chat_notes_v1`, {});
}

export function saveChatNotes(appKey: string, notes: Record<string, string>): void {
  safeWriteJson(`${appKey}_chat_notes_v1`, notes);
}

export function loadSnippets(appKey: string): QuickSnippet[] {
  const stored = safeReadJson<QuickSnippet[] | null>(`${appKey}_snippets_v1`, null);
  return stored && Array.isArray(stored) ? stored : DEFAULT_SNIPPETS;
}

export function saveSnippets(appKey: string, snippets: QuickSnippet[]): void {
  safeWriteJson(`${appKey}_snippets_v1`, snippets);
}

export function loadFavoriteChats(appKey: string): Record<string, boolean> {
  return safeReadJson<Record<string, boolean>>(`${appKey}_fav_chats_v1`, {});
}

export function saveFavoriteChats(appKey: string, favs: Record<string, boolean>): void {
  safeWriteJson(`${appKey}_fav_chats_v1`, favs);
}

export function loadVault(appKey: string): Record<string, ChatVaultState> {
  return safeReadJson<Record<string, ChatVaultState>>(`${appKey}_antidelete_vault_v1`, {});
}

export function saveVault(appKey: string, vault: Record<string, ChatVaultState>): void {
  safeWriteJson(`${appKey}_antidelete_vault_v1`, vault);
}

/**
 * Reconciles a fresh list of messages for a chat against the local Anti-Delete & Edit Vault.
 * Detects messages that disappeared (deleted by sender) or whose text changed (edited).
 */
export function reconcileChatVault(
  vault: Record<string, ChatVaultState>,
  chatId: string,
  messages: ChatMessage[],
): {
  nextVault: Record<string, ChatVaultState>;
  newlyDeleted: number;
  newlyEdited: number;
} {
  if (!chatId || messages.length === 0) {
    return { nextVault: vault, newlyDeleted: 0, newlyEdited: 0 };
  }

  const prev: ChatVaultState = vault[chatId] ?? { seen: {}, deleted: [], edits: {} };
  const nextSeen: ChatVaultState['seen'] = { ...prev.seen };
  const nextDeleted: VaultDeletedEntry[] = [...prev.deleted];
  const nextEdits: Record<string, VaultEditEntry[]> = { ...prev.edits };
  const nowLabel = new Date().toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });

  const currentIds = new Set<string>();
  let newlyEdited = 0;

  for (const m of messages) {
    if (!m.id || m.id.startsWith('tmp-')) continue;
    currentIds.add(m.id);
    const old = prev.seen[m.id];
    const cleanText = (m.text || '').trim();
    if (old && old.text && cleanText && old.text !== cleanText) {
      const existingHistory = nextEdits[m.id] ?? [];
      if (!existingHistory.some((h) => h.previousText === old.text)) {
        nextEdits[m.id] = [...existingHistory, { previousText: old.text, editedAt: nowLabel }].slice(-5);
        newlyEdited += 1;
      }
    }
    if (cleanText) {
      nextSeen[m.id] = { sender: m.sender, text: cleanText, time: m.time };
    }
  }

  // Only detect deletions when we had a reasonable snapshot and the new list overlaps with previous IDs
  const prevKeys = Object.keys(prev.seen);
  let overlap = 0;
  for (const id of prevKeys) {
    if (currentIds.has(id)) overlap += 1;
  }

  let newlyDeleted = 0;
  if (prevKeys.length >= 2 && overlap >= 1) {
    for (const oldId of prevKeys) {
      if (!currentIds.has(oldId)) {
        const entry = prev.seen[oldId];
        if (entry?.text && !nextDeleted.some((d) => d.messageId === oldId)) {
          nextDeleted.unshift({
            messageId: oldId,
            sender: entry.sender,
            text: entry.text,
            time: entry.time,
            detectedAt: nowLabel,
          });
          newlyDeleted += 1;
        }
        delete nextSeen[oldId];
      }
    }
  }

  // Bound per-chat seen cache to 160 recent messages so localStorage stays tiny
  const seenEntries = Object.entries(nextSeen);
  const boundedSeen =
    seenEntries.length > 160 ? Object.fromEntries(seenEntries.slice(-160)) : nextSeen;

  const nextVault: Record<string, ChatVaultState> = {
    ...vault,
    [chatId]: {
      seen: boundedSeen,
      deleted: nextDeleted.slice(0, 40),
      edits: nextEdits,
    },
  };

  return { nextVault, newlyDeleted, newlyEdited };
}

/**
 * Strips EXIF / GPS / camera metadata from uploaded images by re-encoding through an offscreen Canvas.
 * Preserves non-image files or animated GIFs as-is.
 */
export async function prepareUploadFile(
  file: File,
  stripExif: boolean,
): Promise<{ base64Data: string; mimeType: string; stripped: boolean }> {
  const mime = file.type || 'application/octet-stream';
  const isStrippableImage =
    stripExif &&
    (mime === 'image/jpeg' || mime === 'image/jpg' || mime === 'image/png' || mime === 'image/webp');

  if (isStrippableImage) {
    try {
      const dataUrl = await new Promise<string>((resolve, reject) => {
        const reader = new FileReader();
        reader.onload = () => resolve(String(reader.result || ''));
        reader.onerror = () => reject(new Error('File read error'));
        reader.readAsDataURL(file);
      });

      const img = await new Promise<HTMLImageElement>((resolve, reject) => {
        const el = new Image();
        el.onload = () => resolve(el);
        el.onerror = () => reject(new Error('Image decode error'));
        el.src = dataUrl;
      });

      const canvas = document.createElement('canvas');
      canvas.width = img.naturalWidth || img.width;
      canvas.height = img.naturalHeight || img.height;
      const ctx = canvas.getContext('2d');
      if (ctx && canvas.width > 0 && canvas.height > 0) {
        ctx.drawImage(img, 0, 0);
        const outMime = mime === 'image/png' ? 'image/png' : 'image/jpeg';
        const cleanUrl = canvas.toDataURL(outMime, 0.92);
        const base64Data = cleanUrl.includes(',') ? cleanUrl.split(',')[1] : cleanUrl;
        return { base64Data, mimeType: outMime, stripped: true };
      }
    } catch {
      // Fallback to raw file read below
    }
  }

  const rawDataUrl = await new Promise<string>((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result || ''));
    reader.onerror = () => reject(new Error('File read error'));
    reader.readAsDataURL(file);
  });

  const base64Data = rawDataUrl.includes(',') ? rawDataUrl.split(',')[1] : rawDataUrl;
  return { base64Data, mimeType: mime, stripped: false };
}

/**
 * Compresses a user-selected custom wallpaper image so it fits comfortably in localStorage.
 */
export async function compressCustomWallpaper(file: File): Promise<string> {
  const dataUrl = await new Promise<string>((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result || ''));
    reader.onerror = () => reject(new Error('خواندن تصویر ناموفق بود'));
    reader.readAsDataURL(file);
  });

  const img = await new Promise<HTMLImageElement>((resolve, reject) => {
    const el = new Image();
    el.onload = () => resolve(el);
    el.onerror = () => reject(new Error('فرمت تصویر پشتیبانی نمی‌شود'));
    el.src = dataUrl;
  });

  const maxDim = 1600;
  let w = img.naturalWidth || img.width;
  let h = img.naturalHeight || img.height;
  if (w > maxDim || h > maxDim) {
    const ratio = Math.min(maxDim / w, maxDim / h);
    w = Math.round(w * ratio);
    h = Math.round(h * ratio);
  }

  const canvas = document.createElement('canvas');
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext('2d');
  if (!ctx) return dataUrl;
  ctx.drawImage(img, 0, 0, w, h);
  return canvas.toDataURL('image/jpeg', 0.82);
}

export function exportChatToMarkdown(chat: ChatDialog): void {
  const lines: string[] = [
    `# ${chat.title}`,
    `> شناسه: \`${chat.id}\` • تعداد پیام‌ها: ${chat.messages.length} • خروجی: ${new Date().toLocaleString('fa-IR')}`,
    '',
  ];
  for (const m of chat.messages) {
    const who = m.outgoing ? 'شما' : m.sender;
    const body = m.text || (m.media ? `[رسانه: ${m.media.file_name || m.media.kind}]` : '[پیام]');
    lines.push(`### ${who} — \`${m.time}\``);
    if (m.reply_to) lines.push(`> پاسخ به: ${m.reply_to}`);
    lines.push(body);
    lines.push('');
  }
  triggerTextDownload(`${sanitizeFilename(chat.title)}.md`, lines.join('\n'), 'text/markdown;charset=utf-8');
}

export function exportChatToJson(chat: ChatDialog): void {
  const payload = {
    exported_at: new Date().toISOString(),
    id: chat.id,
    title: chat.title,
    category: chat.category,
    handle: chat.handle ?? null,
    messages: chat.messages,
  };
  triggerTextDownload(
    `${sanitizeFilename(chat.title)}.json`,
    JSON.stringify(payload, null, 2),
    'application/json;charset=utf-8',
  );
}

function sanitizeFilename(raw: string): string {
  return (raw || 'chat-export').replace(/[\\/:*?"<>|]+/g, '_').slice(0, 64);
}

function triggerTextDownload(fileName: string, content: string, mime: string): void {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = fileName;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  setTimeout(() => URL.revokeObjectURL(url), 1500);
}
