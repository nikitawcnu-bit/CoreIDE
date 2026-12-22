package com.coreide.corepair.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

val CpBgTop = Color(0xFF0A1A2F)
val CpBgMid = Color(0xFF102A46)
val CpBgBottom = Color(0xFF07111F)
val CpGlass = Color(0x26FFFFFF)
val CpGlassStrong = Color(0x38FFFFFF)
val CpBorder = Color(0x55D7EEFF)
val CpAccent = Color(0xFF7DD3FC)
val CpAccent2 = Color(0xFFA78BFA)
val CpSuccess = Color(0xFF7EE7B0)
val CpWarn = Color(0xFFFCD34D)
val CpDanger = Color(0xFFFCA5A5)
val CpText = Color(0xFFF4FAFF)
val CpTextMuted = Color(0xFFB8CADE)

val CorePairColorScheme = darkColorScheme(
    primary = CpAccent,
    onPrimary = Color(0xFF042033),
    secondary = CpAccent2,
    onSecondary = Color(0xFF1A1035),
    background = CpBgBottom,
    onBackground = CpText,
    surface = CpGlass,
    onSurface = CpText,
    surfaceVariant = CpGlassStrong,
    onSurfaceVariant = CpTextMuted,
    outline = CpBorder,
    error = CpDanger
)

@Composable
fun CorePairTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = CorePairColorScheme,
        typography = MaterialTheme.typography,
        content = content
    )
}

@Composable
fun LiquidGlassBackground(modifier: Modifier = Modifier, content: @Composable BoxScope.() -> Unit) {
    Box(
        modifier = modifier
            .fillMaxSize()
            .background(
                Brush.verticalGradient(listOf(CpBgTop, CpBgMid, CpBgBottom))
            )
            .drawBehind {
                drawCircle(
                    brush = Brush.radialGradient(
                        colors = listOf(Color(0x557DD3FC), Color.Transparent),
                        center = Offset(size.width * 0.15f, size.height * 0.12f),
                        radius = size.minDimension * 0.55f
                    ),
                    radius = size.minDimension * 0.55f,
                    center = Offset(size.width * 0.15f, size.height * 0.12f)
                )
                drawCircle(
                    brush = Brush.radialGradient(
                        colors = listOf(Color(0x44A78BFA), Color.Transparent),
                        center = Offset(size.width * 0.85f, size.height * 0.28f),
                        radius = size.minDimension * 0.45f
                    ),
                    radius = size.minDimension * 0.45f,
                    center = Offset(size.width * 0.85f, size.height * 0.28f)
                )
                drawCircle(
                    brush = Brush.radialGradient(
                        colors = listOf(Color(0x225EEAD4), Color.Transparent),
                        center = Offset(size.width * 0.7f, size.height * 0.88f),
                        radius = size.minDimension * 0.50f
                    ),
                    radius = size.minDimension * 0.50f,
                    center = Offset(size.width * 0.7f, size.height * 0.88f)
                )
            },
        content = content
    )
}

@Composable
fun GlassPanel(
    title: String? = null,
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit
) {
    Card(
        modifier = modifier.fillMaxWidth(),
        shape = RoundedCornerShape(24.dp),
        colors = CardDefaults.cardColors(containerColor = CpGlass),
        border = BorderStroke(1.dp, Brush.linearGradient(listOf(CpBorder, Color(0x22FFFFFF))))
    ) {
        Column(modifier = Modifier.padding(18.dp)) {
            if (title != null) {
                Text(
                    text = title,
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.SemiBold,
                    color = CpText
                )
                androidx.compose.foundation.layout.Spacer(modifier = Modifier.padding(top = 10.dp))
            }
            content()
        }
    }
}
