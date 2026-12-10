export interface ReactionItem {
  emoji: string;
  count: number;
  me: boolean;
}

export interface ChatMessage {
  id: string;
  sender: string;
  text: string;
  time: string;
  outgoing: boolean;
  status: string;
  reply_to?: string | null;
  reactions: ReactionItem[];
}

export interface ChatDialog {
  id: string;
  title: string;
  category: 'private' | 'group' | 'channel' | 'bot' | string;
  avatar_initials: string;
  avatar_color: string;
  last_message: string;
  last_time: string;
  unread: number;
  pinned?: boolean;
  verified: boolean;
  online: boolean;
  subtitle: string;
  messages: ChatMessage[];
}

export interface AuthStepResponse {
  status: string;
  phone_code_hash?: string | null;
  tmp_session?: string | null;
  display_name?: string | null;
  message: string;
}

export interface BlockedEvent {
  timestamp: string;
  target: string;
  reason: string;
}

export interface PrivacySnapshot {
  blocked_count: number;
  allowed_count: number;
  allowed_hosts: string[];
  blocked_hosts: string[];
  suppressed_methods: string[];
  recent_blocks: BlockedEvent[];
  ghost_mode: boolean;
  strip_fingerprints: boolean;
}

export interface AppPreferences {
  accent_color: string;
  bubble_theme: 'brand' | 'classic' | 'slate' | 'sepia' | 'forest' | string;
  wallpaper: string;
  wallpaper_opacity: number;
  wallpaper_seed: number;
  wallpaper_scale: number;
  wallpaper_color: string;
  wallpaper_bg: string;
  font_family: 'vazirmatn' | 'system' | 'rounded' | 'mono' | string;
  font_size: number;
  bubble_radius: number;
  compact_mode: boolean;
  animations_enabled: boolean;
  show_hover_tools: boolean;
  show_titlebar_status: boolean;
  privacy_blur: boolean;
  guard_links: boolean;
  auto_lock_mins: number;
  send_on_enter: boolean;
  sound_enabled: boolean;
}

export interface StoredSession {
  mode: string;
  phone: string;
  display_name?: string | null;
  user_guid?: string | null;
  device_hash_hex: string;
  ghost_mode: boolean;
  strip_fingerprints: boolean;
  has_pin: boolean;
  theme: string;
  prefs: AppPreferences;
}
