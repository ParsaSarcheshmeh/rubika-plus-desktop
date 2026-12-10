package ir.unofficial.rubikaplus

import org.json.JSONArray
import org.json.JSONObject

data class BlockedEvent(
    val timestamp: String,
    val target: String,
    val reason: String,
)

data class PrivacyState(
    val blockedCount: Long,
    val allowedCount: Long,
    val ghostMode: Boolean,
    val stripFingerprints: Boolean,
    val stripExif: Boolean,
    val exifStrippedCount: Long,
    val antiDelete: Boolean,
    val streamerMode: Boolean,
    val screenShield: Boolean,
    val recentBlocks: List<BlockedEvent>,
)

data class ReactionItem(
    val emoji: String,
    val count: Int,
    val me: Boolean,
)

data class ChatMessage(
    val id: String,
    val sender: String,
    val text: String,
    val time: String,
    val outgoing: Boolean,
    val read: Boolean,
    val replyTo: String?,
    val reactions: List<ReactionItem>,
    val bookmarked: Boolean,
    val editedPrevious: String?,
    val views: String?,
)

data class ChatDialog(
    val id: String,
    val title: String,
    val subtitle: String,
    val category: String,
    val handle: String,
    val avatarInitials: String,
    val avatarHex: String,
    val lastMessage: String,
    val lastTime: String,
    val unread: Int,
    val pinned: Boolean,
    val favorite: Boolean,
    val muted: Boolean,
    val verified: Boolean,
    val online: Boolean,
    val localNote: String,
    val messages: List<ChatMessage>,
    val deletedArchive: List<ChatMessage>,
)

data class MeetSession(
    val callId: String,
    val roomTitle: String,
    val chatId: String,
    val joinUrl: String,
    val video: Boolean,
    val muted: Boolean,
    val participants: Int,
    val startedAt: String,
)

data class UserPrefs(
    val themeSkin: String,
    val appIcon: String,
    val wallpaper: String,
    val fastMotion: Boolean,
    val fontScale: Float,
    val bubbleRadius: Int,
)

data class CoreSnapshot(
    val brand: String,
    val deviceHash: String,
    val privacy: PrivacyState,
    val prefs: UserPrefs,
    val dialogs: List<ChatDialog>,
    val activeMeet: MeetSession?,
)

object NativeBridge {
    init {
        System.loadLibrary("rubika_plus_core")
    }

    external fun nativeInit(dataDir: String): String
    external fun nativeGetSnapshot(): String
    external fun nativeSendMessage(chatId: String, text: String, replyTo: String): String
    external fun nativeToggleReaction(chatId: String, msgId: String, emoji: String): String
    external fun nativeToggleBookmark(chatId: String, msgId: String): String
    external fun nativeSetPrivacyFlag(key: String, enabled: Boolean): String
    external fun nativeSetPref(key: String, value: String): String
    external fun nativeStartMeet(chatId: String, video: Boolean): String
    external fun nativeMeetAction(action: String): String

    fun initCore(dataDir: String): CoreSnapshot = parseSnapshot(nativeInit(dataDir))
    fun getSnapshot(): CoreSnapshot = parseSnapshot(nativeGetSnapshot())
    fun sendMessage(chatId: String, text: String, replyTo: String = ""): CoreSnapshot =
        parseSnapshot(nativeSendMessage(chatId, text, replyTo))

    fun toggleReaction(chatId: String, msgId: String, emoji: String): CoreSnapshot =
        parseSnapshot(nativeToggleReaction(chatId, msgId, emoji))

    fun toggleBookmark(chatId: String, msgId: String): CoreSnapshot =
        parseSnapshot(nativeToggleBookmark(chatId, msgId))

    fun setPrivacyFlag(key: String, enabled: Boolean): CoreSnapshot =
        parseSnapshot(nativeSetPrivacyFlag(key, enabled))

    fun setPref(key: String, value: String): CoreSnapshot =
        parseSnapshot(nativeSetPref(key, value))

    fun startMeet(chatId: String, video: Boolean): CoreSnapshot =
        parseSnapshot(nativeStartMeet(chatId, video))

    fun meetAction(action: String): CoreSnapshot =
        parseSnapshot(nativeMeetAction(action))

