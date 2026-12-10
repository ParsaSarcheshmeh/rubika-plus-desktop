import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Lock, ShieldAlert, Unlock } from 'lucide-react';
import appIcon from '../assets/app-icon.png';

interface Props {
  appName: string;
  onUnlocked: () => void;
  onPanicWipe: () => void;
}

export function LockScreen({ appName, onUnlocked, onPanicWipe }: Props) {
  const [pin, setPin] = useState('');
  const [err, setErr] = useState('');
  const [checking, setChecking] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!pin.trim()) return;
    setChecking(true);
    setErr('');
    try {
      const ok = await invoke<boolean>('verify_app_pin', { pin });
      if (ok) {
        setPin('');
        onUnlocked();
      } else {
        setErr('رمز عبور نادرست است');
      }
    } catch (e2) {
      setErr(String(e2));
    } finally {
      setChecking(false);
    }
  };

  return (
    <div className="lock-overlay">
      <form className="lock-card" onSubmit={handleSubmit}>
        <img src={appIcon} alt={appName} style={{ width: 64, height: 64, borderRadius: 16, marginBottom: 12 }} />
        <div style={{ display: 'flex', alignItems: 'center', gap: 6, fontWeight: 800, fontSize: '1.08rem' }}>
          <Lock size={18} color="var(--tg-accent)" />
          <span>{appName} قفل شده است</span>
        </div>
        <p style={{ fontSize: '0.8rem', color: 'var(--text-secondary)', marginTop: 6, marginBottom: 16 }}>
          برای ادامه و رمزگشایی نشست محلی، رمز عبور برنامه را وارد کنید
        </p>

        <input
          type="password"
          className="rubika-input"
          placeholder="رمز عبور محلی..."
          value={pin}
          onChange={(e) => setPin(e.target.value)}
          autoFocus
          dir="ltr"
          style={{ textAlign: 'center', letterSpacing: 4 }}
        />

        {err && <div className="auth-error">{err}</div>}

        <button type="submit" className="btn-primary" disabled={checking}>
          <Unlock size={16} />
          <span>{checking ? 'در حال بررسی...' : 'باز کردن قفل'}</span>
        </button>

        <button
          type="button"
          className="btn-ghost"
          style={{ color: '#e53935', display: 'flex', alignItems: 'center', justifyContent: 'center', gap: 6 }}
          onClick={onPanicWipe}
        >
          <ShieldAlert size={15} />
          <span>خروج اضطراری و پاک‌سازی نشست</span>
        </button>
      </form>
    </div>
  );
}
