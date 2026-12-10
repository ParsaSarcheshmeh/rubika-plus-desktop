package ir.unofficial.rubikaplus

import android.os.Bundle
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.Send
import androidx.compose.material.icons.rounded.Bookmark
import androidx.compose.material.icons.rounded.Call
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.DoneAll
import androidx.compose.material.icons.rounded.History
import androidx.compose.material.icons.rounded.Palette
import androidx.compose.material.icons.rounded.PushPin
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Shield
import androidx.compose.material.icons.rounded.Verified
import androidx.compose.material.icons.rounded.Videocam
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.launch
import kotlin.math.roundToInt

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        val initialSnapshot = NativeBridge.initCore(filesDir.absolutePath)

        setContent {
            var snapshot by remember { mutableStateOf(initialSnapshot) }

            // Real OS-level FLAG_SECURE screenshot & screen-recording protection
            LaunchedEffect(snapshot.privacy.screenShield) {
                if (snapshot.privacy.screenShield) {
                    window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
                } else {
                    window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
                }
            }

            val palette = ThemeEngine.paletteFor(snapshot.prefs.themeSkin)
            val colorScheme = if (palette.isLight) {
                lightColorScheme(
                    primary = palette.accent,
                    background = palette.bg,
                    surface = palette.surface,
                    onBackground = palette.textPrimary,
                    onSurface = palette.textPrimary,
                )
            } else {
                darkColorScheme(
                    primary = palette.accent,
                    background = palette.bg,
                    surface = palette.surface,
                    onBackground = palette.textPrimary,
                    onSurface = palette.textPrimary,
                )
            }

            CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Rtl) {
                MaterialTheme(colorScheme = colorScheme) {
                    BalePlusRoot(
                        snapshot = snapshot,
                        palette = palette,
                        onUpdate = { snapshot = it },
                    )
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun BalePlusRoot(
    snapshot: CoreSnapshot,
    palette: PlusPalette,
    onUpdate: (CoreSnapshot) -> Unit,
) {
    var activeChatId by remember { mutableStateOf<String?>(null) }
    var searchQuery by remember { mutableStateOf("") }
    var selectedFolder by remember { mutableStateOf("all") }
    var showPrivacySheet by remember { mutableStateOf(false) }
    var showStudioSheet by remember { mutableStateOf(false) }
    var showVaultSheet by remember { mutableStateOf(false) }
    var bossDecoy by remember { mutableStateOf(false) }
    var actionMessage by remember { mutableStateOf<ChatMessage?>(null) }

    val snackbarHostState = remember { SnackbarHostState() }
    val scope = rememberCoroutineScope()
    val toast: (String) -> Unit = { msg ->
        scope.launch { snackbarHostState.showSnackbar(msg) }
    }

    BackHandler(enabled = activeChatId != null || bossDecoy) {
        if (bossDecoy) bossDecoy = false else activeChatId = null
    }

    if (bossDecoy) {
        BossDecoyOverlay(onUnlock = { bossDecoy = false })
        return
    }

    val fast = snapshot.prefs.fastMotion
    val animDuration = if (fast) 160 else 280

    Box(modifier = Modifier.fillMaxSize().background(palette.bg)) {
        LivingCanvasBackground(
            wallpaper = snapshot.prefs.wallpaper,
            palette = palette,
        )

        AnimatedContent(
            targetState = activeChatId,
            transitionSpec = {
                if (targetState != null) {
                    (slideInHorizontally(tween(animDuration)) { -it / 3 } + fadeIn(tween(animDuration))) togetherWith
                        (slideOutHorizontally(tween(animDuration)) { it / 5 } + fadeOut(tween(animDuration)))
                } else {
                    (slideInHorizontally(tween(animDuration)) { it / 5 } + fadeIn(tween(animDuration))) togetherWith
                        (slideOutHorizontally(tween(animDuration)) { -it / 3 } + fadeOut(tween(animDuration)))
                }
            },
            label = "nav-transition",
        ) { chatId ->
            if (chatId == null) {
                ChatListScreen(
                    snapshot = snapshot,
                    palette = palette,
                    searchQuery = searchQuery,
                    selectedFolder = selectedFolder,
                    onSearchChange = { searchQuery = it },
                    onFolderChange = { selectedFolder = it },
                    onOpenChat = { activeChatId = it },
                    onOpenPrivacy = { showPrivacySheet = true },
                    onOpenStudio = { showStudioSheet = true },
                    onQuickMeet = {
                        val firstId = snapshot.dialogs.firstOrNull()?.id ?: "chat-1"
                        onUpdate(NativeBridge.startMeet(firstId, true))
                        toast("اتاق ملاقات بومی باز شد — حباب شناور فعال است")
                    },
                )
            } else {
                val dialog = snapshot.dialogs.find { it.id == chatId }
                if (dialog != null) {
                    ConversationScreen(
                        dialog = dialog,
                        snapshot = snapshot,
                        palette = palette,
                        onBack = { activeChatId = null },
                        onSend = { text, replyTo ->
                            onUpdate(NativeBridge.sendMessage(dialog.id, text, replyTo.orEmpty()))
                        },
                        onStartMeet = { video ->
                            onUpdate(NativeBridge.startMeet(dialog.id, video))
                            toast(if (video) "ملاقات تصویری بومی آغاز شد" else "تماس صوتی امن آغاز شد")
                        },
                        onOpenVault = { showVaultSheet = true },
                        onOpenPrivacy = { showPrivacySheet = true },
                        onLongPressMessage = { actionMessage = it },
                    )
                }
            }
        }

        // Draggable Floating Meet PIP Bubble over all screens
        FloatingMeetBubbleOverlay(
            meet = snapshot.activeMeet,
            palette = palette,
            fastMotion = fast,
            onToggleMute = { onUpdate(NativeBridge.meetAction("mute")) },
            onToggleVideo = { onUpdate(NativeBridge.meetAction("video")) },
            onEndMeet = {
                onUpdate(NativeBridge.meetAction("end"))
                toast("ملاقات پایان یافت")
            },
            onToast = toast,
        )

        SnackbarHost(
            hostState = snackbarHostState,
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .navigationBarsPadding()
                .padding(bottom = 78.dp),
        )
    }

    if (showPrivacySheet) {
        PrivacyHubSheet(
            snapshot = snapshot,
            palette = palette,
            onDismiss = { showPrivacySheet = false },
            onToggleFlag = { key, enabled ->
                onUpdate(NativeBridge.setPrivacyFlag(key, enabled))
            },
            onRotateHash = {
                onUpdate(NativeBridge.meetAction("rotate_hash"))
                toast("شناسه ناشناس دستگاه تغییر یافت")
            },
            onEnableBossDecoy = { bossDecoy = true },
            onPanicWipe = {
                onUpdate(NativeBridge.meetAction("wipe"))
                activeChatId = null
                toast("پاکسازی اضطراری کامل انجام شد")
            },
        )
    }

    if (showStudioSheet) {
        CustomizationStudioSheet(
            prefs = snapshot.prefs,
            palette = palette,
            onDismiss = { showStudioSheet = false },
            onSetPref = { key, value ->
                onUpdate(NativeBridge.setPref(key, value))
            },
        )
    }

    if (showVaultSheet && activeChatId != null) {
        val dlg = snapshot.dialogs.find { it.id == activeChatId }
        ModalBottomSheet(
            onDismissRequest = { showVaultSheet = false },
            containerColor = palette.surface,
            contentColor = palette.textPrimary,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 20.dp, vertical = 12.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text("گاوصندوق ضدحذف (Anti-Delete Vault)", fontSize = 17.sp, fontWeight = FontWeight.Bold)
                val deleted = dlg?.deletedArchive.orEmpty()
                if (deleted.isEmpty()) {
                    Text("هنوز پیام حذف‌شده‌ای در این گفتگو ثبت نشده است.", color = palette.textMuted, fontSize = 13.sp)
                } else {
                    deleted.forEach { m ->
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(14.dp))
                                .background(palette.surfaceElevated)
                                .padding(12.dp)
                        ) {
                            Text("${m.sender} • ${m.time}", fontSize = 11.sp, color = palette.accentGlow)
                            Spacer(Modifier.height(4.dp))
                            Text(m.text, fontSize = 13.sp, color = palette.textPrimary)
                        }
                    }
                }
                Spacer(Modifier.height(18.dp))
            }
        }
    }

    if (actionMessage != null && activeChatId != null) {
        val msg = actionMessage!!
        val cid = activeChatId!!
        ModalBottomSheet(
            onDismissRequest = { actionMessage = null },
            containerColor = palette.surface,
            contentColor = palette.textPrimary,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 20.dp, vertical = 12.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceEvenly,
                ) {
                    listOf("❤️", "🔥", "👍", "👏", "😂", "🛡️").forEach { emoji ->
                        Surface(
                            color = palette.surfaceElevated,
                            shape = CircleShape,
                            modifier = Modifier
                                .size(44.dp)
                                .clickable {
                                    onUpdate(NativeBridge.toggleReaction(cid, msg.id, emoji))
                                    actionMessage = null
                                },
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Text(emoji, fontSize = 20.sp)
                            }
                        }
                    }
                }
                Surface(
                    color = palette.surfaceElevated,
                    shape = RoundedCornerShape(14.dp),
                    modifier = Modifier
                        .fillMaxWidth()
                        .clickable {
                            onUpdate(NativeBridge.toggleBookmark(cid, msg.id))
                            actionMessage = null
                            toast(if (msg.bookmarked) "از نشان‌شده‌ها حذف شد" else "پیام نشان شد")
                        },
                ) {
                    Row(
                        modifier = Modifier.padding(14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Icon(Icons.Rounded.Bookmark, contentDescription = null, tint = palette.accent)
                        Text(if (msg.bookmarked) "حذف از نشان‌شده‌ها" else "ذخیره در پیام‌های نشان‌شده", fontSize = 14.sp)
                    }
                }
                Spacer(Modifier.height(14.dp))
            }
        }
    }
}

