import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Hand, Mic, MicOff, PhoneOff, Radio, Users } from 'lucide-react';
import type { RubikaVoiceChatJoinResult, RubikaVoiceChatSession } from '../types';

interface Props {
  vcSession: RubikaVoiceChatSession;
  onEnded: () => void;
  onToast: (msg: string) => void;
}

export function RubikaVoiceChatOverlay({ vcSession, onEnded, onToast }: Props) {
  const [statusText, setStatusText] = useState('در حال برقراری ارتباط WebRTC با روبیکا...');
  const [micEnabled, setMicEnabled] = useState(false);
  const [participantsCount, setParticipantsCount] = useState(vcSession.participants_count || 1);
  const [elapsed, setElapsed] = useState(0);

  const pcRef = useRef<RTCPeerConnection | null>(null);
  const streamRef = useRef<MediaStream | null>(null);
  const audioRef = useRef<HTMLAudioElement | null>(null);

  useEffect(() => {
    const start = Date.now();
    const timer = setInterval(() => setElapsed(Math.floor((Date.now() - start) / 1000)), 1000);
    return () => clearInterval(timer);
  }, [vcSession.voice_chat_id]);

  useEffect(() => {
    let cancelled = false;
    const pc = new RTCPeerConnection();
    pcRef.current = pc;

    pc.ontrack = (ev) => {
      if (audioRef.current && ev.streams[0]) {
        audioRef.current.srcObject = ev.streams[0];
        void audioRef.current.play().catch(() => {});
      }
    };

    pc.oniceconnectionstatechange = () => {
      if (cancelled) return;
      if (pc.iceConnectionState === 'connected' || pc.iceConnectionState === 'completed') {
        setStatusText('متصل به ویس‌چت زنده روبیکا');
      } else if (pc.iceConnectionState === 'failed' || pc.iceConnectionState === 'disconnected') {
        setStatusText('ارتباط WebRTC قطع شد');
      }
    };

    (async () => {
      try {
        try {
          const stream = await navigator.mediaDevices.getUserMedia({ audio: true, video: false });
          if (cancelled) {
            stream.getTracks().forEach((t) => t.stop());
            return;
          }
          streamRef.current = stream;
          stream.getAudioTracks().forEach((track) => {
            track.enabled = false;
            pc.addTrack(track, stream);
          });
        } catch {
          pc.addTransceiver('audio', { direction: 'recvonly' });
        }

        const offer = await pc.createOffer({
          offerToReceiveAudio: true,
          offerToReceiveVideo: false,
          iceRestart: true,
        });
        await pc.setLocalDescription(offer);

        const res = await invoke<RubikaVoiceChatJoinResult>('join_rubika_voice_chat', {
          chatId: vcSession.chat_guid,
          voiceChatId: vcSession.voice_chat_id,
          sdpOffer: offer.sdp || '',
        });
        if (cancelled) return;

        setParticipantsCount(res.participants_count || 1);
        await pc.setRemoteDescription({ type: 'answer', sdp: res.sdp_answer_data });
        setStatusText('متصل به ویس‌چت زنده روبیکا');
      } catch (err) {
        if (!cancelled) {
          setStatusText(`خطای اتصال صوتی: ${String(err).slice(0, 72)}`);
        }
      }
    })();

    return () => {
      cancelled = true;
      streamRef.current?.getTracks().forEach((t) => t.stop());
      pc.close();
      pcRef.current = null;
    };
  }, [vcSession.chat_guid, vcSession.voice_chat_id]);

  const toggleMic = async () => {
    const next = !micEnabled;
    if (!streamRef.current) {
      onToast('میکروفون فعال در دسترس نیست (حالت شنود)');
      return;
    }
    try {
      await invoke('set_rubika_voice_chat_state', {
        chatId: vcSession.chat_guid,
        voiceChatId: vcSession.voice_chat_id,
        action: next ? 'Unmute' : 'Mute',
      });
      streamRef.current.getAudioTracks().forEach((t) => {
        t.enabled = next;
      });
      setMicEnabled(next);
    } catch (err) {
      onToast(String(err));
    }
  };

  const requestSpeak = async () => {
    try {
      await invoke('set_rubika_voice_chat_state', {
        chatId: vcSession.chat_guid,
        voiceChatId: vcSession.voice_chat_id,
        action: 'RequestSpeak',
      });
      onToast('درخواست صحبت ارسال شد');
    } catch (err) {
      onToast(String(err));
    }
  };

  const handleLeave = async () => {
    try {
      await invoke('leave_rubika_voice_chat', {
        chatId: vcSession.chat_guid,
        voiceChatId: vcSession.voice_chat_id,
        discard: false,
      });
    } catch {
      // ignore
    }
    onEnded();
  };

  const clock = `${String(Math.floor(elapsed / 60)).padStart(2, '0')}:${String(elapsed % 60).padStart(2, '0')}`;

  return (
    <div className="call-overlay-dock">
      <div className="call-overlay-card">
        <div className="call-overlay-top">
          <div>
            <div style={{ fontWeight: 800, fontSize: '0.96rem', display: 'flex', alignItems: 'center', gap: 6 }}>
              <Radio size={15} color="#38bdf8" />
              <span>{vcSession.title}</span>
            </div>
            <div style={{ fontSize: '0.74rem', color: 'rgba(255,255,255,0.75)', marginTop: 2 }}>
              {statusText} • <span dir="ltr">{clock}</span>
            </div>
          </div>
          <div className="call-participants-strip" style={{ padding: '4px 8px' }}>
            <Users size={13} />
            <span>{participantsCount}</span>
          </div>
        </div>

        <audio ref={audioRef} autoPlay playsInline style={{ display: 'none' }} />

        <div className="call-controls-bar">
          <button
            className={`call-ctrl-btn ${!micEnabled ? 'muted' : ''}`}
            onClick={() => void toggleMic()}
            title={micEnabled ? 'قطع میکروفون' : 'باز کردن میکروفون'}
          >
            {micEnabled ? <Mic size={19} /> : <MicOff size={19} />}
          </button>
          <button
            className="call-ctrl-btn"
            onClick={() => void requestSpeak()}
            title="درخواست صحبت"
          >
            <Hand size={18} />
          </button>
          <button
            className="call-ctrl-btn hangup"
            onClick={() => void handleLeave()}
            title="خروج از ویس‌چت"
          >
            <PhoneOff size={19} />
          </button>
        </div>
      </div>
    </div>
  );
}
