package com.adjnite.app.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable

private val LightColors = lightColorScheme(
    primary = Accent,
    onPrimary = androidx.compose.ui.graphics.Color.White,
    primaryContainer = AccentSoft,
    onPrimaryContainer = Ink,
    secondary = Ink,
    onSecondary = androidx.compose.ui.graphics.Color.White,
    background = Bg,
    onBackground = Ink,
    surface = SurfaceColor,
    onSurface = Ink,
    surfaceVariant = BgSubtle,
    onSurfaceVariant = InkMuted,
    outline = Border
)

@Composable
fun AdjniteTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = LightColors,
        typography = Typography,
        content = content
    )
}