@Composable
private fun ChatListScreen(
    snapshot: CoreSnapshot,
    palette: PlusPalette,
    searchQuery: String,
    selectedFolder: String,
    onSearchChange: (String) -> Unit,
    onFolderChange: (String) -> Unit,
    onOpenChat: (String) -> Unit,
    onOpenPrivacy: () -> Unit,
    onOpenStudio: () -> Unit,
    onQuickMeet: () -> Unit,
) {
    val folders = listOf(
        "all" to "همه",
        "unread" to "خوانده‌نشده",
        "favorites" to "علاقه‌مندی",
        "group" to "گروه‌ها",
        "channel" to "کانال‌ها",
    )

    val filtered = remember(snapshot.dialogs, searchQuery, selectedFolder) {
        snapshot.dialogs.filter { d ->
            val matchFolder = when (selectedFolder) {
                "unread" -> d.unread > 0
                "favorites" -> d.favorite
                "group" -> d.category == "group"
                "channel" -> d.category == "channel"
                else -> true
            }
            val matchQuery = searchQuery.isBlank() ||
                d.title.contains(searchQuery, ignoreCase = true) ||
                d.lastMessage.contains(searchQuery, ignoreCase = true)
            matchFolder && matchQuery
        }
    }

    Box(modifier = Modifier.fillMaxSize()) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .statusBarsPadding()
                .navigationBarsPadding(),
        ) {
            // Top bar
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 10.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    BrandEmblem(iconStyle = snapshot.prefs.appIcon, palette = palette, size = 38.dp)
                    Column {
                        Text(
                            text = "روبیکا پلاس",
                            color = palette.textPrimary,
                            fontSize = 19.sp,
                            fontWeight = FontWeight.ExtraBold,
                        )
                        Text(
                            text = if (snapshot.privacy.ghostMode) "حالت روح فعال • بومی Rust" else "بومی Kotlin + Rust",
                            color = palette.accentGlow,
                            fontSize = 11.sp,
                        )
                    }
                }

                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    // Live Privacy Shield Pill
                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(20.dp))
                            .background(palette.accentSoft)
                            .border(1.dp, palette.accent.copy(alpha = 0.45f), RoundedCornerShape(20.dp))
                            .clickable(onClick = onOpenPrivacy)
                            .padding(horizontal = 10.dp, vertical = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        Icon(Icons.Rounded.Shield, contentDescription = "Privacy", tint = palette.accentGlow, modifier = Modifier.size(15.dp))
                        Text("${snapshot.privacy.blockedCount}", color = palette.accentGlow, fontSize = 12.sp, fontWeight = FontWeight.Bold)
                    }

                    IconButton(
                        onClick = onOpenStudio,
                        modifier = Modifier
                            .size(38.dp)
                            .clip(CircleShape)
                            .background(palette.surfaceElevated),
                    ) {
                        Icon(Icons.Rounded.Palette, contentDescription = "Studio", tint = palette.textPrimary, modifier = Modifier.size(20.dp))
                    }
                }
            }

            // Search bar
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 4.dp)
                    .clip(RoundedCornerShape(18.dp))
                    .background(palette.surfaceGlass)
                    .border(1.dp, palette.border, RoundedCornerShape(18.dp))
                    .padding(horizontal = 14.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Icon(Icons.Rounded.Search, contentDescription = null, tint = palette.textMuted, modifier = Modifier.size(18.dp))
                Box(modifier = Modifier.weight(1f)) {
                    if (searchQuery.isEmpty()) {
                        Text("جستجو در گفتگوها و پیام‌ها...", color = palette.textMuted, fontSize = 13.sp)
                    }
                    BasicTextField(
                        value = searchQuery,
                        onValueChange = onSearchChange,
                        singleLine = true,
                        textStyle = TextStyle(color = palette.textPrimary, fontSize = 13.sp),
                        cursorBrush = SolidColor(palette.accent),
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
                if (searchQuery.isNotEmpty()) {
                    Icon(
                        Icons.Rounded.Close,
                        contentDescription = "Clear",
                        tint = palette.textMuted,
                        modifier = Modifier.size(18.dp).clickable { onSearchChange("") },
                    )
                }
            }

            // Telegram-style folder tabs
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState())
                    .padding(horizontal = 16.dp, vertical = 8.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                folders.forEach { (id, label) ->
                    val active = selectedFolder == id
                    Surface(
                        color = if (active) palette.accent else palette.surfaceGlass,
                        shape = RoundedCornerShape(16.dp),
                        modifier = Modifier
                            .border(
                                1.dp,
                                if (active) palette.accent else palette.border,
                                RoundedCornerShape(16.dp),
                            )
                            .clickable { onFolderChange(id) },
                    ) {
                        Text(
                            text = label,
                            color = if (active) Color.White else palette.textMuted,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.SemiBold,
                            modifier = Modifier.padding(horizontal = 14.dp, vertical = 7.dp),
                        )
                    }
                }
            }

            // Dialogs list
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(start = 12.dp, end = 12.dp, top = 4.dp, bottom = 92.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                items(filtered, key = { it.id }) { dialog ->
                    DialogRowItem(
                        dialog = dialog,
                        palette = palette,
                        streamerMode = snapshot.privacy.streamerMode,
                        onClick = { onOpenChat(dialog.id) },
                    )
                }
            }
        }

        // Floating Instant Meet FAB
        FloatingActionButton(
            onClick = onQuickMeet,
            containerColor = palette.accent,
            contentColor = Color.White,
            shape = RoundedCornerShape(20.dp),
            modifier = Modifier
                .align(Alignment.BottomStart)
                .navigationBarsPadding()
                .padding(18.dp),
        ) {
            Icon(Icons.Rounded.Videocam, contentDescription = "Start Rubika Plus Meet")
        }
    }
}

