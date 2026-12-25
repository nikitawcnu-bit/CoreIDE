package com.coreide.corepair.ui

import android.os.Build
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

// ---------------------------------------------------------------------------
// Liquid Glass palette (fallback when dynamic color is unavailable)
// ---------------------------------------------------------------------------

val CpBgTop = Color(0xFF0A1A2F)
val CpBgMid = Color(0xFF102A46)
val CpBgBottom = Color(0xFF07111F)
val CpBgLightTop = Color(0xFFF2F6FC)
val CpBgLightMid = Color(0xFFE7EEF9)
val CpBgLightBottom = Color(0xFFF7FAFF)
val CpGlass = Color(0x26FFFFFF)
val CpGlassStrong = Color(0x38FFFFFF)
val CpGlassLight = Color(0xCCFFFFFF)
val CpBorder = Color(0x55D7EEFF)
val CpBorderLight = Color(0x6693B4E8)
val CpAccent = Color(0xFF7DD3FC)
val CpAccent2 = Color(0xFFA78BFA)
val CpSuccess = Color(0xFF1B9E5A)
val CpSuccessDark = Color(0xFF7EE7B0)
val CpWarn = Color(0xFFB7791F)
val CpWarnDark = Color(0xFFFCD34D)
val CpDanger = Color(0xFFC62828)
val CpDangerDark = Color(0xFFFCA5A5)
val CpText = Color(0xFFF4FAFF)
val CpTextMuted = Color(0xFFB8CADE)
val CpTextLight = Color(0xFF101828)
val CpTextMutedLight = Color(0xFF4A5B73)

/** Minimum touch target per Material/Accessibility guidance. */
val CpMinTouchTarget: Dp = 48.dp

/** Ensures a minimum 48dp touch target for interactive controls. */
val Modifier.cpTouchTarget: Modifier
    get() = this.defaultMinSize(minHeight = CpMinTouchTarget, minWidth = CpMinTouchTarget)

/** True when the current composition is on a dark background. */
val CpIsDarkBackground = staticCompositionLocalOf { true }

/** True when glass surfaces should render for a dark backdrop. */
val CpGlassOnDark = staticCompositionLocalOf { true }

// ---------------------------------------------------------------------------
// Theme-aware semantic colors (use these in screens for light/dark correctness)
// ---------------------------------------------------------------------------

val cpTextPrimary: Color
    @Composable @ReadOnlyComposable
    get() = MaterialTheme.colorScheme.onSurface

val cpTextSecondary: Color
    @Composable @ReadOnlyComposable
    get() = MaterialTheme.colorScheme.onSurfaceVariant

val cpAccent: Color
    @Composable @ReadOnlyComposable
    get() = MaterialTheme.colorScheme.primary

val cpAccentSecondary: Color
    @Composable @ReadOnlyComposable
    get() = MaterialTheme.colorScheme.secondary

val cpSuccessColor: Color
    @Composable @ReadOnlyComposable
    get() = if (CpGlassOnDark.current) CpSuccessDark else CpSuccess

val cpWarnColor: Color
    @Composable @ReadOnlyComposable
    get() = if (CpGlassOnDark.current) CpWarnDark else CpWarn

val cpDangerColor: Color
    @Composable @ReadOnlyComposable
    get() = if (CpGlassOnDark.current) CpDangerDark else CpDanger

val cpBorderColor: Color
    @Composable @ReadOnlyComposable
    get() = if (CpGlassOnDark.current) CpBorder else CpBorderLight

/** Subtle panel gradient for glass surfaces. */
val CpPanelGradient: Brush
    @Composable
    @ReadOnlyComposable
    get() {
        val onDark = CpGlassOnDark.current
        return Brush.linearGradient(
            colors = if (onDark) {
                listOf(Color(0x3DFFFFFF), Color(0x14FFFFFF), Color(0x0AFFFFFF))
            } else {
                listOf(Color(0xF2FFFFFF), Color(0xD9FFFFFF), Color(0xCCF3F8FF))
            },
            start = Offset(0f, 0f),
            end = Offset(900f, 1400f)
        )
    }

