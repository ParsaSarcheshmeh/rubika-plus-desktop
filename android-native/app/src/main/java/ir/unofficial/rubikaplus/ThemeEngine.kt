package ir.unofficial.rubikaplus

import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

data class PlusPalette(
    val id: String,
    val labelFa: String,
    val isLight: Boolean,
    val bg: Color,
    val surface: Color,
    val surfaceElevated: Color,
    val surfaceGlass: Color,
    val border: Color,
    val textPrimary: Color,
    val textMuted: Color,
    val accent: Color,
    val accentSoft: Color,
    val accentGlow: Color,
    val bubbleOutTop: Color,
    val bubbleOutBottom: Color,
    val bubbleIn: Color,
    val bubbleOutText: Color,
    val danger: Color,
    val success: Color,
    val warning: Color,
)

object ThemeEngine {
    val skins: List<PlusPalette> = listOf(
        PlusPalette(
            id = "atelier",
            labelFa = "زمرد آتلیه",
            isLight = false,
            bg = Color(0xFF071312),
            surface = Color(0xFF0D1D1B),
            surfaceElevated = Color(0xFF142A27),
            surfaceGlass = Color(0xCC0F2320),
            border = Color(0xFF1E3B36),
            textPrimary = Color(0xFFF0FDF8),
            textMuted = Color(0xFF8FB6AE),
            accent = Color(0xFF10B981),
            accentSoft = Color(0xFF064E3B),
            accentGlow = Color(0xFF34D399),
            bubbleOutTop = Color(0xFF0F766E),
            bubbleOutBottom = Color(0xFF0B5A53),
            bubbleIn = Color(0xFF132624),
            bubbleOutText = Color(0xFFF3FFF9),
            danger = Color(0xFFFB7185),
            success = Color(0xFF34D399),
            warning = Color(0xFFFBBF24),
        ),
        PlusPalette(
            id = "liquid_glass",
            labelFa = "شیشه مایع",
            isLight = false,
            bg = Color(0xFF090B1A),
            surface = Color(0xFF11152D),
            surfaceElevated = Color(0xFF1A2042),
            surfaceGlass = Color(0xCC161C3B),
            border = Color(0xFF2B3568),
            textPrimary = Color(0xFFF1F5FF),
            textMuted = Color(0xFF96A3CE),
            accent = Color(0xFF6366F1),
            accentSoft = Color(0xFF2E317A),
            accentGlow = Color(0xFF38BDF8),
            bubbleOutTop = Color(0xFF4F46E5),
            bubbleOutBottom = Color(0xFF3730A3),
            bubbleIn = Color(0xFF171D3C),
            bubbleOutText = Color(0xFFFFFFFF),
            danger = Color(0xFFF43F5E),
            success = Color(0xFF2DD4BF),
            warning = Color(0xFFF59E0B),
        ),
        PlusPalette(
            id = "noir_oled",
            labelFa = "اولد مشکی مطلق",
            isLight = false,
            bg = Color(0xFF000000),
            surface = Color(0xFF0A0A0D),
            surfaceElevated = Color(0xFF141419),
            surfaceGlass = Color(0xD90D0D12),
            border = Color(0xFF23232C),
            textPrimary = Color(0xFFFAFAFC),
            textMuted = Color(0xFF8A8A99),
            accent = Color(0xFF22D3EE),
            accentSoft = Color(0xFF103A44),
            accentGlow = Color(0xFF67E8F9),
            bubbleOutTop = Color(0xFF0E7490),
            bubbleOutBottom = Color(0xFF155E75),
            bubbleIn = Color(0xFF121217),
            bubbleOutText = Color(0xFFECFEFF),
            danger = Color(0xFFFF5C77),
            success = Color(0xFF4ADE80),
            warning = Color(0xFFFACC15),
        ),
        PlusPalette(
            id = "editorial_paper",
            labelFa = "کاغذی تحریریه",
            isLight = true,
            bg = Color(0xFFF6F2EA),
            surface = Color(0xFFFFFCF7),
            surfaceElevated = Color(0xFFEEE7DA),
            surfaceGlass = Color(0xE6FFFDF8),
            border = Color(0xFFDCD3C2),
            textPrimary = Color(0xFF1C1917),
            textMuted = Color(0xFF6B6359),
            accent = Color(0xFFD97706),
            accentSoft = Color(0xFFFEF3C7),
            accentGlow = Color(0xFFF59E0B),
            bubbleOutTop = Color(0xFF0F766E),
            bubbleOutBottom = Color(0xFF115E59),
            bubbleIn = Color(0xFFFFFFFF),
            bubbleOutText = Color(0xFFFFFFFF),
            danger = Color(0xFFDC2626),
            success = Color(0xFF059669),
            warning = Color(0xFFD97706),
        ),
        PlusPalette(
            id = "cyber_prism",
            labelFa = "منشور سایبری",
            isLight = false,
            bg = Color(0xFF12081C),
            surface = Color(0xFF1B0D2B),
            surfaceElevated = Color(0xFF291442),
            surfaceGlass = Color(0xCC221038),
            border = Color(0xFF46236B),
            textPrimary = Color(0xFFFAF5FF),
            textMuted = Color(0xFFB598D6),
            accent = Color(0xFFE879F9),
            accentSoft = Color(0xFF581C87),
            accentGlow = Color(0xFF38BDF8),
            bubbleOutTop = Color(0xFF9333EA),
            bubbleOutBottom = Color(0xFF6B21A8),
            bubbleIn = Color(0xFF24123B),
            bubbleOutText = Color(0xFFFFFFFF),
            danger = Color(0xFFFB7185),
            success = Color(0xFF34D399),
            warning = Color(0xFFFBBF24),
        ),
        PlusPalette(
            id = "nordic_frost",
            labelFa = "یخ نوردیک",
            isLight = true,
            bg = Color(0xFFEDF3F8),
            surface = Color(0xFFFFFFFF),
            surfaceElevated = Color(0xFFE2ECF4),
            surfaceGlass = Color(0xE6FFFFFF),
            border = Color(0xFFCBD8E6),
            textPrimary = Color(0xFF0F172A),
            textMuted = Color(0xFF52637A),
            accent = Color(0xFF0284C7),
            accentSoft = Color(0xFFE0F2FE),
            accentGlow = Color(0xFF38BDF8),
            bubbleOutTop = Color(0xFF0284C7),
            bubbleOutBottom = Color(0xFF0369A1),
            bubbleIn = Color(0xFFFFFFFF),
            bubbleOutText = Color(0xFFFFFFFF),
            danger = Color(0xFFE11D48),
            success = Color(0xFF10B981),
            warning = Color(0xFFD97706),
        ),
    )

