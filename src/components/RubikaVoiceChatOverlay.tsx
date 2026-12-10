import { invoke } from '@tauri-apps/api/core';
import {
  Mic,
  MicOff,
  PhoneOff,
  Radio,
  SlidersHorizontal,
  Users,
  Volume2,
  VolumeX,
} from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { RubikaVoiceChatJoinResult, RubikaVoiceChatSession } from '../types';

interface Props {
  vcSession: RubikaVoiceChatSession;
  onEnded: () => void;
  onToast: (msg: string) => void;
}

export function RubikaVoiceChatOverlay({ vcSession, onEnded, onToast }: Props) {
  const [status, setStatus] = useState<'connecting' | 'connected' | 'error'>('connecting');
  const [errorMsg, setErrorMsg] = useState('');
  const [micMuted, setMicMuted] = useState(false);
  const [speakerMuted, setSpeakerMuted] = useState(false);
  const [listenOnly, setListenOnly] = useState(false);
  const [participantsCount, setParticipantsCount] = useState(vcSession.participants_count || 1);
  const [elapsed, setElapsed] = useState(0);
  const [showDevices, setShowDevices] = useState(false);
  const [audioInputs, setAudioInputs] = useState<MediaDeviceInfo[]>([]);
  const [selectedMic, setSelectedMic] = useState('');

  const pcRef = useRef<RTCPeerConnection | null>(null);
  const localStreamRef = useRef<MediaStream | null>(null);
  const remoteAudioRef = useRef<HTMLAudioElement>(null);

  useEffect(() => {
    const timer = window.setInterval(() => {
      setElapsed((prev) => prev + 1);
    }, 1000);
    return () => window.clearInterval(timer);
  }, []);

  useEffect(() => {
    let cancelled = false;

    async function connectVoiceChat() {
      if (typeof RTCPeerConnection === 'undefined') {
        setStatus('error');
        setErrorMsg('پشتیبانی WebRTC / RTCPeerConnection در وب‌ویو فعال نیست.');
        return;
      }

      const pc = new RTCPeerConnection({
        iceServers: [{ urls: 'stun:stun.l.google.com:19302' }],
      });
      pcRef.current = pc;

      pc.ontrack = (ev) => {
        const audioEl = remoteAudioRef.current;
        if (!audioEl) return;
        const stream = ev.streams?.[0] ?? new MediaStream([ev.track]);
        audioEl.srcObject = stream;
        void audioEl.play().catch(() => {});
      };

      try {
        try {
          const stream = await navigator.mediaDevices.getUserMedia({ audio: true, video: false });
          if (cancelled) {
            stream.getTracks().forEach((t) => t.stop());
            return;
          }
          localStreamRef.current = stream;
          for (const track of stream.getAudioTracks()) {
            pc.addTrack(track, stream);
          }
          const devices = await navigator.mediaDevices.enumerateDevices().catch(() => []);
          if (!cancelled) {
            setAudioInputs(devices.filter((d) => d.kind === 'audioinput'));
          }
        } catch {
          // Graceful listen-only fallback when microphone hardware is missing or denied
          if (!cancelled) {
            setListenOnly(true);
            setMicMuted(true);
          }
          pc.addTransceiver('audio', { direction: 'recvonly' });
        }

        const offer = await pc.createOffer({ offerToReceiveAudio: true });
        await pc.setLocalDescription(offer);

        await new Promise<void>((resolve) => {
          if (pc.iceGatheringState === 'complete') {
            resolve();
            return;
          }
          const done = () => {
            pc.removeEventListener('icegatheringstatechange', onState);
            resolve();
          };
          const onState = () => {
            if (pc.iceGatheringState === 'complete') done();
          };
          pc.addEventListener('icegatheringstatechange', onState);
          window.setTimeout(done, 1500);
        });

        const sdpOffer = pc.localDescription?.sdp || offer.sdp || '';
        const res = await invoke<RubikaVoiceChatJoinResult>('join_rubika_voice_chat', {
          chatId: vcSession.chat_guid,
          voiceChatId: vcSession.voice_chat_id,
          sdpOffer,
        });

        if (cancelled) return;
        setParticipantsCount(res.participants_count || 1);

        if (res.sdp_answer_data && res.sdp_answer_data.trim().startsWith('v=')) {
          await pc.setRemoteDescription({
            type: 'answer',
            sdp: res.sdp_answer_data,
          });
        }
        setStatus('connected');
      } catch (err) {
        if (!cancelled) {
          setStatus('error');
          setErrorMsg(String(err));
        }
      }
    }

    void connectVoiceChat();

    return () => {
      cancelled = true;
      localStreamRef.current?.getTracks().forEach((t) => t.stop());
      localStreamRef.current = null;
      pcRef.current?.close();
      pcRef.current = null;
    };
  }, [vcSession.chat_guid, vcSession.voice_chat_id]);

  const toggleMic = async () => {
    if (listenOnly) {
      onToast('اتصال در حالت شنونده است؛ میکروفون متصل نیست');
      return;
    }
    const nextMuted = !micMuted;
    setMicMuted(nextMuted);
    localStreamRef.current?.getAudioTracks().forEach((t) => {
      t.enabled = !nextMuted;
    });
    try {
      await invoke('set_rubika_voice_chat_state', {
        chatId: vcSession.chat_guid,
        voiceChatId: vcSession.voice_chat_id,
        action: nextMuted ? 'MuteSelf' : 'UnmuteSelf',
      });
    } catch {
      // keep local track mute even if server RPC fails
    }
  };

  const switchMicDevice = async (deviceId: string) => {
    setSelectedMic(deviceId);
    const pc = pcRef.current;
    if (!pc || !deviceId) return;
    try {
      const nextStream = await navigator.mediaDevices.getUserMedia({
        audio: { deviceId: { exact: deviceId } },
        video: false,
      });
      const nextTrack = nextStream.getAudioTracks()[0];
      const sender = pc.getSenders().find((s) => s.track?.kind === 'audio');
      if (sender && nextTrack) {
        await sender.replaceTrack(nextTrack);
        localStreamRef.current?.getTracks().forEach((t) => t.stop());
        localStreamRef.current = nextStream;
        setListenOnly(false);
        nextTrack.enabled = !micMuted;
        onToast('میکروفون ویس‌چت تغییر یافت');
      }
    } catch (e) {
      onToast(String(e));
    }
  };

  const toggleSpeaker = () => {
    const next = !speakerMuted;
    setSpeakerMuted(next);
    if (remoteAudioRef.current) {
      remoteAudioRef.current.muted = next;
    }
  };

  const handleLeave = async (discard = false) => {
    try {
      await invoke('leave_rubika_voice_chat', {
        chatId: vcSession.chat_guid,
        voiceChatId: vcSession.voice_chat_id,
        discard,
      });
    } catch {
      // ignore leave error
    }
    onEnded();
  };

  const mins = String(Math.floor(elapsed / 60)).padStart(2, '0');
  const secs = String(elapsed % 60).padStart(2, '0');

  return (
    <div className="call-overlay-dock">
      <div className="call-overlay-card">
        <audio ref={remoteAudioRef} autoPlay style={{ display: 'none' }} />

        <div className="call-overlay-top">
          <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
            <div className="call-vc-badge">
              <Radio size={17} />
            </div>
            <div>
              <div style={{ fontWeight: 700, fontSize: '0.9rem' }}>
                {vcSession.title || 'ویس‌چت گروهی روبیکا'}
              </div>
              <div style={{ fontSize: '0.73rem', opacity: 0.78 }}>
                {status === 'connecting' && 'در حال مذاکره WebRTC...'}
                {status === 'connected' && `${mins}:${secs} • ${listenOnly ? 'شنونده' : 'متصل'}`}
                {status === 'error' && 'خطا در اتصال ویس‌چت'}
              </div>
            </div>
          </div>

          <button
            className="call-top-btn"
            onClick={() => void handleLeave(false)}
            title="خروج"
          >
            <PhoneOff size={14} />
          </button>
        </div>

        {status === 'error' && (
          <div style={{ fontSize: '0.75rem', color: '#fecaca', background: 'rgba(239,68,68,0.2)', padding: 8, borderRadius: 8 }}>
            {errorMsg}
          </div>
        )}

        <div className="call-participants-strip">
          <Users size={14} />
          <span>{participantsCount} شرکت‌کننده در گفتگوی صوتی</span>
        </div>

        {showDevices && audioInputs.length > 0 && (
          <div className="call-device-panel">
            <label className="call-device-row">
              <span>میکروفون:</span>
              <select value={selectedMic} onChange={(e) => void switchMicDevice(e.target.value)}>
                <option value="">پیش‌فرض سیستم</option>
                {audioInputs.map((d) => (
                  <option key={d.deviceId} value={d.deviceId}>
                    {d.label || `میکروفون ${d.deviceId.slice(0, 6)}`}
                  </option>
                ))}
              </select>
            </label>
          </div>
        )}

        <div className="call-controls-bar">
          <button
            className={`call-ctrl-btn ${micMuted ? 'muted' : ''}`}
            onClick={() => void toggleMic()}
            title={micMuted ? 'وصل میکروفون' : 'قطع میکروفون'}
          >
            {micMuted ? <MicOff size={18} /> : <Mic size={18} />}
          </button>
          <button
            className={`call-ctrl-btn ${speakerMuted ? 'muted' : ''}`}
            onClick={toggleSpeaker}
            title={speakerMuted ? 'وصل صدا' : 'بی‌صدا کردن'}
          >
            {speakerMuted ? <VolumeX size={18} /> : <Volume2 size={18} />}
          </button>
          <button
            className="call-ctrl-btn"
            onClick={() => setShowDevices((v) => !v)}
            title="انتخاب میکروفون"
          >
            <SlidersHorizontal size={17} />
          </button>
          <button
            className="call-ctrl-btn hangup"
            onClick={() => void handleLeave(false)}
            title="خروج از ویس‌چت"
          >
            <PhoneOff size={18} />
          </button>
        </div>
      </div>
    </div>
  );
}
