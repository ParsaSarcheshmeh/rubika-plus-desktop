package ir.unofficial.rubikaplus

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateOffsetAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.CallEnd
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material.icons.rounded.MicOff
import androidx.compose.material.icons.rounded.OpenInFull
import androidx.compose.material.icons.rounded.Videocam
import androidx.compose.material.icons.rounded.VideocamOff
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlin.math.roundToInt

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FloatingMeetBubbleOverlay(
    meet: MeetSession?,
    palette: PlusPalette,
    fastMotion: Boolean,
    onToggleMute: () -> Unit,
    onToggleVideo: () -> Unit,
    onEndMeet: () -> Unit,
    onToast: (String) -> Unit,
) {
    var expanded by remember { mutableStateOf(false) }

    AnimatedVisibility(
        visible = meet != null,
        enter = scaleIn(ThemeEngine.fastSpring(fastMotion)) + fadeIn(tween(150)),
        exit = scaleOut(ThemeEngine.fastSpring(fastMotion)) + fadeOut(tween(120)),
    ) {
        if (meet == null) return@AnimatedVisibility

        val density = LocalDensity.current
        BoxWithConstraints(modifier = Modifier.fillMaxSize()) {
            val maxW = with(density) { maxWidth.toPx() }
            val maxH = with(density) { maxHeight.toPx() }
            val bubbleW = with(density) { 196.dp.toPx() }
            val bubbleH = with(density) { 64.dp.toPx() }
            val margin = with(density) { 14.dp.toPx() }

            var targetOffset by remember {
                mutableStateOf(Offset(margin, maxH * 0.68f))
            }
            var dragging by remember { mutableStateOf(false) }

            val animatedOffset by animateOffsetAsState(
                targetValue = targetOffset,
                animationSpec = if (dragging) {
                    spring(stiffness = 2200f, dampingRatio = 1f)
                } else {
                    spring(dampingRatio = 0.74f, stiffness = if (fastMotion) 580f else 360f)
                },
                label = "meet-bubble-pos",
            )

            val pulseTransition = rememberInfiniteTransition(label = "meet-pulse")
            val pulse by pulseTransition.animateFloat(
                initialValue = 1f,
                targetValue = 1.24f,
                animationSpec = infiniteRepeatable(
                    animation = tween(900, easing = LinearEasing),
                    repeatMode = RepeatMode.Reverse,
                ),
                label = "pulse-scale",
            )

            Surface(
                modifier = Modifier
                    .offset {
                        IntOffset(
                            animatedOffset.x.roundToInt(),
                            animatedOffset.y.roundToInt(),
                        )
                    }
                    .shadow(18.dp, RoundedCornerShape(32.dp), ambientColor = palette.accent)
                    .clip(RoundedCornerShape(32.dp))
                    .border(1.2.dp, palette.accent.copy(alpha = 0.65f), RoundedCornerShape(32.dp))
                    .pointerInput(maxW, maxH) {
                        detectDragGestures(
                            onDragStart = { dragging = true },
                            onDragEnd = {
                                dragging = false
                                // Magnetic edge snap
                                val snapX = if (targetOffset.x + bubbleW / 2f < maxW / 2f) {
                                    margin
                                } else {
                                    (maxW - bubbleW - margin).coerceAtLeast(margin)
                                }
                                val snapY = targetOffset.y.coerceIn(
                                    margin * 5f,
                                    (maxH - bubbleH - margin * 6f).coerceAtLeast(margin * 5f),
                                )
                                targetOffset = Offset(snapX, snapY)
                            },
                            onDragCancel = { dragging = false },
                            onDrag = { change, dragAmount ->
                                change.consume()
                                targetOffset = Offset(
                                    (targetOffset.x + dragAmount.x).coerceIn(0f, (maxW - bubbleW).coerceAtLeast(0f)),
                                    (targetOffset.y + dragAmount.y).coerceIn(0f, (maxH - bubbleH).coerceAtLeast(0f)),
                                )
                            },
                        )
                    }
                    .clickable { expanded = true },
                color = palette.surfaceGlass,
            ) {
                Row(
                    modifier = Modifier
                        .background(
                            Brush.horizontalGradient(
                                listOf(
                                    palette.accentSoft.copy(alpha = 0.85f),
                                    palette.surfaceElevated.copy(alpha = 0.94f),
                                )
                            )
                        )
                        .padding(horizontal = 10.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Box(contentAlignment = Alignment.Center, modifier = Modifier.size(40.dp)) {
                        Box(
                            modifier = Modifier
                                .size(38.dp)
                                .scale(if (meet.muted) 1f else pulse)
                                .clip(CircleShape)
                                .background(palette.accent.copy(alpha = 0.25f))
                        )
                        Box(
                            modifier = Modifier
                                .size(32.dp)
                                .clip(CircleShape)
                                .background(palette.accent),
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = if (meet.video) Icons.Rounded.Videocam else Icons.Rounded.GraphicEq,
                                contentDescription = null,
                                tint = Color.White,
                                modifier = Modifier.size(18.dp),
                            )
                        }
                    }

                    Column(modifier = Modifier.width(86.dp)) {
                        Text(
                            text = meet.roomTitle,
                            color = palette.textPrimary,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.Bold,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = if (meet.muted) "بی‌صدا • زنده" else "${meet.participants} نفر • زنده",
                            color = palette.accentGlow,
                            fontSize = 10.sp,
                            maxLines = 1,
                        )
                    }

                    IconButton(
                        onClick = onToggleMute,
                        modifier = Modifier
                            .size(32.dp)
                            .clip(CircleShape)
                            .background(if (meet.muted) palette.danger.copy(alpha = 0.25f) else palette.surface.copy(alpha = 0.55f)),
                    ) {
                        Icon(
                            imageVector = if (meet.muted) Icons.Rounded.MicOff else Icons.Rounded.Mic,
                            contentDescription = "Mute",
                            tint = if (meet.muted) palette.danger else palette.textPrimary,
                            modifier = Modifier.size(16.dp),
                        )
                    }

                    IconButton(
                        onClick = onEndMeet,
                        modifier = Modifier
                            .size(32.dp)
                            .clip(CircleShape)
                            .background(palette.danger),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.CallEnd,
                            contentDescription = "End",
                            tint = Color.White,
                            modifier = Modifier.size(16.dp),
                        )
                    }
                }
            }
        }

        if (expanded) {
            val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
            val clipboard = LocalClipboardManager.current
            ModalBottomSheet(
                onDismissRequest = { expanded = false },
                sheetState = sheetState,
                containerColor = palette.surface,
                contentColor = palette.textPrimary,
            ) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 20.dp, vertical = 12.dp),
                    verticalArrangement = Arrangement.spacedBy(16.dp),
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Column {
                            Text(
                                text = "اتاق ملاقات بومی (Live PIP)",
                                color = palette.accentGlow,
                                fontSize = 12.sp,
                                fontWeight = FontWeight.SemiBold,
                            )
                            Text(
                                text = meet.roomTitle,
                                color = palette.textPrimary,
                                fontSize = 20.sp,
                                fontWeight = FontWeight.Bold,
                            )
                        }
                        Surface(
                            color = palette.accentSoft,
                            shape = RoundedCornerShape(16.dp),
                        ) {
                            Text(
                                text = "${meet.participants} شرکت‌کننده • ${meet.startedAt}",
                                color = palette.accentGlow,
                                fontSize = 12.sp,
                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
                            )
                        }
                    }

                    // Speaker tiles grid
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        listOf("شما (میزبان)" to palette.accent, "تیم فنی" to Color(0xFF6366F1), "مهمان امن" to Color(0xFF0EA5E9))
                            .forEach { (name, col) ->
                                Box(
                                    modifier = Modifier
                                        .weight(1f)
                                        .height(104.dp)
                                        .clip(RoundedCornerShape(20.dp))
                                        .background(palette.surfaceElevated)
                                        .border(1.dp, col.copy(alpha = 0.45f), RoundedCornerShape(20.dp)),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                                        Box(
                                            modifier = Modifier
                                                .size(44.dp)
                                                .clip(CircleShape)
                                                .background(col.copy(alpha = 0.22f)),
                                            contentAlignment = Alignment.Center,
                                        ) {
                                            Text(
                                                text = name.take(1),
                                                color = col,
                                                fontWeight = FontWeight.Bold,
                                                fontSize = 18.sp,
                                            )
                                        }
                                        Spacer(Modifier.height(6.dp))
                                        Text(name, color = palette.textPrimary, fontSize = 11.sp, maxLines = 1)
                                    }
                                }
                            }
                    }

                    // Copyable room link
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(16.dp))
                            .background(palette.surfaceElevated)
                            .clickable {
                                clipboard.setText(AnnotatedString(meet.joinUrl))
                                onToast("لینک اتاق ملاقات کپی شد")
                            }
                            .padding(horizontal = 14.dp, vertical = 12.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = meet.joinUrl,
                            color = palette.textMuted,
                            fontSize = 12.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f),
                        )
                        Spacer(Modifier.width(8.dp))
                        Icon(Icons.Rounded.ContentCopy, contentDescription = null, tint = palette.accent, modifier = Modifier.size(18.dp))
                    }

                    // Controls row
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(bottom = 18.dp),
                        horizontalArrangement = Arrangement.SpaceEvenly,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        MeetControlCircle(
                            icon = if (meet.muted) Icons.Rounded.MicOff else Icons.Rounded.Mic,
                            label = if (meet.muted) "وصل صدا" else "بی‌صدا",
                            bg = if (meet.muted) palette.danger.copy(alpha = 0.22f) else palette.surfaceElevated,
                            tint = if (meet.muted) palette.danger else palette.textPrimary,
                            onClick = onToggleMute,
                        )
                        MeetControlCircle(
                            icon = if (meet.video) Icons.Rounded.Videocam else Icons.Rounded.VideocamOff,
                            label = if (meet.video) "دوربین روشن" else "دوربین خاموش",
                            bg = if (meet.video) palette.accentSoft else palette.surfaceElevated,
                            tint = if (meet.video) palette.accentGlow else palette.textPrimary,
                            onClick = onToggleVideo,
                        )
                        MeetControlCircle(
                            icon = Icons.Rounded.OpenInFull,
                            label = "حباب شناور",
                            bg = palette.surfaceElevated,
                            tint = palette.textPrimary,
                            onClick = { expanded = false },
                        )
                        MeetControlCircle(
                            icon = Icons.Rounded.CallEnd,
                            label = "پایان",
                            bg = palette.danger,
                            tint = Color.White,
                            onClick = {
                                expanded = false
                                onEndMeet()
                            },
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun MeetControlCircle(
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    label: String,
    bg: Color,
    tint: Color,
    onClick: () -> Unit,
) {
    Column(horizontalAlignment = Alignment.CenterHorizontally) {
        IconButton(
            onClick = onClick,
            modifier = Modifier
                .size(54.dp)
                .clip(CircleShape)
                .background(bg),
        ) {
            Icon(icon, contentDescription = label, tint = tint, modifier = Modifier.size(24.dp))
        }
        Spacer(Modifier.height(4.dp))
        Text(label, fontSize = 11.sp, color = tint.copy(alpha = 0.85f))
    }
}
