import { invoke } from '@tauri-apps/api/core';
import { Activity, Lock, ShieldCheck, Trash2, X } from 'lucide-react';
import type { PrivacySnapshot } from '../types';

interface Props {
  snapshot: PrivacySnapshot;
  onClose: () => void;
  onRefresh: (next: PrivacySnapshot) => void;
  onWiped: () => void;
}

export function PrivacyDrawer({ snapshot, onClose, onRefresh, onWiped }: Props) {
  const toggleGhost = async () => {
    const next = await invoke<PrivacySnapshot>('set_privacy_options', {
      ghostMode: !snapshot.ghost_mode,
      stripFingerprints: snapshot.strip_fingerprints,
    });
    onRefresh(next);
  };

  const toggleFingerprints = async () => {
    const next = await invoke<PrivacySnapshot>('set_privacy_options', {
      ghostMode: snapshot.ghost_mode,
      stripFingerprints: !snapshot.strip_fingerprints,
    });
    onRefresh(next);
  };

  const testBlock = async () => {
    const next = await invoke<PrivacySnapshot>('test_telemetry_block', {
      target: 'https://fetch.adivery.com/v1/ad',
    });
    onRefresh(next);
  };

  const handleWipe = async () => {
    await invoke('wipe_local_data');
    onWiped();
  };

  return (
    <div className="drawer-backdrop" onClick={onClose}>
      <aside className="privacy-drawer" onClick={(e) => e.stopPropagation()}>
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
            <ShieldCheck size={22} color="var(--rubika-primary)" />
            <h3 style={{ fontSize: '1.05rem', fontWeight: 800 }}>سپر حریم خصوصی روبیکا</h3>
          </div>
          <button className="icon-btn" onClick={onClose}>
            <X size={18} />
          </button>
        </div>

        <p style={{ fontSize: '0.8rem', color: 'var(--text-secondary)', marginTop: 8, lineHeight: 1.6 }}>
          تمام ارتباطات با پروتکل رمزنگاری‌شده AES-256-CBC + RSA-OAEP از هسته Rust انجام می‌شود و ردیاب‌های
          GTM، Firebase، Sentry، Adivery و Tapsell مسدود می‌شوند.
        </p>

        <div className="stat-grid">
          <div className="stat-card">
            <div className="stat-num">{snapshot.blocked_count}</div>
            <div className="stat-label">تله‌متری مسدودشده</div>
          </div>
          <div className="stat-card">
            <div className="stat-num">{snapshot.allowed_count}</div>
            <div className="stat-label">درخواست مجاز روبیکا</div>
          </div>
        </div>

        <div className="toggle-row">
          <div>
            <div style={{ fontWeight: 700, fontSize: '0.85rem' }}>حالت روح (Ghost Mode)</div>
            <div style={{ fontSize: '0.73rem', color: 'var(--text-secondary)' }}>
              جلوگیری از ارسال seenChats، وضعیت تایپ و حضور آنلاین
            </div>
          </div>
          <input
            type="checkbox"
            checked={snapshot.ghost_mode}
            onChange={toggleGhost}
            style={{ width: 18, height: 18, accentColor: 'var(--rubika-primary)', cursor: 'pointer' }}
          />
        </div>

        <div className="toggle-row">
          <div>
            <div style={{ fontWeight: 700, fontSize: '0.85rem' }}>حذف اثرانگشت سخت‌افزاری</div>
            <div style={{ fontSize: '0.73rem', color: 'var(--text-secondary)' }}>
              عدم ارسال مشخصات واقعی دستگاه و سیستم‌عامل
            </div>
          </div>
          <input
            type="checkbox"
            checked={snapshot.strip_fingerprints}
            onChange={toggleFingerprints}
            style={{ width: 18, height: 18, accentColor: 'var(--rubika-primary)', cursor: 'pointer' }}
          />
        </div>

        <button className="btn-ghost" onClick={testBlock} style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', gap: 6 }}>
          <Activity size={15} />
          آزمایش مسدودسازی Adivery / Sentry
        </button>

        <div style={{ marginTop: 16 }}>
          <div style={{ fontSize: '0.8rem', fontWeight: 700, display: 'flex', alignItems: 'center', gap: 6 }}>
            <Lock size={14} color="var(--rubika-primary)" />
            دامنه‌ها و متدهای مسدودشده
          </div>
          <div className="host-tag-list">
            {snapshot.suppressed_methods.map((m) => (
              <span className="host-tag" key={m}>{m}</span>
            ))}
            {snapshot.blocked_hosts.slice(0, 8).map((h) => (
              <span className="host-tag" key={h}>{h}</span>
            ))}
          </div>
        </div>

        <div style={{ marginTop: 16 }}>
          <div style={{ fontSize: '0.8rem', fontWeight: 700 }}>فهرست مجاز سخت‌گیرانه</div>
          <div className="host-tag-list">
            {snapshot.allowed_hosts.map((h) => (
              <span className="host-tag allow" key={h}>{h}</span>
            ))}
          </div>
        </div>

        <div style={{ marginTop: 16 }}>
          <div style={{ fontSize: '0.8rem', fontWeight: 700 }}>گزارش زنده مسدودسازی</div>
          {snapshot.recent_blocks.map((ev, i) => (
            <div className="block-log-item" key={`${ev.timestamp}-${i}`}>
              <div style={{ display: 'flex', justifyContent: 'space-between', fontWeight: 700 }}>
                <span style={{ direction: 'ltr' }}>{ev.target}</span>
                <span style={{ color: 'var(--text-muted)' }}>{ev.timestamp}</span>
              </div>
              <div style={{ color: 'var(--text-secondary)', marginTop: 2 }}>{ev.reason}</div>
            </div>
          ))}
        </div>

        <button
          className="btn-ghost"
          onClick={handleWipe}
          style={{ marginTop: 18, color: '#e74c3c', borderColor: 'rgba(231, 76, 60, 0.3)', display: 'flex', alignItems: 'center', justifyContent: 'center', gap: 6 }}
        >
          <Trash2 size={15} />
          پاک‌سازی کامل نشست و کلیدهای RSA
        </button>
      </aside>
    </div>
  );
}
