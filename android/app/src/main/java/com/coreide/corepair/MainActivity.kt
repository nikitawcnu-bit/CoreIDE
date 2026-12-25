package com.coreide.corepair

import android.graphics.Color
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import com.coreide.corepair.ui.CorePairApp

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.auto(
                lightScrim = Color.TRANSPARENT,
                darkScrim = Color.TRANSPARENT
            ),
            navigationBarStyle = SystemBarStyle.auto(
                lightScrim = Color.argb(0xE6, 0xF4, 0xF8, 0xFF),
                darkScrim = Color.argb(0xCC, 0x0C, 0x1A, 0x2C)
            )
        )
        super.onCreate(savedInstanceState)
        setContent {
            CorePairApp()
        }
    }
}
