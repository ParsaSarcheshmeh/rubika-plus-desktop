import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Download, FileText, Film, Image as ImageIcon, Loader2, Music, Play } from 'lucide-react';
import type { MediaAttachment, MediaPayload } from '../types';

interface Props {
  media: MediaAttachment;
  autoLoad: boolean;
  onOpenLightbox: (src: string, fileName: string) => void;
  onToast: (msg: string) => void;
}

function formatBytes(n: number): string {
  if (!n || n <= 0) return 'فایل';
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${(n / (1024 * 1024)).toFixed(1)} MB`;
}

function formatDuration(secs?: number | null): string {
  if (!secs || secs <= 0) return '';
  return `${Math.floor(secs / 60)}:${String(secs % 60).padStart(2, '0')}`;
}

function dataUrlToBlobUrl(dataUrl: string, fallbackMime: string): string {
  if (!dataUrl.startsWith('data:')) return dataUrl;
  try {
    const comma = dataUrl.indexOf(',');
    if (comma === -1) return dataUrl;
    const meta = dataUrl.slice(5, comma);
    const mimeRaw = meta.split(';')[0] || fallbackMime || 'application/octet-stream';
    const mime = mimeRaw === 'audio/opus' ? 'audio/ogg' : mimeRaw;
    const bin = atob(dataUrl.slice(comma + 1));
    const bytes = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i += 1) bytes[i] = bin.charCodeAt(i);
    return URL.createObjectURL(new Blob([bytes], { type: mime }));
  } catch {
    return dataUrl;
  }
}

export function MediaBubble({ media, autoLoad, onOpenLightbox, onToast }: Props) {
  const [loadedSrc, setLoadedSrc] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [saving, setSaving] = useState(false);
  const [err, setErr] = useState('');
  const [wantsAutoPlay, setWantsAutoPlay] = useState(false);
  const blobUrlRef = useRef<string | null>(null);

  const canFetchRemote = Boolean(media.file_id && media.file_id !== '0' && media.access_hash);
  const isVisual = media.kind === 'photo' || media.kind === 'gif' || media.kind === 'sticker';
  const isAudio = media.kind === 'voice' || media.kind === 'audio';
  const isVideo = media.kind === 'video';

  useEffect(() => {
    return () => {
      if (blobUrlRef.current?.startsWith('blob:')) {
        URL.revokeObjectURL(blobUrlRef.current);
      }
      blobUrlRef.current = null;
    };
  }, []);

  const loadRemote = async (playAfter = false) => {
    if (!canFetchRemote || loading || loadedSrc) return;
    if (playAfter) setWantsAutoPlay(true);
    setLoading(true);
    setErr('');
    try {
      const payload = await invoke<MediaPayload>('fetch_rubika_media', {
        fileId: media.file_id,
        accessHash: media.access_hash,
        dcId: media.storage_version ?? 1,
        fileSize: media.file_size > 0 ? media.file_size : null,
        mimeHint: media.mime_type,
      });
      if (blobUrlRef.current?.startsWith('blob:')) {
        URL.revokeObjectURL(blobUrlRef.current);
      }
      const nextUrl = isAudio || isVideo
        ? dataUrlToBlobUrl(payload.data_url, payload.mime_type || media.mime_type)
        : payload.data_url;
      blobUrlRef.current = nextUrl.startsWith('blob:') ? nextUrl : null;
      setLoadedSrc(nextUrl);
    } catch (e) {
      setErr(String(e));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    if (blobUrlRef.current?.startsWith('blob:')) {
      URL.revokeObjectURL(blobUrlRef.current);
      blobUrlRef.current = null;
    }
    setLoadedSrc(null);
    setErr('');
    setWantsAutoPlay(false);
    if (autoLoad && isVisual && canFetchRemote) {
      void loadRemote(false);
    }
  }, [media.file_id, autoLoad]);

  const handleDownload = async () => {
    if (!canFetchRemote) {
      onToast('فایل قابل دانلود نیست');
      return;
    }
    setSaving(true);
    try {
      const savedPath = await invoke<string>('save_rubika_file', {
        fileId: media.file_id,
        accessHash: media.access_hash,
        dcId: media.storage_version ?? 1,
        fileSize: media.file_size > 0 ? media.file_size : null,
        fileName: media.file_name,
      });
      onToast(`ذخیره شد در: ${savedPath}`);
    } catch (e) {
      onToast(String(e));
    } finally {
      setSaving(false);
    }
  };

  if (isVisual) {
    const displaySrc = loadedSrc || media.thumb_data_url || null;
    const isSticker = media.kind === 'sticker';
    return (
      <div className={`media-visual-wrap ${isSticker ? 'sticker' : ''}`}>
        {displaySrc ? (
          <div
            className="media-img-frame"
            onClick={() => {
              if (loadedSrc) onOpenLightbox(loadedSrc, media.file_name);
              else if (canFetchRemote) void loadRemote(false);
            }}
          >
            <img
              src={displaySrc}
              alt={media.file_name}
              className={`media-img ${!loadedSrc && media.thumb_data_url ? 'thumb-blur' : ''}`}
            />
            {loading && (
              <div className="media-overlay-badge">
                <Loader2 size={18} className="spin" />
              </div>
            )}
            {!loadedSrc && !loading && canFetchRemote && (
              <button
                type="button"
                className="media-load-btn"
                onClick={(e) => {
                  e.stopPropagation();
                  void loadRemote(false);
                }}
              >
                <Download size={14} />
                <span>بارگذاری ({formatBytes(media.file_size)})</span>
              </button>
            )}
          </div>
        ) : (
          <button type="button" className="file-card" onClick={() => void loadRemote(false)}>
            <div className="file-icon-box">
              {loading ? <Loader2 size={18} className="spin" /> : <ImageIcon size={18} />}
            </div>
            <div className="file-meta">
              <div className="file-name">{media.file_name || 'تصویر'}</div>
              <div className="file-sub">
                {err || `برای بارگذاری کلیک کنید • ${formatBytes(media.file_size)}`}
              </div>
            </div>
          </button>
        )}
      </div>
    );
  }

  if (isVideo) {
    const dur = formatDuration(media.duration_secs);
    return (
      <div className="media-visual-wrap">
        {loadedSrc ? (
          <video controls autoPlay={wantsAutoPlay} playsInline src={loadedSrc} className="media-video" />
        ) : media.thumb_data_url ? (
          <div className="media-img-frame" onClick={() => void loadRemote(true)}>
            <img
              src={media.thumb_data_url}
              alt={media.file_name || 'ویدیو'}
              className="media-img"
            />
            <div className="media-overlay-badge" style={{ flexDirection: 'column', gap: 6 }}>
              <div className="media-play-circle">
                {loading ? <Loader2 size={20} className="spin" /> : <Play size={20} fill="#fff" />}
              </div>
              <span style={{ fontSize: '0.72rem', fontWeight: 700 }}>
                {err ? err : `${dur ? `${dur} • ` : ''}${formatBytes(media.file_size)}`}
              </span>
            </div>
            <button
              type="button"
              className="media-load-btn"
              onClick={(e) => {
                e.stopPropagation();
                void handleDownload();
              }}
              title="ذخیره در Downloads"
            >
              {saving ? <Loader2 size={13} className="spin" /> : <Download size={13} />}
              <span>ذخیره</span>
            </button>
          </div>
        ) : (
          <div className="file-card" onClick={() => void loadRemote(true)}>
            <div className="file-icon-box">
              {loading ? <Loader2 size={18} className="spin" /> : <Film size={18} />}
            </div>
            <div className="file-meta">
              <div className="file-name">{media.file_name || 'ویدیو'}</div>
              <div className="file-sub">
                {err || `پخش ویدیو${dur ? ` (${dur})` : ''} • ${formatBytes(media.file_size)}`}
              </div>
            </div>
            <button
              type="button"
              className="icon-btn"
              onClick={(e) => {
                e.stopPropagation();
                void handleDownload();
              }}
              title="ذخیره در Downloads"
            >
              {saving ? <Loader2 size={15} className="spin" /> : <Download size={16} />}
            </button>
          </div>
        )}
      </div>
    );
  }

  if (isAudio) {
    const dur = formatDuration(media.duration_secs);
    return (
      <div className="media-audio-wrap">
        {loadedSrc ? (
          <div className="media-audio-player-row">
            <audio
              controls
              autoPlay={wantsAutoPlay}
              preload="auto"
              src={loadedSrc}
              className="media-audio"
              onError={() => {
                setErr('کدک صوتی در مرورگر پشتیبانی نشد؛ می‌توانید فایل را ذخیره کنید');
                setLoadedSrc(null);
              }}
            />
            <button type="button" className="icon-btn" onClick={() => void handleDownload()} title="ذخیره فایل صوتی">
              {saving ? <Loader2 size={14} className="spin" /> : <Download size={15} />}
            </button>
          </div>
        ) : (
          <div className="voice-bar">
            <button
              type="button"
              className="voice-play-btn"
              onClick={() => void loadRemote(true)}
              title="بارگذاری و پخش"
            >
              {loading ? <Loader2 size={14} className="spin" /> : <Play size={14} fill="#fff" />}
            </button>
            <div className="voice-waves" onClick={() => void loadRemote(true)} style={{ cursor: 'pointer' }}>
              {[8, 16, 12, 20, 14, 9, 18, 22, 13, 17, 10, 15].map((h, idx) => (
                <span key={idx} style={{ height: h }} />
              ))}
            </div>
            <span style={{ fontSize: '0.74rem', color: err ? '#e53935' : 'var(--text-secondary)' }}>
              {err ? 'خطا' : dur || formatBytes(media.file_size)}
            </span>
            {err ? (
              <button type="button" className="icon-btn" onClick={() => void handleDownload()} title="ذخیره فایل صوتی">
                <Download size={14} />
              </button>
            ) : (
              <Music size={14} color="var(--text-muted)" />
            )}
          </div>
        )}
      </div>
    );
  }

  return (
    <div className="file-card" onClick={() => void handleDownload()}>
      <div className="file-icon-box">
        {saving ? <Loader2 size={18} className="spin" /> : <FileText size={18} />}
      </div>
      <div className="file-meta">
        <div className="file-name">{media.file_name || 'فایل پیوست'}</div>
        <div className="file-sub">
          {formatBytes(media.file_size)} • {media.mime_type.split('/').pop()?.toUpperCase() || 'FILE'}
        </div>
      </div>
      <button type="button" className="file-dl-btn" title="ذخیره در Downloads">
        <Download size={15} />
      </button>
    </div>
  );
}
