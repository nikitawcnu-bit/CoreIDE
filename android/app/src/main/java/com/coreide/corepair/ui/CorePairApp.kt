package com.coreide.corepair.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Cloud
import androidx.compose.material.icons.filled.Devices
import androidx.compose.material.icons.filled.Info
import androidx.compose.material.icons.filled.Link
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.WarningAmber
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.navigation.NavGraph.Companion.findStartDestination
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController

private data class Dest(
    val route: String,
    val label: String,
    val icon: ImageVector
)

private val DESTINATIONS = listOf(
    Dest("connect", "Подключение", Icons.Default.Cloud),
    Dest("account", "Аккаунт", Icons.Default.Person),
    Dest("pairing", "Сопряжение", Icons.Default.Link),
    Dest("agents", "Агенты", Icons.Default.Devices),
    Dest("status", "Статус", Icons.Default.Info)
)

@Composable
fun CorePairApp(vm: AppViewModel = viewModel()) {
    val state by vm.ui.collectAsState()
    val navController = rememberNavController()
    val backStack by navController.currentBackStackEntryAsState()
    val currentRoute = backStack?.destination?.route ?: "connect"

    // Системная "Назад": с второстепенных вкладок возвращаемся на "Подключение",
    // а с корневой вкладки даём системе закрыть экран/приложение.
    BackHandler(enabled = currentRoute != "connect") {
        navController.navigate("connect") {
            popUpTo(navController.graph.findStartDestination().id) {
                saveState = true
            }
            launchSingleTop = true
            restoreState = true
        }
    }

    CorePairTheme {
        val danger = cpDangerColor
        val dark = CpGlassOnDark.current
        LiquidGlassBackground {
            Scaffold(
                containerColor = Color.Transparent,
                contentWindowInsets = WindowInsets(0, 0, 0, 0),
                topBar = {
                    GlassTopBar(state = state, dark = dark)
                },
                bottomBar = {
                    GlassBottomBar(
                        currentRoute = currentRoute,
                        dark = dark,
                        onSelect = { route ->
                            navController.navigate(route) {
                                popUpTo(navController.graph.findStartDestination().id) {
                                    saveState = true
                                }
                                launchSingleTop = true
                                restoreState = true
                            }
                        }
                    )
                }
            ) { innerPadding ->
                Column(
                    modifier = Modifier
                        .fillMaxSize()
                        .padding(innerPadding)
                        .padding(horizontal = 16.dp, vertical = 8.dp)
                ) {
                    if (state.lastError.isNotBlank()) {
                        Surface(
                            color = danger.copy(alpha = 0.14f),
                            shape = RoundedCornerShape(16.dp),
                            modifier = Modifier.fillMaxWidth().padding(bottom = 10.dp),
                            border = androidx.compose.foundation.BorderStroke(1.dp, danger.copy(alpha = 0.28f))
                        ) {
                            Row(
                                modifier = Modifier.padding(start = 12.dp, top = 8.dp, bottom = 8.dp, end = 4.dp),
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Icon(
                                    Icons.Default.WarningAmber,
                                    contentDescription = null,
                                    tint = danger,
                                    modifier = Modifier.size(18.dp)
                                )
                                Spacer(Modifier.size(8.dp))
                                Text(
                                    text = state.lastError,
                                    color = danger,
                                    style = MaterialTheme.typography.bodySmall,
                                    modifier = Modifier.weight(1f)
                                )
                                IconButton(onClick = vm::clearError, modifier = Modifier.cpTouchTarget) {
                                    Icon(
                                        Icons.Default.Close,
                                        contentDescription = "Закрыть ошибку",
                                        tint = danger,
                                        modifier = Modifier.size(16.dp)
                                    )
                                }
                            }
                        }
                    }

                    NavHost(
                        navController = navController,
                        startDestination = "connect",
                        modifier = Modifier.fillMaxSize()
                    ) {
                        composable("connect") { ConnectScreen(state = state, vm = vm) }
                        composable("account") { AccountScreen(state = state, vm = vm) }
                        composable("pairing") { PairingScreen(state = state, vm = vm) }
                        composable("agents") { AgentsScreen(state = state, vm = vm) }
                        composable("status") { StatusScreen(state = state, vm = vm) }
                    }
                }
            }
        }
    }
}

