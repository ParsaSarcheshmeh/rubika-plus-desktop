package ir.unofficial.rubikaplus

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.DeleteForever
import androidx.compose.material.icons.rounded.Fingerprint
import androidx.compose.material.icons.rounded.Palette
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Security
import androidx.compose.material.icons.rounded.Shield
import androidx.compose.material.icons.rounded.VisibilityOff
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PrivacyHubSheet(
    snapshot: CoreSnapshot,
    palette: PlusPalette,
    onDismiss: () -> Unit,
    onToggleFlag: (String, Boolean) -> Unit,
    onRotateHash: () -> Unit,
    onEnableBossDecoy: () -> Unit,
    onPanicWipe: () -> Unit,
) {
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = palette.surface,
        contentColor = palette.textPrimary,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Box(
                    modifier = Modifier
                        .size(42.dp)
                        .clip(RoundedCornerShape(14.dp))
                        .background(palette.accentSoft),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Rounded.Shield, contentDescription = null, tint = palette.accentGlow)
                }
                Column {
                    Text("مرکز حریم خصوصی سیگنال‌طور", fontSize = 18.sp, fontWeight = FontWeight.Bold, color = palette.textPrimary)
                    Text(
                        "هسته بومی Rust • ${snapshot.privacy.blockedCount} تله‌متری مسدود شده",
                        fontSize = 12.sp,
                        color = palette.accentGlow,
                    )
                }
            }

            // Device identity pill
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(16.dp))
                    .background(palette.surfaceElevated)
                    .padding(horizontal = 14.dp, vertical = 10.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Icon(Icons.Rounded.Fingerprint, contentDescription = null, tint = palette.accent, modifier = Modifier.size(20.dp))
                    Column {
                        Text("شناسه ناشناس دستگاه", fontSize = 11.sp, color = palette.textMuted)
                        Text(snapshot.deviceHash.take(16), fontSize = 13.sp, fontWeight = FontWeight.Bold, color = palette.textPrimary)
                    }
                }
                OutlinedButton(onClick = onRotateHash, shape = RoundedCornerShape(12.dp)) {
                    Icon(Icons.Rounded.Refresh, contentDescription = null, modifier = Modifier.size(16.dp))
                    Spacer(Modifier.width(4.dp))
                    Text("چرخش", fontSize = 12.sp)
                }
            }

            PrivacySwitchRow(
                title = "حالت روح (Ghost Mode)",
                subtitle = "عدم ارسال تیک خوانده‌شدن و وضعیت در حال تایپ",
                checked = snapshot.privacy.ghostMode,
                palette = palette,
                onCheckedChange = { onToggleFlag("ghost", it) },
            )
            PrivacySwitchRow(
                title = "سپر سخت‌افزاری صفحه (FLAG_SECURE)",
                subtitle = "مسدودسازی اسکرین‌شات و ضبط صفحه در سطح اندروید",
                checked = snapshot.privacy.screenShield,
                palette = palette,
                onCheckedChange = { onToggleFlag("screen_shield", it) },
            )
            PrivacySwitchRow(
                title = "حذف خودکار EXIF و GPS رسانه",
                subtitle = "پاکسازی متادیتای دوربین قبل از ارسال عکس و ویدیو",
                checked = snapshot.privacy.stripExif,
                palette = palette,
                onCheckedChange = { onToggleFlag("exif", it) },
            )
            PrivacySwitchRow(
                title = "گاوصندوق ضدحذف (Anti-Delete Vault)",
                subtitle = "ذخیره محلی پیام‌های حذف‌شده در هر گفتگو",
                checked = snapshot.privacy.antiDelete,
                palette = palette,
                onCheckedChange = { onToggleFlag("antidelete", it) },
            )
            PrivacySwitchRow(
                title = "حالت استریمر (Streamer Privacy)",
                subtitle = "مخفی‌سازی پیش‌نمایش پیام‌ها و شماره‌ها در لیست چت",
                checked = snapshot.privacy.streamerMode,
                palette = palette,
                onCheckedChange = { onToggleFlag("streamer", it) },
            )
            PrivacySwitchRow(
                title = "حذف اثرانگشت شبکه و SDKهای تبلیغاتی",
                subtitle = "فایروال محلی مسدودساز تله‌متری و گزارش‌گر خطا",
                checked = snapshot.privacy.stripFingerprints,
                palette = palette,
                onCheckedChange = { onToggleFlag("fingerprints", it) },
            )

            HorizontalDivider(color = palette.border)

            // Recent firewall blocks
            Text("گزارش زنده فایروال حریم خصوصی", fontSize = 13.sp, fontWeight = FontWeight.Bold, color = palette.textPrimary)
            snapshot.privacy.recentBlocks.take(4).forEach { ev ->
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(12.dp))
                        .background(palette.surfaceElevated)
                        .padding(horizontal = 12.dp, vertical = 8.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(ev.target, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = palette.danger)
                        Text(ev.reason, fontSize = 11.sp, color = palette.textMuted)
                    }
                    Text(ev.timestamp, fontSize = 11.sp, color = palette.textMuted)
                }
            }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 6.dp, bottom = 22.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Button(
                    onClick = {
                        onDismiss()
                        onEnableBossDecoy()
                    },
                    modifier = Modifier.weight(1f),
                    colors = ButtonDefaults.buttonColors(containerColor = palette.surfaceElevated, contentColor = palette.textPrimary),
                    shape = RoundedCornerShape(14.dp),
                ) {
                    Icon(Icons.Rounded.VisibilityOff, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(6.dp))
                    Text("حالت مخفی (Decoy)", fontSize = 12.sp)
                }
                Button(
                    onClick = {
                        onPanicWipe()
                        onDismiss()
                    },
                    modifier = Modifier.weight(1f),
                    colors = ButtonDefaults.buttonColors(containerColor = palette.danger, contentColor = Color.White),
                    shape = RoundedCornerShape(14.dp),
                ) {
                    Icon(Icons.Rounded.DeleteForever, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(6.dp))
                    Text("پاکسازی اضطراری", fontSize = 12.sp)
                }
            }
        }
    }
}

