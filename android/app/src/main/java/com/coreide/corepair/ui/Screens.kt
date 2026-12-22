package com.coreide.corepair.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Cloud
import androidx.compose.material.icons.filled.ContentCopy
import androidx.compose.material.icons.filled.Dns
import androidx.compose.material.icons.filled.Key
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay

@Composable
fun ConnectScreen(state: AppUiState, vm: AppViewModel) {
    LazyColumn(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        item {
            GlassPanel(title = "Server connection") {
                Text(
                    "Set the CorePair server address. For Android Emulator use http://10.0.2.2:8787.",
                    color = CpTextMuted,
                    style = MaterialTheme.typography.bodyMedium
                )
                Spacer(Modifier.height(12.dp))
                OutlinedTextField(
                    value = state.serverUrl,
                    onValueChange = vm::onServerUrlChange,
                    label = { Text("CorePair server URL") },
                    singleLine = true,
                    leadingIcon = { Icon(Icons.Default.Cloud, contentDescription = null) },
                    modifier = Modifier.fillMaxWidth()
                )
                Spacer(Modifier.height(12.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    Button(onClick = vm::saveServerAndCheck, enabled = !state.busy) {
                        Icon(Icons.Default.Dns, contentDescription = null)
                        Spacer(Modifier.size(8.dp))
                        Text("Save / Check")
                    }
                    OutlinedButton(onClick = vm::refreshAgents, enabled = !state.busy) {
                        Icon(Icons.Default.Refresh, contentDescription = null)
                        Spacer(Modifier.size(8.dp))
                        Text("Refresh agents")
                    }
                }
            }
        }
        item {
            GlassPanel(title = "Server status") {
                val cfg = state.config
                val health = state.health
                if (cfg == null && health == null) {
                    StatusLine("Config", "Not loaded yet")
                    StatusLine("Hint", "Tap Save / Check to detect auth mode")
                } else {
                    StatusLine("Auth mode", cfg?.mode ?: health?.auth_mode ?: "-")
                    StatusLine("Supabase configured", when (cfg?.supabase_configured ?: health?.supabase_configured) {
                        null -> "-"
                        true -> "yes"
                        false -> "no"
                    })
                    StatusLine("Supabase URL", cfg?.supabase_url ?: "(not set)")
                    if (health != null) {
                        StatusLine("Health", health.status.ifBlank { "-" })
                        StatusLine("Service", "${health.service} ${health.version}".trim())
                        StatusLine("Uptime", "${health.uptime_seconds}s")
                    }
                }
                Spacer(Modifier.height(8.dp))
                Text(
                    if (state.busy) "Working..." else state.status,
                    color = if (state.lastError.isBlank()) CpText else CpWarn,
                    style = MaterialTheme.typography.bodyMedium
                )
                if (state.busy) {
                    Spacer(Modifier.height(10.dp))
                    CircularProgressIndicator(modifier = Modifier.size(22.dp), strokeWidth = 2.dp)
                }
            }
        }
    }
}

@Composable
fun AccountScreen(state: AppUiState, vm: AppViewModel) {
    LazyColumn(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        item {
            GlassPanel(title = "Sign in / Register") {
                Text(
                    "Use the same account as the desktop CorePair agent. If Supabase is configured on the server, auth goes through Supabase.",
                    color = CpTextMuted,
                    style = MaterialTheme.typography.bodyMedium
                )
                Spacer(Modifier.height(12.dp))
                OutlinedTextField(
                    value = state.email,
                    onValueChange = vm::onEmailChange,
                    label = { Text("Email") },
                    singleLine = true,
                    leadingIcon = { Icon(Icons.Default.Person, contentDescription = null) },
                    modifier = Modifier.fillMaxWidth()
                )
                Spacer(Modifier.height(8.dp))
                OutlinedTextField(
                    value = state.password,
                    onValueChange = vm::onPasswordChange,
                    label = { Text("Password") },
                    singleLine = true,
                    visualTransformation = PasswordVisualTransformation(),
                    leadingIcon = { Icon(Icons.Default.Key, contentDescription = null) },
                    modifier = Modifier.fillMaxWidth()
                )
                Spacer(Modifier.height(8.dp))
                OutlinedTextField(
                    value = state.displayName,
                    onValueChange = vm::onDisplayNameChange,
                    label = { Text("Display name (for register)") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth()
                )
                Spacer(Modifier.height(12.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    Button(onClick = vm::register, enabled = !state.busy) { Text("Register") }
                    OutlinedButton(onClick = vm::login, enabled = !state.busy) { Text("Login") }
                }
            }
        }
        item {
            GlassPanel(title = "Session") {
                val signedIn = state.token.isNotBlank()
                StatusLine("Local session", if (signedIn) "active" else "none")
                StatusLine("Email", state.savedEmail.ifBlank { "-" })
                StatusLine("Display name", state.savedDisplayName.ifBlank { "-" })
                StatusLine("Auth mode", state.savedMode.ifBlank { "-" })
                Spacer(Modifier.height(12.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    OutlinedButton(onClick = vm::loadProfile, enabled = !state.busy) { Text("Load profile") }
                    OutlinedButton(onClick = vm::logout, enabled = !state.busy) { Text("Logout") }
                }
                if (state.busy) {
                    Spacer(Modifier.height(10.dp))
                    CircularProgressIndicator(modifier = Modifier.size(22.dp), strokeWidth = 2.dp)
                }
            }
        }
    }
}

@Composable
fun PairingScreen(state: AppUiState, vm: AppViewModel) {
    val clipboard = LocalClipboardManager.current

    // Lightweight auto-poll while pairing is pending and a device code exists.
    LaunchedEffect(state.pairDeviceCode, state.pairStatus) {
        if (state.pairDeviceCode.isNotBlank() && state.pairStatus == "pending") {
            while (true) {
                delay(5000)
                val s = vm.ui.value
                if (s.pairDeviceCode.isBlank() || s.pairStatus != "pending" || s.busy) continue
                vm.pollPairStatus()
            }
        }
    }

    LazyColumn(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        item {
            GlassPanel(title = "Pair this phone with a desktop agent") {
                Text(
                    "Create a short-lived pairing code, then enter it in the CorePair agent running on your PC.",
                    color = CpTextMuted,
                    style = MaterialTheme.typography.bodyMedium
                )
                Spacer(Modifier.height(12.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    Button(onClick = vm::createPairCode, enabled = !state.busy) { Text("Create pair code") }
                    OutlinedButton(onClick = vm::pollPairStatus, enabled = !state.busy) { Text("Check status") }
                }
                Spacer(Modifier.height(8.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    OutlinedButton(onClick = vm::refreshAgents, enabled = !state.busy) { Text("Refresh agents") }
                    OutlinedButton(onClick = vm::clearPairingSession, enabled = !state.busy) { Text("Clear") }
                }
                if (state.busy) {
                    Spacer(Modifier.height(10.dp))
                    CircularProgressIndicator(modifier = Modifier.size(22.dp), strokeWidth = 2.dp)
                }
            }
        }
        item {
            GlassPanel(title = "Pair code") {
                if (state.pairCode.isBlank()) {
                    Text("No code yet.", color = CpTextMuted)
                } else {
                    Text("User code", color = CpTextMuted, style = MaterialTheme.typography.labelLarge)
                    Spacer(Modifier.height(6.dp))
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        SelectionContainer(modifier = Modifier.weight(1f)) {
                            Text(
                                text = state.pairCode,
                                style = MaterialTheme.typography.headlineMedium,
                                fontWeight = FontWeight.Bold,
                                color = CpAccent,
                                fontFamily = FontFamily.Monospace
                            )
                        }
                        IconButton(onClick = { clipboard.setText(AnnotatedString(state.pairCode)) }) {
                            Icon(Icons.Default.ContentCopy, contentDescription = "Copy code", tint = CpAccent)
                        }
                    }
                    if (state.pairExpiresIn > 0) {
                        Spacer(Modifier.height(6.dp))
                        Text("Expires in ~${state.pairExpiresIn} seconds", color = CpTextMuted)
                    }
                    Spacer(Modifier.height(8.dp))
                    StatusLine("Pair status", state.pairStatus.ifBlank { "pending" })
                    if (state.pairDeviceCode.isNotBlank()) {
                        StatusLine("Device code", state.pairDeviceCode)
                    }
                    if (state.pairPollMessage.isNotBlank()) {
                        Spacer(Modifier.height(6.dp))
                        Text(state.pairPollMessage, color = CpTextMuted, style = MaterialTheme.typography.bodySmall)
                    }
                    Spacer(Modifier.height(8.dp))
                    Text(
                        "Open CorePair agent on desktop and submit this code in the pairing flow. This screen auto-checks status every few seconds while pending.",
                        color = CpTextMuted,
                        style = MaterialTheme.typography.bodySmall
                    )
                }
            }
        }
    }
}

@Composable
fun AgentsScreen(state: AppUiState, vm: AppViewModel) {
    LazyColumn(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        item {
            GlassPanel(title = "Paired agents") {
                Text(
                    "Agents registered on the selected CorePair server. Refresh after pairing from desktop.",
                    color = CpTextMuted,
                    style = MaterialTheme.typography.bodyMedium
                )
                Spacer(Modifier.height(12.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                    OutlinedButton(onClick = vm::refreshAgents, enabled = !state.busy) {
                        Icon(Icons.Default.Refresh, contentDescription = null)
                        Spacer(Modifier.size(8.dp))
                        Text("Refresh")
                    }
                    if (state.busy) {
                        CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.dp)
                    }
                    Spacer(Modifier.weight(1f))
                    Text("Total: ${state.agents.size}", color = CpTextMuted)
                }
            }
        }
        if (state.agents.isEmpty()) {
            item {
                GlassPanel {
                    Text("No agents found.", color = CpTextMuted)
                    Spacer(Modifier.height(4.dp))
                    Text("If you just paired, tap Refresh. If the list stays empty, verify server URL and pairing flow.", color = CpTextMuted, style = MaterialTheme.typography.bodySmall)
                }
            }
        } else {
            items(state.agents, key = { it.id.ifBlank { it.name + it.platform + (it.paired_at ?: "") } }) { agent ->
                GlassPanel(title = agent.name.ifBlank { "Agent" }) {
                    StatusLine("Platform", agent.platform.ifBlank { "-" })
                    StatusLine("Status", agent.status.ifBlank { "unknown" })
                    StatusLine("Agent ID", agent.id.ifBlank { "-" })
                    if (!agent.client_version.isNullOrBlank()) StatusLine("Client version", agent.client_version)
                    if (agent.capabilities.isNotEmpty()) StatusLine("Capabilities", agent.capabilities.joinToString(", "))
                    if (!agent.paired_at.isNullOrBlank()) StatusLine("Paired at", agent.paired_at)
                    if (!agent.last_seen_at.isNullOrBlank()) StatusLine("Last seen", agent.last_seen_at)
                }
            }
        }
    }
}

@Composable
fun StatusScreen(state: AppUiState, vm: AppViewModel) {
    LazyColumn(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        item {
            GlassPanel(title = "Runtime status") {
                StatusLine("Current status", state.status)
                StatusLine("Busy", if (state.busy) "yes" else "no")
                StatusLine("Last error", state.lastError.ifBlank { "none" })
                Spacer(Modifier.height(10.dp))
                OutlinedButton(onClick = vm::clearError, enabled = state.lastError.isNotBlank()) {
                    Text("Clear error")
                }
            }
        }
        item {
            GlassPanel(title = "Connection") {
                StatusLine("Server URL", state.serverUrl)
                val cfg = state.config
                val health = state.health
                StatusLine("Server mode", cfg?.mode ?: health?.auth_mode ?: "(unknown)")
                StatusLine("Supabase configured", when (cfg?.supabase_configured ?: health?.supabase_configured) {
                    null -> "(unknown)"
                    true -> "yes"
                    false -> "no"
                })
                StatusLine("Supabase URL", cfg?.supabase_url ?: "(not set / unknown)")
                if (health != null) {
                    StatusLine("Health", health.status)
                    StatusLine("Version", health.version)
                    StatusLine("Uptime (s)", health.uptime_seconds.toString())
                }
            }
        }
        item {
            GlassPanel(title = "Session") {
                StatusLine("Signed in", if (state.token.isNotBlank()) "yes" else "no")
                StatusLine("Email", state.savedEmail.ifBlank { "-" })
                StatusLine("Display name", state.savedDisplayName.ifBlank { "-" })
                StatusLine("Session mode", state.savedMode.ifBlank { "-" })
                StatusLine("Agents cached", state.agents.size.toString())
                StatusLine("Last pair code", state.pairCode.ifBlank { "-" })
                StatusLine("Pair status", state.pairStatus.ifBlank { "-" })
            }
        }
        item {
            GlassPanel(title = "Notes") {
                Text(
                    "This companion app uses CorePair REST endpoints (/health, /api/v1/auth/*, /api/v1/pair/*, /api/v1/agents). " +
                        "Supabase auth is handled by CorePair server when configured. Next steps: refresh-token flow, secure storage, deep links, and push updates.",
                    color = CpTextMuted,
                    style = MaterialTheme.typography.bodySmall
                )
            }
        }
    }
}

@Composable
fun StatusLine(label: String, value: String) {
    Row(modifier = Modifier.fillMaxWidth().padding(vertical = 3.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        Text(
            text = label,
            color = CpTextMuted,
            style = MaterialTheme.typography.bodyMedium,
            modifier = Modifier.weight(0.9f)
        )
        Text(
            text = value,
            color = CpText,
            style = MaterialTheme.typography.bodyMedium,
            fontWeight = FontWeight.Medium,
            modifier = Modifier.weight(1.1f)
        )
    }
}