@Composable
private fun DialogRowItem(
    dialog: ChatDialog,
    palette: PlusPalette,
    streamerMode: Boolean,
    onClick: () -> Unit,
) {
    val avatarColor = ThemeEngine.parseHexColor(dialog.avatarHex, palette.accent)
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(20.dp))
            .background(palette.surfaceGlass)
            .border(1.dp, palette.border.copy(alpha = 0.6f), RoundedCornerShape(20.dp))
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 11.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Box(modifier = Modifier.size(50.dp)) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .clip(CircleShape)
                    .background(
                        Brush.linearGradient(
                            listOf(avatarColor, avatarColor.copy(alpha = 0.65f))
                        )
                    ),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = dialog.avatarInitials,
                    color = Color.White,
                    fontWeight = FontWeight.Bold,
                    fontSize = 16.sp,
                )
            }
            if (dialog.online) {
                Box(
                    modifier = Modifier
                        .size(13.dp)
                        .align(Alignment.BottomEnd)
                        .clip(CircleShape)
                        .background(palette.success)
                        .border(2.dp, palette.surface, CircleShape)
                )
            }
        }

        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                    modifier = Modifier.weight(1f),
                ) {
                    Text(
                        text = if (streamerMode) "گفتگوی محافظت‌شده" else dialog.title,
                        color = palette.textPrimary,
                        fontWeight = FontWeight.Bold,
                        fontSize = 15.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    if (dialog.verified) {
                        Icon(Icons.Rounded.Verified, contentDescription = null, tint = palette.accentGlow, modifier = Modifier.size(15.dp))
                    }
                    if (dialog.pinned) {
                        Icon(Icons.Rounded.PushPin, contentDescription = null, tint = palette.textMuted, modifier = Modifier.size(13.dp))
                    }
                }
                Text(dialog.lastTime, color = palette.textMuted, fontSize = 11.sp)
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = if (streamerMode) "••••••••••••" else dialog.lastMessage,
                    color = palette.textMuted,
                    fontSize = 13.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
                if (dialog.unread > 0) {
                    Spacer(Modifier.width(8.dp))
                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(12.dp))
                            .background(palette.accent)
                            .padding(horizontal = 7.dp, vertical = 2.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text("${dialog.unread}", color = Color.White, fontSize = 11.sp, fontWeight = FontWeight.Bold)
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun ConversationScreen(
    dialog: ChatDialog,
    snapshot: CoreSnapshot,
    palette: PlusPalette,
    onBack: () -> Unit,
    onSend: (String, String?) -> Unit,
    onStartMeet: (Boolean) -> Unit,
    onOpenVault: () -> Unit,
    onOpenPrivacy: () -> Unit,
    onLongPressMessage: (ChatMessage) -> Unit,
) {
    var draft by remember { mutableStateOf("") }
    var replyTarget by remember { mutableStateOf<ChatMessage?>(null) }
    val listState = rememberLazyListState()
    val haptic = LocalHapticFeedback.current

    LaunchedEffect(dialog.messages.size) {
        if (dialog.messages.isNotEmpty()) {
            listState.animateScrollToItem(dialog.messages.lastIndex)
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .navigationBarsPadding()
            .imePadding(),
    ) {
        // Peer Header
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(palette.surfaceGlass)
                .border(0.5.dp, palette.border)
                .padding(horizontal = 8.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            IconButton(onClick = onBack) {
                Icon(Icons.AutoMirrored.Rounded.ArrowBack, contentDescription = "Back", tint = palette.textPrimary)
            }
            val avColor = ThemeEngine.parseHexColor(dialog.avatarHex, palette.accent)
            Box(
                modifier = Modifier
                    .size(40.dp)
                    .clip(CircleShape)
                    .background(avColor),
                contentAlignment = Alignment.Center,
            ) {
                Text(dialog.avatarInitials, color = Color.White, fontWeight = FontWeight.Bold)
            }
            Column(modifier = Modifier.weight(1f)) {
                Text(dialog.title, color = palette.textPrimary, fontWeight = FontWeight.Bold, fontSize = 15.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text(dialog.subtitle, color = palette.accentGlow, fontSize = 11.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            IconButton(onClick = { onStartMeet(false) }) {
                Icon(Icons.Rounded.Call, contentDescription = "Voice Call", tint = palette.textPrimary, modifier = Modifier.size(20.dp))
            }
            IconButton(onClick = { onStartMeet(true) }) {
                Icon(Icons.Rounded.Videocam, contentDescription = "Bale Meet", tint = palette.accentGlow, modifier = Modifier.size(22.dp))
            }
            IconButton(onClick = onOpenVault) {
                Icon(Icons.Rounded.History, contentDescription = "Anti-Delete Vault", tint = palette.textMuted, modifier = Modifier.size(20.dp))
            }
            IconButton(onClick = onOpenPrivacy) {
                Icon(Icons.Rounded.Shield, contentDescription = "Privacy", tint = palette.accent, modifier = Modifier.size(20.dp))
            }
        }

        // Messages list with swipe-to-reply
        LazyColumn(
            state = listState,
            modifier = Modifier.weight(1f).fillMaxWidth(),
            contentPadding = PaddingValues(horizontal = 12.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            items(dialog.messages, key = { it.id }) { msg ->
                var dragX by remember { mutableFloatStateOf(0f) }
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .offset { IntOffset(dragX.roundToInt(), 0) }
                        .pointerInput(msg.id) {
                            detectHorizontalDragGestures(
                                onDragEnd = {
                                    if (kotlin.math.abs(dragX) > 64f) {
                                        haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                                        replyTarget = msg
                                    }
                                    dragX = 0f
                                },
                                onDragCancel = { dragX = 0f },
                                onHorizontalDrag = { _, dragAmount ->
                                    dragX = (dragX + dragAmount * 0.45f).coerceIn(-96f, 96f)
                                },
                            )
                        },
                    horizontalArrangement = if (msg.outgoing) Arrangement.End else Arrangement.Start,
                ) {
                    val radius = snapshot.prefs.bubbleRadius.dp
                    val shape = RoundedCornerShape(
                        topStart = radius,
                        topEnd = radius,
                        bottomStart = if (msg.outgoing) radius else 6.dp,
                        bottomEnd = if (msg.outgoing) 6.dp else radius,
                    )
                    Column(
                        modifier = Modifier
                            .widthIn(max = 296.dp)
                            .clip(shape)
                            .then(
                                if (msg.outgoing) {
                                    Modifier.background(
                                        Brush.linearGradient(listOf(palette.bubbleOutTop, palette.bubbleOutBottom))
                                    )
                                } else {
                                    Modifier
                                        .background(palette.bubbleIn)
                                        .border(0.8.dp, palette.border, shape)
                                }
                            )
                            .combinedClickable(
                                onClick = {},
                                onLongClick = {
                                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                                    onLongPressMessage(msg)
                                },
                            )
                            .padding(horizontal = 13.dp, vertical = 9.dp),
                        verticalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        if (!msg.outgoing) {
                            Text(msg.sender, fontSize = 11.sp, fontWeight = FontWeight.Bold, color = palette.accentGlow)
                        }
                        if (!msg.replyTo.isNullOrBlank()) {
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(10.dp))
                                    .background(Color.Black.copy(alpha = 0.16f))
                                    .padding(horizontal = 8.dp, vertical = 4.dp)
                            ) {
                                Text(
                                    text = "پاسخ: ${msg.replyTo}",
                                    fontSize = 11.sp,
                                    color = if (msg.outgoing) palette.bubbleOutText.copy(alpha = 0.85f) else palette.accentGlow,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }
                        Text(
                            text = msg.text,
                            fontSize = 14.sp,
                            color = if (msg.outgoing) palette.bubbleOutText else palette.textPrimary,
                            lineHeight = 20.sp,
                        )

                        if (msg.reactions.isNotEmpty()) {
                            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                msg.reactions.forEach { rx ->
                                    Surface(
                                        color = if (rx.me) palette.accent.copy(alpha = 0.35f) else Color.Black.copy(alpha = 0.18f),
                                        shape = RoundedCornerShape(10.dp),
                                    ) {
                                        Text(
                                            text = "${rx.emoji} ${rx.count}",
                                            fontSize = 11.sp,
                                            color = if (msg.outgoing) Color.White else palette.textPrimary,
                                            modifier = Modifier.padding(horizontal = 6.dp, vertical = 2.dp),
                                        )
                                    }
                                }
                            }
                        }

                        Row(
                            modifier = Modifier.align(Alignment.End),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            if (msg.bookmarked) {
                                Icon(Icons.Rounded.Bookmark, contentDescription = null, tint = palette.warning, modifier = Modifier.size(12.dp))
                            }
                            if (msg.views != null) {
                                Text("👁 ${msg.views}", fontSize = 10.sp, color = palette.textMuted)
                            }
                            Text(
                                text = msg.time,
                                fontSize = 10.sp,
                                color = if (msg.outgoing) palette.bubbleOutText.copy(alpha = 0.72f) else palette.textMuted,
                            )
                            if (msg.outgoing) {
                                Icon(
                                    Icons.Rounded.DoneAll,
                                    contentDescription = null,
                                    tint = if (msg.read) palette.accentGlow else palette.bubbleOutText.copy(alpha = 0.6f),
                                    modifier = Modifier.size(14.dp),
                                )
                            }
                        }
                    }
                }
            }
        }

        // Reply preview bar
        AnimatedVisibility(visible = replyTarget != null) {
            val rep = replyTarget
            if (rep != null) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(palette.surfaceElevated)
                        .padding(horizontal = 14.dp, vertical = 7.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text("پاسخ به ${rep.sender}", fontSize = 11.sp, fontWeight = FontWeight.Bold, color = palette.accentGlow)
                        Text(rep.text, fontSize = 12.sp, color = palette.textMuted, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    }
                    IconButton(onClick = { replyTarget = null }, modifier = Modifier.size(26.dp)) {
                        Icon(Icons.Rounded.Close, contentDescription = null, tint = palette.textMuted, modifier = Modifier.size(16.dp))
                    }
                }
            }
        }

        // Composer bar
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(palette.surfaceGlass)
                .border(0.5.dp, palette.border)
                .padding(horizontal = 12.dp, vertical = 9.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            if (snapshot.privacy.stripExif) {
                Surface(color = palette.accentSoft, shape = RoundedCornerShape(10.dp)) {
                    Text("EXIF پاک", color = palette.accentGlow, fontSize = 10.sp, modifier = Modifier.padding(horizontal = 7.dp, vertical = 4.dp))
                }
            }
            Box(
                modifier = Modifier
                    .weight(1f)
                    .clip(RoundedCornerShape(22.dp))
                    .background(palette.surfaceElevated)
                    .padding(horizontal = 14.dp, vertical = 10.dp),
            ) {
                if (draft.isEmpty()) {
                    Text("پیام امن خود را بنویسید...", color = palette.textMuted, fontSize = 14.sp)
                }
                BasicTextField(
                    value = draft,
                    onValueChange = { draft = it },
                    textStyle = TextStyle(color = palette.textPrimary, fontSize = 14.sp),
                    cursorBrush = SolidColor(palette.accent),
                    modifier = Modifier.fillMaxWidth(),
                )
            }
            IconButton(
                onClick = {
                    if (draft.isNotBlank()) {
                        onSend(draft, replyTarget?.text)
                        draft = ""
                        replyTarget = null
                    }
                },
                modifier = Modifier
                    .size(42.dp)
                    .clip(CircleShape)
                    .background(palette.accent),
            ) {
                Icon(Icons.AutoMirrored.Rounded.Send, contentDescription = "Send", tint = Color.White, modifier = Modifier.size(20.dp))
            }
        }
    }
}