    private fun parseSnapshot(raw: String): CoreSnapshot {
        val root = JSONObject(raw)
        val priv = root.getJSONObject("privacy")
        val recentArr = priv.optJSONArray("recent_blocks") ?: JSONArray()
        val recent = buildList {
            for (i in 0 until recentArr.length()) {
                val o = recentArr.getJSONObject(i)
                add(
                    BlockedEvent(
                        timestamp = o.optString("timestamp"),
                        target = o.optString("target"),
                        reason = o.optString("reason"),
                    )
                )
            }
        }
        val privacy = PrivacyState(
            blockedCount = priv.optLong("blocked_count"),
            allowedCount = priv.optLong("allowed_count"),
            ghostMode = priv.optBoolean("ghost_mode"),
            stripFingerprints = priv.optBoolean("strip_fingerprints"),
            stripExif = priv.optBoolean("strip_exif"),
            exifStrippedCount = priv.optLong("exif_stripped_count"),
            antiDelete = priv.optBoolean("anti_delete"),
            streamerMode = priv.optBoolean("streamer_mode"),
            screenShield = priv.optBoolean("screen_shield"),
            recentBlocks = recent,
        )

        val pr = root.getJSONObject("prefs")
        val prefs = UserPrefs(
            themeSkin = pr.optString("theme_skin", "liquid_glass"),
            appIcon = pr.optString("app_icon", "jewel"),
            wallpaper = pr.optString("wallpaper", "caspian_aurora"),
            fastMotion = pr.optBoolean("fast_motion", true),
            fontScale = pr.optDouble("font_scale", 1.0).toFloat(),
            bubbleRadius = pr.optInt("bubble_radius", 18),
        )

        val dialogsArr = root.optJSONArray("dialogs") ?: JSONArray()
        val dialogs = buildList {
            for (i in 0 until dialogsArr.length()) {
                val d = dialogsArr.getJSONObject(i)
                add(
                    ChatDialog(
                        id = d.optString("id"),
                        title = d.optString("title"),
                        subtitle = d.optString("subtitle"),
                        category = d.optString("category", "private"),
                        handle = d.optString("handle"),
                        avatarInitials = d.optString("avatar_initials"),
                        avatarHex = d.optString("avatar_hex", "#10B981"),
                        lastMessage = d.optString("last_message"),
                        lastTime = d.optString("last_time"),
                        unread = d.optInt("unread"),
                        pinned = d.optBoolean("pinned"),
                        favorite = d.optBoolean("favorite"),
                        muted = d.optBoolean("muted"),
                        verified = d.optBoolean("verified"),
                        online = d.optBoolean("online"),
                        localNote = d.optString("local_note"),
                        messages = parseMessages(d.optJSONArray("messages")),
                        deletedArchive = parseMessages(d.optJSONArray("deleted_archive")),
                    )
                )
            }
        }

        val meetObj = root.optJSONObject("active_meet")
        val meet = if (meetObj != null) {
            MeetSession(
                callId = meetObj.optString("call_id"),
                roomTitle = meetObj.optString("room_title"),
                chatId = meetObj.optString("chat_id"),
                joinUrl = meetObj.optString("join_url"),
                video = meetObj.optBoolean("video"),
                muted = meetObj.optBoolean("muted"),
                participants = meetObj.optInt("participants", 2),
                startedAt = meetObj.optString("started_at"),
            )
        } else null

        return CoreSnapshot(
            brand = root.optString("brand", "bale"),
            deviceHash = root.optString("device_hash"),
            privacy = privacy,
            prefs = prefs,
            dialogs = dialogs,
            activeMeet = meet,
        )
    }

    private fun parseMessages(arr: JSONArray?): List<ChatMessage> {
        if (arr == null) return emptyList()
        return buildList {
            for (i in 0 until arr.length()) {
                val m = arr.getJSONObject(i)
                val rxArr = m.optJSONArray("reactions") ?: JSONArray()
                val reactions = buildList {
                    for (j in 0 until rxArr.length()) {
                        val r = rxArr.getJSONObject(j)
                        add(
                            ReactionItem(
                                emoji = r.optString("emoji"),
                                count = r.optInt("count"),
                                me = r.optBoolean("me"),
                            )
                        )
                    }
                }
                add(
                    ChatMessage(
                        id = m.optString("id"),
                        sender = m.optString("sender"),
                        text = m.optString("text"),
                        time = m.optString("time"),
                        outgoing = m.optBoolean("outgoing"),
                        read = m.optBoolean("read"),
                        replyTo = if (m.isNull("reply_to")) null else m.optString("reply_to"),
                        reactions = reactions,
                        bookmarked = m.optBoolean("bookmarked"),
                        editedPrevious = if (m.isNull("edited_previous")) null else m.optString("edited_previous"),
                        views = if (m.isNull("views")) null else m.optString("views"),
                    )
                )
            }
        }
    }
}