private val CorePairDarkColorScheme = darkColorScheme(
    primary = CpAccent,
    onPrimary = Color(0xFF042033),
    secondary = CpAccent2,
    onSecondary = Color(0xFF1A1035),
    tertiary = Color(0xFF5EEAD4),
    background = CpBgBottom,
    onBackground = CpText,
    surface = Color(0xFF16283D),
    onSurface = CpText,
    surfaceVariant = Color(0xFF20344D),
    onSurfaceVariant = CpTextMuted,
    outline = CpBorder,
    error = CpDangerDark,
    onError = Color(0xFF3B0A0A)
)

private val CorePairLightColorScheme = lightColorScheme(
    primary = Color(0xFF0369A1),
    onPrimary = Color(0xFFFFFFFF),
    secondary = Color(0xFF6D28D9),
    onSecondary = Color(0xFFFFFFFF),
    tertiary = Color(0xFF0F766E),
    background = CpBgLightBottom,
    onBackground = CpTextLight,
    surface = Color(0xFFFFFFFF),
    onSurface = CpTextLight,
    surfaceVariant = Color(0xFFEDF2FA),
    onSurfaceVariant = CpTextMutedLight,
    outline = CpBorderLight,
    error = CpDanger,
    onError = Color(0xFFFFFFFF)
)

@Composable
private fun corePairColorScheme(darkTheme: Boolean): androidx.compose.material3.ColorScheme {
    // Material You (dynamic color) on Android 12+; branded fallback otherwise.
    return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        val context = LocalContext.current
        if (darkTheme) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
    } else {
        if (darkTheme) CorePairDarkColorScheme else CorePairLightColorScheme
    }
}

/**
 * CorePair theme: Material You dynamic color on Android 12+ with a branded
 * Liquid Glass fallback palette. Light/dark follows the system by default.
 */
@Composable
fun CorePairTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit
) {
    val colorScheme = corePairColorScheme(darkTheme)
    CompositionLocalProvider(
        CpGlassOnDark provides darkTheme,
        CpIsDarkBackground provides darkTheme
    ) {
        MaterialTheme(
            colorScheme = colorScheme,
            typography = MaterialTheme.typography,
            content = content
        )
    }
}

// ---------------------------------------------------------------------------
// Background: gradient + soft ambient glows (Liquid Glass atmosphere)
// ---------------------------------------------------------------------------

@Composable
fun LiquidGlassBackground(modifier: Modifier = Modifier, content: @Composable BoxScope.() -> Unit) {
    val dark = CpIsDarkBackground.current
    val top = if (dark) CpBgTop else CpBgLightTop
    val mid = if (dark) CpBgMid else CpBgLightMid
    val bottom = if (dark) CpBgBottom else CpBgLightBottom
    val glowA = if (dark) Color(0x557DD3FC) else Color(0x334CC9FF)
    val glowB = if (dark) Color(0x44A78BFA) else Color(0x2BA78BFA)
    val glowC = if (dark) Color(0x225EEAD4) else Color(0x1A0EA5A0)
    Box(
        modifier = modifier
            .fillMaxSize()
            .background(Brush.verticalGradient(listOf(top, mid, bottom)))
            .drawBehind {
                drawCircle(
                    brush = Brush.radialGradient(
                        colors = listOf(glowA, Color.Transparent),
                        center = Offset(size.width * 0.15f, size.height * 0.12f),
                        radius = size.minDimension * 0.60f
                    ),
                    radius = size.minDimension * 0.60f,
                    center = Offset(size.width * 0.15f, size.height * 0.12f)
                )
                drawCircle(
                    brush = Brush.radialGradient(
                        colors = listOf(glowB, Color.Transparent),
                        center = Offset(size.width * 0.85f, size.height * 0.28f),
                        radius = size.minDimension * 0.50f
                    ),
                    radius = size.minDimension * 0.50f,
                    center = Offset(size.width * 0.85f, size.height * 0.28f)
                )
                drawCircle(
                    brush = Brush.radialGradient(
                        colors = listOf(glowC, Color.Transparent),
                        center = Offset(size.width * 0.70f, size.height * 0.88f),
                        radius = size.minDimension * 0.55f
                    ),
                    radius = size.minDimension * 0.55f,
                    center = Offset(size.width * 0.70f, size.height * 0.88f)
                )
            },
        content = content
    )
}