@Composable
private fun PrivacySwitchRow(
    title: String,
    subtitle: String,
    checked: Boolean,
    palette: PlusPalette,
    onCheckedChange: (Boolean) -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(16.dp))
            .background(palette.surfaceElevated)
            .clickable { onCheckedChange(!checked) }
            .padding(horizontal = 14.dp, vertical = 10.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(modifier = Modifier.weight(1f).padding(end = 10.dp)) {
            Text(title, fontSize = 14.sp, fontWeight = FontWeight.SemiBold, color = palette.textPrimary)
            Text(subtitle, fontSize = 11.sp, color = palette.textMuted)
        }
        Switch(
            checked = checked,
            onCheckedChange = onCheckedChange,
            colors = SwitchDefaults.colors(
                checkedThumbColor = Color.White,
                checkedTrackColor = palette.accent,
            ),
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun CustomizationStudioSheet(
    prefs: UserPrefs,
    palette: PlusPalette,
    onDismiss: () -> Unit,
    onSetPref: (String, String) -> Unit,
) {
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = palette.surface,
        contentColor = palette.textPrimary,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Box(
                    modifier = Modifier
                        .size(42.dp)
                        .clip(RoundedCornerShape(14.dp))
                        .background(palette.accentSoft),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Rounded.Palette, contentDescription = null, tint = palette.accentGlow)
                }
                Column {
                    Text("استودیو طراحی و شخصی‌سازی", fontSize = 18.sp, fontWeight = FontWeight.Bold, color = palette.textPrimary)
                    Text("پوسته‌های بومی، آیکون وکتور اختصاصی و پس‌زمینه زنده", fontSize = 12.sp, color = palette.textMuted)
                }
            }

            // 6 Native Skins
            Text("پوسته و رنگ‌بندی بومی", fontSize = 14.sp, fontWeight = FontWeight.Bold, color = palette.textPrimary)
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                ThemeEngine.skins.forEach { skin ->
                    val selected = prefs.themeSkin == skin.id
                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(14.dp))
                            .background(if (selected) palette.accentSoft else palette.surfaceElevated)
                            .border(
                                width = if (selected) 1.6.dp else 1.dp,
                                color = if (selected) palette.accent else palette.border,
                                shape = RoundedCornerShape(14.dp),
                            )
                            .clickable { onSetPref("skin", skin.id) }
                            .padding(horizontal = 12.dp, vertical = 9.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Box(
                            modifier = Modifier
                                .size(16.dp)
                                .clip(CircleShape)
                                .background(skin.accent)
                                .border(1.dp, Color.White.copy(alpha = 0.5f), CircleShape)
                        )
                        Text(skin.labelFa, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = palette.textPrimary)
                    }
                }
            }

            // 6 Custom Vector App Icons
            Text("تغییر نشان و آیکون برنامه", fontSize = 14.sp, fontWeight = FontWeight.Bold, color = palette.textPrimary)
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                APP_ICON_OPTIONS.forEach { (id, label) ->
                    val selected = prefs.appIcon == id
                    Column(
                        horizontalAlignment = Alignment.CenterHorizontally,
                        modifier = Modifier
                            .clip(RoundedCornerShape(16.dp))
                            .background(if (selected) palette.accentSoft else palette.surfaceElevated)
                            .border(
                                if (selected) 1.5.dp else 1.dp,
                                if (selected) palette.accent else palette.border,
                                RoundedCornerShape(16.dp),
                            )
                            .clickable { onSetPref("icon", id) }
                            .padding(horizontal = 12.dp, vertical = 10.dp),
                    ) {
                        BrandEmblem(iconStyle = id, palette = palette, size = 34.dp)
                        Spacer(Modifier.height(5.dp))
                        Text(label, fontSize = 11.sp, color = palette.textPrimary)
                    }
                }
            }

            // Living Canvas Wallpapers
            Text("پس‌زمینه زنده GPU (بدون افت فریم)", fontSize = 14.sp, fontWeight = FontWeight.Bold, color = palette.textPrimary)
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                WALLPAPER_OPTIONS.forEach { (id, label) ->
                    val selected = prefs.wallpaper == id
                    Surface(
                        color = if (selected) palette.accent else palette.surfaceElevated,
                        shape = RoundedCornerShape(14.dp),
                        modifier = Modifier.clickable { onSetPref("wallpaper", id) },
                    ) {
                        Text(
                            text = label,
                            color = if (selected) Color.White else palette.textPrimary,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.SemiBold,
                            modifier = Modifier.padding(horizontal = 14.dp, vertical = 9.dp),
                        )
                    }
                }
            }

            // Fast motion toggle
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(bottom = 20.dp)
                    .clip(RoundedCornerShape(16.dp))
                    .background(palette.surfaceElevated)
                    .clickable { onSetPref("fast_motion", (!prefs.fastMotion).toString()) }
                    .padding(horizontal = 14.dp, vertical = 12.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    Icon(Icons.Rounded.AutoAwesome, contentDescription = null, tint = palette.accentGlow)
                    Column {
                        Text("انیمیشن فنری سریع (Fast Motion)", fontSize = 14.sp, fontWeight = FontWeight.SemiBold, color = palette.textPrimary)
                        Text("واکنش سریع و نرم مشابه تلگرام بومی", fontSize = 11.sp, color = palette.textMuted)
                    }
                }
                Switch(
                    checked = prefs.fastMotion,
                    onCheckedChange = { onSetPref("fast_motion", it.toString()) },
                    colors = SwitchDefaults.colors(checkedThumbColor = Color.White, checkedTrackColor = palette.accent),
                )
            }
        }
    }
}

@Composable
fun BossDecoyOverlay(
    onUnlock: () -> Unit,
) {
    Surface(
        modifier = Modifier.fillMaxSize(),
        color = Color(0xFF0F172A),
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(28.dp),
            verticalArrangement = Arrangement.Center,
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Icon(Icons.Rounded.Security, contentDescription = null, tint = Color(0xFF64748B), modifier = Modifier.size(48.dp))
            Spacer(Modifier.height(14.dp))
            Text("یادداشت‌های روزانه", color = Color(0xFFE2E8F0), fontSize = 22.sp, fontWeight = FontWeight.Bold)
            Spacer(Modifier.height(8.dp))
            Text("لیست خرید: نان، قهوه، میوه • جلسه ساعت ۱۶", color = Color(0xFF94A3B8), fontSize = 14.sp)
            Spacer(Modifier.height(28.dp))
            OutlinedButton(onClick = onUnlock, shape = RoundedCornerShape(14.dp)) {
                Text("بازگشت به پیام‌رسان", color = Color(0xFF38BDF8))
            }
        }
    }
}
