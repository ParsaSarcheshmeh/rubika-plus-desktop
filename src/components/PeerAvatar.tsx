import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { BadgeCheck, Bookmark, Bot } from 'lucide-react';
import type { ChatDialog, MediaPayload } from '../types';

const avatarCache = new Map<string, string | null>();
const inflightRequests = new Map<string, Promise<string | null>>();

const MAX_CONCURRENT_AVATARS = 4;
let activeLoads = 0;
const waitQueue: Array<() => void> = [];

async function withConcurrencySlot<T>(fn: () => Promise<T>): Promise<T> {
  if (activeLoads >= MAX_CONCURRENT_AVATARS) {
    await new Promise<void>((resolve) => waitQueue.push(resolve));
  }
  activeLoads += 1;
  try {
    return await fn();
  } finally {
    activeLoads -= 1;
    const next = waitQueue.shift();
    if (next) next();
  }
}

function loadAvatarDataUrl(
  fileId: string,
  accessHash: string,
  dcId?: number | null,
): Promise<string | null> {
  const key = `${fileId}:${dcId ?? 1}`;
  if (avatarCache.has(key)) {
    return Promise.resolve(avatarCache.get(key) ?? null);
  }
  const existing = inflightRequests.get(key);
  if (existing) return existing;

  const p = withConcurrencySlot(async () => {
    try {
      const payload = await invoke<MediaPayload>('fetch_rubika_media', {
        fileId,
        accessHash,
        dcId: dcId ?? 1,
        fileSize: null,
        mimeHint: 'image/jpeg',
      });
      const url = payload.data_url || null;
      avatarCache.set(key, url);
      return url;
    } catch {
      avatarCache.set(key, null);
      return null;
    } finally {
      inflightRequests.delete(key);
    }
  });

  inflightRequests.set(key, p);
  return p;
}

interface PeerAvatarProps {
  dialog: ChatDialog;
  className?: string;
  size?: number;
  iconSize?: number;
  isSaved?: boolean;
  showOnline?: boolean;
}

export function PeerAvatar({
  dialog,
  className = 'avatar-circle',
  size,
  iconSize = 18,
  isSaved = dialog.id === 'saved',
  showOnline = false,
}: PeerAvatarProps) {
  const fileId = !isSaved ? dialog.avatar_file_id : null;
  const accessHash = !isSaved ? dialog.avatar_access_hash : null;
  const hasFile = Boolean(fileId && accessHash && fileId !== '0');
  const cacheKey = hasFile ? `${fileId}:${dialog.avatar_storage_version ?? 1}` : '';

  const [imgUrl, setImgUrl] = useState<string | null>(() =>
    hasFile ? avatarCache.get(cacheKey) ?? null : null,
  );
  const [imgFailed, setImgFailed] = useState(false);

  useEffect(() => {
    setImgFailed(false);
    if (!hasFile || !fileId || !accessHash) {
      setImgUrl(null);
      return;
    }
    const cached = avatarCache.get(cacheKey);
    if (cached !== undefined) {
      setImgUrl(cached);
      return;
    }
    let cancelled = false;
    void loadAvatarDataUrl(fileId, accessHash, dialog.avatar_storage_version).then((url) => {
      if (!cancelled) {
        setImgUrl(url);
      }
    });
    return () => {
      cancelled = true;
    };
  }, [hasFile, cacheKey, fileId, accessHash, dialog.avatar_storage_version]);

  return (
    <div
      className={className}
      style={{
        ...(size ? { width: size, height: size } : {}),
        background: isSaved ? 'var(--tg-accent)' : dialog.avatar_color,
      }}
    >
      {isSaved ? (
        <Bookmark size={iconSize} color="#fff" />
      ) : imgUrl && !imgFailed ? (
        <img
          src={imgUrl}
          alt={dialog.title}
          className="avatar-img"
          draggable={false}
          onError={() => {
            setImgFailed(true);
            if (cacheKey) avatarCache.set(cacheKey, null);
          }}
        />
      ) : (
        <span>{dialog.avatar_initials}</span>
      )}
      {showOnline && dialog.online && !isSaved && <span className="online-dot" />}
    </div>
  );
}

interface PeerBadgesProps {
  dialog: ChatDialog;
  iconSize?: number;
}

export function PeerBadges({ dialog, iconSize = 14 }: PeerBadgesProps) {
  return (
    <>
      {dialog.verified && <BadgeCheck size={iconSize} className="tg-verified-icon" />}
      {dialog.is_official && <span className="tg-official-pill">رسمی</span>}
      {(dialog.is_bot || dialog.category === 'bot') && !dialog.is_official && (
        <span className="tg-bot-pill">
          <Bot size={Math.max(10, iconSize - 3)} />
          ربات
        </span>
      )}
    </>
  );
}