// ---------------------------------------------------------------------------
// Glass panel: translucent surface + gradient fill + border + soft shadow
// ---------------------------------------------------------------------------

/** Container color for glass surfaces (panels/cards). */
val cpGlassContainer: Color
    @Composable @ReadOnlyComposable
    get() = if (CpGlassOnDark.current) Color(0x33FFFFFF) else Color(0xE6FFFFFF)

/** Container color for top/bottom chrome bars (slightly denser for legibility). */
val cpChromeContainer: Color
    @Composable @ReadOnlyComposable
    get() = if (CpGlassOnDark.current) Color(0x3D15263A) else Color(0xE6F7FAFF)

/** Border brush for glass surfaces: bright top edge -> subtle sides -> accent tint. */
val cpGlassBorderBrush: Brush
    @Composable @ReadOnlyComposable
    get() = if (CpGlassOnDark.current) {
        Brush.linearGradient(
            listOf(Color(0x9ADCF2FF), Color(0x38FFFFFF), Color(0x55A78BFA), Color(0x30D7EEFF))
        )
    } else {
        Brush.linearGradient(
            listOf(Color(0xB3FFFFFF), Color(0x6693B4E8), Color(0x40A78BFA), Color(0x8093B4E8))
        )
    }

/** Subtle specular highlight drawn at the top of a glass surface. */
fun Modifier.glassSpecularHighlight(dark: Boolean): Modifier = this.drawBehind {
    // Верхний «блик» — имитация светлой кромки Liquid Glass.
    drawRect(
        brush = Brush.verticalGradient(
            colors = if (dark) {
                listOf(Color(0x42FFFFFF), Color(0x0FFFFFFF), Color.Transparent)
            } else {
                listOf(Color(0xCCFFFFFF), Color(0x40FFFFFF), Color.Transparent)
            },
            startY = 0f,
            endY = size.height * 0.55f
        )
    )
    // Мягкое нижнее свечение для глубины.
    drawRect(
        brush = Brush.verticalGradient(
            colors = if (dark) {
                listOf(Color.Transparent, Color(0x0A7DD3FC))
            } else {
                listOf(Color.Transparent, Color(0x0D93B4E8))
            },
            startY = size.height * 0.55f,
            endY = size.height
        )
    )
}

@Composable
fun GlassPanel(
    title: String? = null,
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit
) {
    val dark = CpGlassOnDark.current
    val shape = RoundedCornerShape(24.dp)
    val container = cpGlassContainer
    Card(
        modifier = modifier.fillMaxWidth(),
        shape = shape,
        colors = CardDefaults.cardColors(containerColor = container),
        elevation = CardDefaults.cardElevation(defaultElevation = if (dark) 3.dp else 5.dp),
        border = BorderStroke(1.dp, cpGlassBorderBrush)
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .background(CpPanelGradient)
                .glassSpecularHighlight(dark)
        ) {
            Column(modifier = Modifier.padding(20.dp)) {
                if (title != null) {
                    Text(
                        text = title,
                        style = MaterialTheme.typography.titleMedium,
                        fontWeight = FontWeight.SemiBold,
                        color = MaterialTheme.colorScheme.onSurface
                    )
                    Spacer(modifier = Modifier.height(12.dp))
                }
                content()
            }
        }
    }
}
