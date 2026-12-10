package ir.unofficial.rubikaplus

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

@Composable
fun LivingCanvasBackground(
    wallpaper: String,
    palette: PlusPalette,
    modifier: Modifier = Modifier,
) {
    val transition = rememberInfiniteTransition(label = "living-bg")
    val phase by transition.animateFloat(
        initialValue = 0f,
        targetValue = (2f * PI).toFloat(),
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 14000, easing = LinearEasing),
            repeatMode = RepeatMode.Restart,
        ),
        label = "bg-phase",
    )

    Canvas(modifier = modifier.fillMaxSize()) {
        val w = size.width
        val h = size.height

        drawRect(color = palette.bg)

        if (wallpaper == "liquid_minimal") {
            drawRect(
                brush = Brush.radialGradient(
                    colors = listOf(palette.accent.copy(alpha = 0.09f), Color.Transparent),
                    center = Offset(w * 0.8f, h * 0.15f),
                    radius = w * 0.9f,
                )
            )
            return@Canvas
        }

        // Living ambient mesh orbs
        val orb1 = Offset(
            w * (0.25f + 0.12f * cos(phase)),
            h * (0.22f + 0.08f * sin(phase)),
        )
        val orb2 = Offset(
            w * (0.78f + 0.10f * sin(phase * 0.8f)),
            h * (0.72f + 0.10f * cos(phase * 0.8f)),
        )
        drawCircle(
            brush = Brush.radialGradient(
                colors = listOf(
                    palette.accent.copy(alpha = if (palette.isLight) 0.14f else 0.18f),
                    Color.Transparent,
                ),
                center = orb1,
                radius = w * 0.72f,
            ),
            radius = w * 0.72f,
            center = orb1,
        )
        drawCircle(
            brush = Brush.radialGradient(
                colors = listOf(
                    palette.accentGlow.copy(alpha = if (palette.isLight) 0.10f else 0.14f),
                    Color.Transparent,
                ),
                center = orb2,
                radius = w * 0.65f,
            ),
            radius = w * 0.65f,
            center = orb2,
        )

        val lineColor = if (palette.isLight) {
            palette.accent.copy(alpha = 0.09f)
        } else {
            palette.accentGlow.copy(alpha = 0.08f)
        }

        when (wallpaper) {
            "persian_girih" -> {
                // Persian Girih 8-point star tessellation
                val step = (w / 4.2f).coerceAtLeast(120f)
                var y = -step * 0.5f
                var row = 0
                while (y < h + step) {
                    var x = if (row % 2 == 0) 0f else step * 0.5f
                    while (x < w + step) {
                        val r = step * (0.26f + 0.015f * sin(phase + (x + y) * 0.004f))
                        val star = Path()
                        for (i in 0 until 8) {
                            val ang = (i * PI / 4.0).toFloat()
                            val px = x + cos(ang) * r
                            val py = y + sin(ang) * r
                            if (i == 0) star.moveTo(px, py) else star.lineTo(px, py)
                        }
                        star.close()
                        drawPath(star, color = lineColor, style = Stroke(width = 1.6f))
                        drawCircle(color = lineColor, radius = 2.6f, center = Offset(x, y))
                        x += step
                    }
                    y += step * 0.86f
                    row++
                }
            }

            "caspian_aurora" -> {
                // Flowing aurora ribbons
                for (band in 0 until 4) {
                    val path = Path()
                    val baseY = h * (0.18f + band * 0.21f)
                    val amp = 34f + band * 10f
                    path.moveTo(0f, baseY)
                    var x = 0f
                    while (x <= w + 24f) {
                        val y = baseY + sin(x * 0.008f + phase + band * 1.1f) * amp
                        path.lineTo(x, y)
                        x += 24f
                    }
                    drawPath(
                        path = path,
                        color = lineColor.copy(alpha = 0.14f - band * 0.02f),
                        style = Stroke(width = 3.2f),
                    )
                }
            }

            else -> {
                // Botanical silk arcs
                for (i in 0 until 6) {
                    val cx = w * ((i % 3) * 0.48f + 0.06f)
                    val cy = h * ((i / 3) * 0.52f + 0.18f)
                    val rad = w * (0.28f + 0.03f * sin(phase + i))
                    drawCircle(
                        color = lineColor,
                        radius = rad,
                        center = Offset(cx, cy),
                        style = Stroke(width = 1.8f),
                    )
                }
            }
        }
    }
}
