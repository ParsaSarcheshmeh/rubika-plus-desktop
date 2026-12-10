import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { ArrowLeft, ShieldCheck, Sparkles } from 'lucide-react';
import appIcon from '../assets/app-icon.png';
import type { AuthStepResponse, ChatDialog } from '../types';

interface Props {
  onAuthenticated: (displayName: string, mode: string, dialogs?: ChatDialog[]) => Promise<void> | void;
}

export function LoginView({ onAuthenticated }: Props) {
  const [step, setStep] = useState<'phone' | 'otp'>('phone');
  const [phone, setPhone] = useState('');
  const [code, setCode] = useState('');
  const [codeHash, setCodeHash] = useState('');
  const [tmpSession, setTmpSession] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');
  const [info, setInfo] = useState('');

  const handleSendCode = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoading(true);
    try {
      const res = await invoke<AuthStepResponse>('send_phone_code', { phone });
      setCodeHash(res.phone_code_hash ?? '');
      setTmpSession(res.tmp_session ?? '');
      setInfo(res.message);
      setStep('otp');
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  };

  const handleSignIn = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoading(true);
    try {
      const res = await invoke<AuthStepResponse>('sign_in_code', {
        phone,
        phoneCodeHash: codeHash,
        code,
        tmpSession,
      });
      await onAuthenticated(res.display_name || 'کاربر روبیکا', 'user');
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  };

  const handlePreview = async () => {
    setLoading(true);
    try {
      const list = await invoke<ChatDialog[]>('enter_preview_mode');
      await onAuthenticated('پیش‌نمایش امن روبیکا', 'preview', list);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="auth-stage">
      <div className="auth-card">
        <div className="auth-brand">
          <img src={appIcon} alt="Rubika" className="rubika-logo-badge" style={{ background: 'transparent' }} />
          <div>
            <div style={{ fontSize: '1.26rem', fontWeight: 800 }}>روبیکا دسکتاپ (نسخه حریم خصوصی)</div>
            <div style={{ fontSize: '0.82rem', color: 'var(--text-secondary)', marginTop: 3 }}>
              کلاینت غیررسمی Rust + MessengerGo v6 بدون تله‌متری
            </div>
          </div>
        </div>

        <div className="privacy-pill-banner">
          <ShieldCheck size={17} />
          <span>رمزنگاری AES-256-CBC + RSA-OAEP در هسته Rust و مسدودسازی کامل ردیاب‌ها</span>
        </div>

        {error && <div className="auth-error">{error}</div>}
        {info && !error && <div className="privacy-pill-banner">{info}</div>}

        {step === 'phone' ? (
          <form onSubmit={handleSendCode}>
            <label className="field-label">شماره موبایل ایران</label>
            <input
              className="rubika-input"
              dir="ltr"
              placeholder="09123456789"
              value={phone}
              onChange={(e) => setPhone(e.target.value)}
              required
            />
            <button className="btn-primary" type="submit" disabled={loading}>
              <span>{loading ? 'در حال دریافت سرور و ارسال کد...' : 'دریافت کد تایید روبیکا'}</span>
              <ArrowLeft size={17} />
            </button>
          </form>
        ) : (
          <form onSubmit={handleSignIn}>
            <label className="field-label">کد پیامکی ارسال‌شده به {phone}</label>
            <input
              className="rubika-input"
              dir="ltr"
              placeholder="کد تایید"
              value={code}
              onChange={(e) => setCode(e.target.value)}
              required
            />
            <button className="btn-primary" type="submit" disabled={loading}>
              <span>{loading ? 'در حال تولید کلید RSA و ورود...' : 'ورود امن'}</span>
              <ArrowLeft size={17} />
            </button>
            <button type="button" className="btn-ghost" onClick={() => setStep('phone')}>
              تغییر شماره موبایل
            </button>
          </form>
        )}

        <button className="btn-ghost" onClick={handlePreview} disabled={loading}>
          <Sparkles size={15} style={{ verticalAlign: 'middle', marginLeft: 6 }} />
          باز کردن فضای پیش‌نمایش و بررسی طراحی
        </button>
      </div>
    </div>
  );
}
