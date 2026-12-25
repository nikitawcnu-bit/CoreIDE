package com.coreide.corepair.ui

import androidx.compose.foundation.layout.Arrangement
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
    Dest("connect", "Connect", Icons.Default.Cloud),
    Dest("account", "Account", Icons.Default.Person),
    Dest("pairing", "Pairing", Icons.Default.Link),
    Dest("agents", "Agents", Icons.Default.Devices),
    Dest("status", "Status", Icons.Default.Info)
)

@Composable
fun CorePairApp(vm: AppViewModel = viewModel()) {
    val state by vm.ui.collectAsState()
    val navController = rememberNavController()
    val backStack by navController.currentBackStackEntryAsState()
    val currentRoute = backStack?.destination?.route ?: "connect"

    CorePairTheme {
        val danger = cpDangerColor
        LiquidGlassBackground {
            Scaffold(
                containerColor = Color.Transparent,
                contentWindowInsets = WindowInsets(0, 0, 0, 0),
                topBar = {
                    Surface(color = Color.Transparent) {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .windowInsetsPadding(WindowInsets.statusBars)
                                .padding(horizontal = 18.dp, vertical = 10.dp)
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
                                    text = "Android companion",
                                    style = MaterialTheme.typography.bodyMedium,
                                    color = cpTextSecondary
                                )
                                StatusPill(state = state)
                            }
                        }
                    }
                },
                bottomBar = {
                    NavigationBar(
                        containerColor = MaterialTheme.colorScheme.surface.copy(alpha = if (CpGlassOnDark.current) 0.82f else 0.92f),
                        tonalElevation = 0.dp
                    ) {
                        DESTINATIONS.forEach { dest ->
                            val selected = currentRoute == dest.route
                            NavigationBarItem(
                                selected = selected,
                                onClick = {
                                    navController.navigate(dest.route) {
                                        popUpTo(navController.graph.findStartDestination().id) {
                                            saveState = true
                                        }
                                        launchSingleTop = true
                                        restoreState = true
                                    }
                                },
                                icon = { Icon(dest.icon, contentDescription = dest.label) },
                                label = { Text(dest.label, maxLines = 1) },
                                colors = NavigationBarItemDefaults.colors(
                                    selectedIconColor = cpAccent,
                                    selectedTextColor = cpAccent,
                                    indicatorColor = cpAccent.copy(alpha = 0.18f),
                                    unselectedIconColor = cpTextSecondary,
                                    unselectedTextColor = cpTextSecondary
                                )
                            )
                        }
                    }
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
                            shape = MaterialTheme.shapes.medium,
                            modifier = Modifier.fillMaxWidth().padding(bottom = 10.dp)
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
                                        contentDescription = "Dismiss error",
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
private fun StatusPill(state: AppUiState) {
    val (label, color) = when {
        state.busy -> "Busy" to cpWarnColor
        state.lastError.isNotBlank() -> "Error" to cpDangerColor
        state.pairStatus == "pending" && state.pairCode.isNotBlank() -> "Pairing" to cpAccentSecondary
        state.token.isNotBlank() -> "Signed in" to cpSuccessColor
        state.config != null || state.health != null -> "Connected" to cpAccent
        else -> "Idle" to cpTextSecondary
    }
    Surface(
        color = color.copy(alpha = 0.16f),
        shape = MaterialTheme.shapes.large
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            Surface(color = color, shape = MaterialTheme.shapes.large, modifier = Modifier.size(7.dp)) {}
            Text(text = label, color = color, style = MaterialTheme.typography.labelMedium)
        }
    }
}