    fun paletteFor(id: String): PlusPalette = skins.find { it.id == id } ?: skins.first()

    fun <T> fastSpring(fastMotion: Boolean) = spring<T>(
        dampingRatio = if (fastMotion) 0.80f else Spring.DampingRatioNoBouncy,
        stiffness = if (fastMotion) 640f else 380f,
    )

    fun parseHexColor(hex: String, fallback: Color = Color(0xFF10B981)): Color {
        return try {
            val cleaned = hex.removePrefix("#")
            val value = cleaned.toLong(16)
            if (cleaned.length == 6) Color(0xFF000000 or value) else Color(value)
        } catch (_: Throwable) {
            fallback
        }
    }
}

val APP_ICON_OPTIONS = listOf(
    "jewel" to "نگین زمرد",
    "obsidian" to "ابسیدین",
    "gold" to "طلای شاهی",
    "glass" to "کریستال",
    "aurora" to "شفق قطبی",
    "mono" to "مخفی تک‌رنگ",
)

val WALLPAPER_OPTIONS = listOf(
    "persian_girih" to "گره‌چینی ایرانی",
    "caspian_aurora" to "شفق کاسپین",
    "botanical" to "ابریشم گیاهی",
    "liquid_minimal" to "مینیمال خالص",
)

@Composable
fun BrandEmblem(
    iconStyle: String,
    palette: PlusPalette,
    size: Dp = 36.dp,
    modifier: Modifier = Modifier,
) {
    val (bgStart, bgEnd, strokeColor) = when (iconStyle) {
        "obsidian" -> Triple(Color(0xFF111827), Color(0xFF030712), Color(0xFF34D399))
        "gold" -> Triple(Color(0xFFF59E0B), Color(0xFFB45309), Color(0xFFFFFBEB))
        "glass" -> Triple(Color(0xFF38BDF8), Color(0xFF6366F1), Color(0xFFFFFFFF))
        "aurora" -> Triple(Color(0xFF10B981), Color(0xFF6366F1), Color(0xFFECFDF5))
        "mono" -> Triple(Color(0xFF334155), Color(0xFF1E293B), Color(0xFFE2E8F0))
        else -> Triple(palette.accent, palette.accentGlow, Color(0xFFFFFFFF))
    }

    Canvas(modifier = modifier.size(size)) {
        val w = this.size.width
        val h = this.size.height
        val radius = w * 0.28f

        drawRoundRect(
            brush = Brush.linearGradient(listOf(bgStart, bgEnd), Offset.Zero, Offset(w, h)),
            cornerRadius = CornerRadius(radius, radius),
            size = Size(w, h),
        )

        // Subtle inner glass highlight
        drawRoundRect(
            color = Color.White.copy(alpha = 0.22f),
            cornerRadius = CornerRadius(radius, radius),
            style = Stroke(width = w * 0.045f),
            size = Size(w, h),
        )

        // Bespoke Rubika Plus Hexagonal Prism + Inner Diamond Facet
        val hex = Path().apply {
            moveTo(w * 0.50f, h * 0.16f)
            lineTo(w * 0.80f, h * 0.33f)
            lineTo(w * 0.80f, h * 0.67f)
            lineTo(w * 0.50f, h * 0.84f)
            lineTo(w * 0.20f, h * 0.67f)
            lineTo(w * 0.20f, h * 0.33f)
            close()
        }
        drawPath(path = hex, color = strokeColor.copy(alpha = 0.22f))
        drawPath(path = hex, color = strokeColor, style = Stroke(width = w * 0.06f, cap = StrokeCap.Round))

        val facet = Path().apply {
            moveTo(w * 0.50f, h * 0.30f)
            lineTo(w * 0.66f, h * 0.50f)
            lineTo(w * 0.50f, h * 0.70f)
            lineTo(w * 0.34f, h * 0.50f)
            close()
        }
        drawPath(path = facet, color = strokeColor.copy(alpha = 0.90f))
    }
}