@Composable
private fun GlassTopBar(state: AppUiState, dark: Boolean) {
    val container = cpChromeContainer
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .background(container)
            .background(
                Brush.verticalGradient(
                    colors = if (dark) {
                        listOf(Color(0x22FFFFFF), Color(0x08FFFFFF), Color.Transparent)
                    } else {
                        listOf(Color(0xB3FFFFFF), Color(0x40FFFFFF), Color.Transparent)
                    }
                )
            )
            .drawBehind {
                // Верхняя светлая кромка.
                drawRect(
                    brush = Brush.horizontalGradient(
                        colors = if (dark) {
                            listOf(Color(0x00FFFFFF), Color(0x55D7EEFF), Color(0x22FFFFFF), Color(0x00FFFFFF))
                        } else {
                            listOf(Color(0x00FFFFFF), Color(0xAAFFFFFF), Color(0x6693B4E8), Color(0x00FFFFFF))
                        }
                    ),
                    topLeft = Offset(0f, 0f),
                    size = androidx.compose.ui.geometry.Size(size.width, 1.dp.toPx())
                )
                // Нижняя разделительная линия.
                drawRect(
                    brush = Brush.horizontalGradient(
                        colors = if (dark) {
                            listOf(Color(0x00FFFFFF), Color(0x55D7EEFF), Color(0x33A78BFA), Color(0x00FFFFFF))
                        } else {
                            listOf(Color(0x0093B4E8), Color(0x6693B4E8), Color(0x3393B4E8), Color(0x0093B4E8))
                        }
                    ),
                    topLeft = Offset(0f, size.height - 1.dp.toPx()),
                    size = androidx.compose.ui.geometry.Size(size.width, 1.dp.toPx())
                )
            }
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .windowInsetsPadding(WindowInsets.statusBars)
                .padding(horizontal = 18.dp, vertical = 12.dp)
        ) {
            Text(
                text = "CorePair",
                style = MaterialTheme.typography.headlineMedium,
                fontWeight = FontWeight.Bold,
                color = cpTextPrimary
            )
            Spacer(Modifier.height(2.dp))
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    text = "Компаньон для CoreIDE",
                    style = MaterialTheme.typography.bodyMedium,
                    color = cpTextSecondary
                )
                StatusPill(state = state)
            }
        }
    }
}

@Composable
private fun GlassBottomBar(
    currentRoute: String,
    dark: Boolean,
    onSelect: (String) -> Unit
) {
    val container = cpChromeContainer
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .background(container)
            .background(
                Brush.verticalGradient(
                    colors = if (dark) {
                        listOf(Color(0x10A78BFA), Color(0x18FFFFFF), Color(0x08FFFFFF))
                    } else {
                        listOf(Color(0x66FFFFFF), Color(0xCCF7FAFF), Color(0xEEF7FAFF))
                    }
                )
            )
            .drawBehind {
                // Верхняя светлая кромка - эффект "стеклянной" панели.
                drawRect(
                    brush = Brush.horizontalGradient(
                        colors = if (dark) {
                            listOf(Color(0x00FFFFFF), Color(0x88D7EEFF), Color(0x44A78BFA), Color(0x00FFFFFF))
                        } else {
                            listOf(Color(0x00FFFFFF), Color(0xCCFFFFFF), Color(0x8893B4E8), Color(0x00FFFFFF))
                        }
                    ),
                    topLeft = Offset(0f, 0f),
                    size = androidx.compose.ui.geometry.Size(size.width, 1.dp.toPx())
                )
            }
    ) {
        NavigationBar(
            containerColor = Color.Transparent,
            tonalElevation = 0.dp
        ) {
            DESTINATIONS.forEach { dest ->
                val selected = currentRoute == dest.route
                NavigationBarItem(
                    selected = selected,
                    onClick = { onSelect(dest.route) },
                    icon = { Icon(dest.icon, contentDescription = dest.label) },
                    label = { Text(dest.label, maxLines = 1) },
                    colors = NavigationBarItemDefaults.colors(
                        selectedIconColor = cpAccent,
                        selectedTextColor = cpAccent,
                        indicatorColor = cpAccent.copy(alpha = if (dark) 0.20f else 0.14f),
                        unselectedIconColor = cpTextSecondary,
                        unselectedTextColor = cpTextSecondary
                    )
                )
            }
        }
    }
}

@Composable
private fun StatusPill(state: AppUiState) {
    val (label, color) = when {
        state.busy -> "Загрузка" to cpWarnColor
        state.lastError.isNotBlank() -> "Ошибка" to cpDangerColor
        state.pairStatus == "pending" && state.pairCode.isNotBlank() -> "Сопряжение" to cpAccentSecondary
        state.token.isNotBlank() -> "Вход выполнен" to cpSuccessColor
        state.config != null || state.health != null -> "Подключено" to cpAccent
        else -> "Не подключено" to cpTextSecondary
    }
    val borderColor = color.copy(alpha = 0.28f)
    Surface(
        color = color.copy(alpha = if (CpGlassOnDark.current) 0.16f else 0.12f),
        shape = RoundedCornerShape(999.dp),
        border = androidx.compose.foundation.BorderStroke(1.dp, borderColor)
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            Surface(color = color, shape = RoundedCornerShape(999.dp), modifier = Modifier.size(7.dp)) {}
            Text(text = label, color = color, style = MaterialTheme.typography.labelMedium)
        }
    }
}
