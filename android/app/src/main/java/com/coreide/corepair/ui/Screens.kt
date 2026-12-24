package com.coreide.corepair.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Cloud
import androidx.compose.material.icons.filled.ContentCopy
import androidx.compose.material.icons.filled.Dns
import androidx.compose.material.icons.filled.ErrorOutline
import androidx.compose.material.icons.filled.Info
import androidx.compose.material.icons.filled.Key
import androidx.compose.material.icons.filled.Link
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Visibility
import androidx.compose.material.icons.filled.VisibilityOff
import androidx.compose.material.icons.filled.WarningAmber
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

@Composable
fun ConnectScreen(state: AppUiState, vm: AppViewModel) {
    LazyColumn(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        item {
            GlassPanel(title = "Server connection") {
                Text(
                    "Connect this app to the CorePair server running on your desktop or local network.",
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
                    modifier = Modifier.fillMaxWidth(),
                    supportingText = {
                        Text("Emulator: http://10.0.2.2:8787  |  Phone: http://<PC-LAN-IP>:8787")
                    }
                )
                Spacer(Modifier.height(8.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    Button(onClick = vm::saveServerAndCheck, enabled = !state.busy) {
                        Icon(Icons.Default.Dns, contentDescription = null)
                        Spacer(Modifier.size(8.dp))
                        Text(if (state.hasServerInfo) "Recheck" else "Save / Check")
                    }
                    OutlinedButton(
                        onClick = { vm.onServerUrlChange("http://10.0.2.2:8787") },
                        enabled = !state.busy
                    ) {
                        Text("Use emulator default")
                    }
                }
                Spacer(Modifier.height(8.dp))
                Text(
                    "Tip: on a physical phone, use your PC's LAN IP and allow port 8787 through the firewall.",
                    color = CpTextMuted,
                    style = MaterialTheme.typography.bodySmall
                )
            }
        }
        item {
            GlassPanel(title = "Connection status") {
                val cfg = state.config
                val health = state.health
                if (cfg == null && health == null) {
                    EmptyState(
                        icon = Icons.Default.Info,
                        title = "Not connected yet",
                        body = "Enter the server URL and tap Save / Check. This confirms the server is reachable and shows which auth mode is active."
                    )
                } else {
                    val mode = cfg?.mode ?: health?.auth_mode ?: "-"
                    val supa = cfg?.supabase_configured ?: health?.supabase_configured
                    StatusLine("Auth mode", modeLabel(mode))
                    StatusLine("Supabase configured", when (supa) {
                        null -> "unknown"
                        true -> "yes"
                        false -> "no (local/dev mode)"
                    })
                    StatusLine("Supabase URL", cfg?.supabase_url?.ifBlank { "(not set)" } ?: "(not set)")
                    if (health != null) {
                        StatusLine("Health", health.status.ifBlank { "-" })
                        StatusLine("Service", "${health.service} ${health.version}".trim().ifBlank { "-" })
                        StatusLine("Uptime", formatUptime(health.uptime_seconds))
                    } else {
                        StatusLine("Health", "Unavailable (config loaded)")
                    }
                }
                Spacer(Modifier.height(10.dp))
                InlineStatus(state = state)
                if (state.hasServerInfo && !state.busy && state.lastError.isBlank()) {
                    Spacer(Modifier.height(8.dp))
                    Text(
                        "Next: open Account to sign in, then Pairing to link this phone to your desktop agent.",
                        color = CpTextMuted,
                        style = MaterialTheme.typography.bodySmall
                    )
                }
            }
        }
    }
}

@Composable
fun AccountScreen(state: AppUiState, vm: AppViewModel) {
    var showPassword by remember { mutableStateOf(false) }
    val signedIn = state.isSignedIn

    LazyColumn(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        item {
            GlassPanel(title = "Account") {
                if (signedIn) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Default.CheckCircle, contentDescription = null, tint = CpSuccess, modifier = Modifier.size(20.dp))
                        Spacer(Modifier.width(8.dp))
                        Text("Signed in", color = CpSuccess, fontWeight = FontWeight.SemiBold)
                    }
                    Spacer(Modifier.height(8.dp))
                    StatusLine("Email", state.savedEmail.ifBlank { "-" })
                    StatusLine("Display name", state.savedDisplayName.ifBlank { "-" })
                    StatusLine("Auth mode", state.savedMode.ifBlank { "-" })
                    Spacer(Modifier.height(10.dp))
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        OutlinedButton(onClick = vm::loadProfile, enabled = !state.busy) { Text("Refresh profile") }
                        OutlinedButton(onClick = vm::logout, enabled = !state.busy) { Text("Sign out") }
                    }
                    Spacer(Modifier.height(6.dp))
                    Text(
                        "You can continue to Pairing to link this phone with a desktop agent.",
                        color = CpTextMuted,
                        style = MaterialTheme.typography.bodySmall
                    )
                } else {
                    Text(
                        "Sign in with the same account used by your desktop CorePair agent.",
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
                        visualTransformation = if (showPassword) VisualTransformation.None else PasswordVisualTransformation(),
                        leadingIcon = { Icon(Icons.Default.Key, contentDescription = null) },
                        trailingIcon = {
                            IconButton(onClick = { showPassword = !showPassword }) {
                                Icon(
                                    imageVector = if (showPassword) Icons.Default.VisibilityOff else Icons.Default.Visibility,
                                    contentDescription = if (showPassword) "Hide password" else "Show password"
                                )
                            }
                        },
                        modifier = Modifier.fillMaxWidth(),
                        supportingText = { Text("For a new account, use at least 6 characters.") }
                    )
                    Spacer(Modifier.height(8.dp))
                    OutlinedTextField(
                        value = state.displayName,
                        onValueChange = vm::onDisplayNameChange,
                        label = { Text("Display name (optional, for register)") },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth()
                    )
                    Spacer(Modifier.height(12.dp))
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        Button(
                            onClick = vm::login,
                            enabled = !state.busy && state.email.isNotBlank() && state.password.isNotBlank()
                        ) { Text("Sign in") }
                        OutlinedButton(
                            onClick = vm::register,
                            enabled = !state.busy && state.email.isNotBlank() && state.password.isNotBlank()
                        ) { Text("Create account") }
                    }
                    Spacer(Modifier.height(8.dp))
                    Text(
                        "If the server uses Supabase, email confirmation may be required before the first sign-in.",
                        color = CpTextMuted,
                        style = MaterialTheme.typography.bodySmall
                    )
                }
                Spacer(Modifier.height(8.dp))
                InlineStatus(state = state)
            }
        }
        if (signedIn) {
            item {
                GlassPanel(title = "Switch account") {
                    Text(
                        "To use a different account, sign out first. Your server URL and pairing history on this device stay saved.",
                        color = CpTextMuted,
                        style = MaterialTheme.typography.bodySmall
                    )
                }
            }
        }
    }
}

@Composable
fun PairingScreen(state: AppUiState, vm: AppViewModel) {
    val clipboard = LocalClipboardManager.current
    var copied by remember { mutableStateOf(false) }

    // Lightweight auto-poll while pairing is pending and a device code exists.
    LaunchedEffect(state.pairDeviceCode, state.pairStatus) {
        if (state.pairDeviceCode.isNotBlank() && state.pairStatus == "pending") {
            while (true) {
                delay(5000)
                val s = vm.ui.value
                if (s.pairDeviceCode.isBlank() || s.pairStatus != "pending" || s.busy) continue
                vm.pollPairStatus(manual = false)
            }
        }
    }
    LaunchedEffect(copied) {
        if (copied) {
            delay(2000)
            copied = false
        }
    }

    val pairStatus = state.pairStatus.ifBlank { if (state.pairCode.isNotBlank()) "pending" else "" }
    val isPending = pairStatus == "pending" && state.pairCode.isNotBlank()
    val isConfirmed = pairStatus == "confirmed"
    val isExpired = pairStatus == "expired"

    LazyColumn(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        item {
            GlassPanel(title = "Pair this phone") {
                Text(
                    "Link this phone to a CorePair desktop agent. The code is short-lived and safe to retry.",
                    color = CpTextMuted,
                    style = MaterialTheme.typography.bodyMedium
                )
                Spacer(Modifier.height(10.dp))
                StepLine("1", "Create a pairing code on this phone.")
                StepLine("2", "Open CorePair agent on your PC and enter the code.")
                StepLine("3", "Wait for confirmation (this screen checks automatically).")
                if (!state.isSignedIn) {
                    Spacer(Modifier.height(10.dp))
                    InfoBanner(
                        text = "Tip: sign in on the Account tab first if your setup requires an account. Pairing can still work on local/dev servers.",
                        color = CpWarn
                    )
                }
                Spacer(Modifier.height(12.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    Button(onClick = vm::createPairCode, enabled = !state.busy) {
                        Text(if (state.pairCode.isBlank() || isExpired || isConfirmed) "Create pairing code" else "Create new code")
                    }
                    OutlinedButton(
                        onClick = { vm.pollPairStatus(manual = true) },
                        enabled = !state.busy && state.pairDeviceCode.isNotBlank()
                    ) {
                        Text("Check now")
                    }
                }
                Spacer(Modifier.height(8.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    OutlinedButton(onClick = vm::refreshAgents, enabled = !state.busy) { Text("Refresh agents") }
                    if (state.pairCode.isNotBlank() || state.pairDeviceCode.isNotBlank()) {
                        TextButton(onClick = vm::clearPairingSession, enabled = !state.busy) { Text("Clear session") }
                    }
                }
                Spacer(Modifier.height(4.dp))
                InlineStatus(state = state)
            }
        }
        item {
            GlassPanel(title = "Pairing code") {
                if (state.pairCode.isBlank()) {
                    EmptyState(
                        icon = Icons.Default.Link,
                        title = "No active pairing code",
                        body = "Tap \"Create pairing code\" to generate a code. Then enter it in the desktop CorePair agent."
                    )
                } else {
                    val (badgeLabel, badgeColor, badgeIcon) = when {
                        isConfirmed -> Triple("Confirmed", CpSuccess, Icons.Default.CheckCircle)
                        isExpired -> Triple("Expired", CpDanger, Icons.Default.ErrorOutline)
                        isPending -> Triple("Pending confirmation", CpAccent2, Icons.Default.Info)
                        else -> Triple(pairStatus.ifBlank { "Unknown" }, CpTextMuted, Icons.Default.Info)
                    }
                    StatusBadge(label = badgeLabel, color = badgeColor, icon = badgeIcon)
                    Spacer(Modifier.height(10.dp))
                    Text("Code for desktop agent", color = CpTextMuted, style = MaterialTheme.typography.labelLarge)
                    Spacer(Modifier.height(6.dp))
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        SelectionContainer(modifier = Modifier.weight(1f)) {
                            Text(
                                text = state.pairCode,
                                style = MaterialTheme.typography.headlineMedium,
                                fontWeight = FontWeight.Bold,
                                color = if (isExpired) CpTextMuted else CpAccent,
                                fontFamily = FontFamily.Monospace
                            )
                        }
                        IconButton(onClick = {
                            clipboard.setText(AnnotatedString(state.pairCode))
                            copied = true
                        }) {
                            Icon(Icons.Default.ContentCopy, contentDescription = "Copy code", tint = CpAccent)
                        }
                    }
                    if (copied) {
                        Text("Code copied.", color = CpSuccess, style = MaterialTheme.typography.bodySmall)
                    }
                    if (state.pairExpiresIn > 0 && !isConfirmed) {
                        Spacer(Modifier.height(4.dp))
                        Text("Expires in about ${state.pairExpiresIn} seconds.", color = CpTextMuted, style = MaterialTheme.typography.bodySmall)
                    }
                    Spacer(Modifier.height(8.dp))
                    if (state.pairPollMessage.isNotBlank()) {
                        Text(state.pairPollMessage, color = CpText, style = MaterialTheme.typography.bodyMedium)
                    }
                    if (isPending) {
                        Spacer(Modifier.height(6.dp))
                        Text("Auto-checking every 5 seconds while this screen is open.", color = CpTextMuted, style = MaterialTheme.typography.bodySmall)
                    }
                    if (isExpired) {
                        Spacer(Modifier.height(8.dp))
                        InfoBanner("This code is no longer valid. Create a new pairing code and enter it on the desktop again.", CpWarn)
                    }
                    if (isConfirmed) {
                        Spacer(Modifier.height(8.dp))
                        InfoBanner("Pairing complete. If the agent does not appear yet, tap \"Refresh agents\" or open the Agents tab.", CpSuccess)
                    }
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
                    "Desktop agents registered on the selected CorePair server.",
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
                if (state.lastAgentsRefreshMs > 0L) {
                    Spacer(Modifier.height(6.dp))
                    Text(
                        "Last updated: ${formatTime(state.lastAgentsRefreshMs)}",
                        color = CpTextMuted,
                        style = MaterialTheme.typography.bodySmall
                    )
                }
                Spacer(Modifier.height(6.dp))
                InlineStatus(state = state)
            }
        }
        if (state.agents.isEmpty()) {
            item {
                GlassPanel {
                    EmptyState(
                        icon = Icons.Default.Dns,
                        title = "No agents found",
                        body = "If you just paired, tap Refresh. Otherwise check the server URL on Connect, then create a pairing code on the Pairing tab and confirm it in the desktop CorePair agent."
                    )
                }
            }
        } else {
            items(state.agents, key = { agentKey(it) }) { agent ->
                GlassPanel(title = agent.name.ifBlank { "Unnamed agent" }) {
                    val status = agent.status.ifBlank { "unknown" }
                    StatusBadge(
                        label = statusLabel(status),
                        color = agentStatusColor(status),
                        icon = if (status.equals("online", true) || status.equals("active", true)) Icons.Default.CheckCircle else Icons.Default.Info
                    )
                    Spacer(Modifier.height(8.dp))
                    StatusLine("Platform", agent.platform.ifBlank { "-" })
                    StatusLine("Status", status)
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
    val clipboard = LocalClipboardManager.current
    var copied by remember { mutableStateOf(false) }
    LaunchedEffect(copied) {
        if (copied) { delay(2000); copied = false }
    }

    LazyColumn(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        item {
            GlassPanel(title = "Current state") {
                StatusLine("Status", state.status)
                StatusLine("Busy", if (state.busy) "yes" else "no")
                StatusLine("Last error", state.lastError.ifBlank { "none" })
                Spacer(Modifier.height(10.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    OutlinedButton(onClick = vm::clearError, enabled = state.lastError.isNotBlank()) {
                        Text("Clear error")
                    }
                    OutlinedButton(onClick = {
                        clipboard.setText(AnnotatedString(buildDiagnostics(state)))
                        copied = true
                    }) {
                        Icon(Icons.Default.ContentCopy, contentDescription = null)
                        Spacer(Modifier.size(8.dp))
                        Text(if (copied) "Copied" else "Copy diagnostics")
                    }
                }
            }
        }
        item {
            GlassPanel(title = "Connection") {
                StatusLine("Server URL", state.serverUrl)
                val cfg = state.config
                val health = state.health
                StatusLine("Server mode", modeLabel(cfg?.mode ?: health?.auth_mode ?: ""))
                StatusLine("Supabase configured", when (cfg?.supabase_configured ?: health?.supabase_configured) {
                    null -> "unknown"
                    true -> "yes"
                    false -> "no"
                })
                StatusLine("Supabase URL", cfg?.supabase_url?.ifBlank { "(not set)" } ?: "(not set)")
                if (health != null) {
                    StatusLine("Health", health.status.ifBlank { "-" })
                    StatusLine("Version", health.version.ifBlank { "-" })
                    StatusLine("Uptime", formatUptime(health.uptime_seconds))
                } else {
                    StatusLine("Health", "Not loaded")
                }
            }
        }
        item {
            GlassPanel(title = "Session & pairing") {
                StatusLine("Signed in", if (state.isSignedIn) "yes" else "no")
                StatusLine("Email", state.savedEmail.ifBlank { "-" })
                StatusLine("Display name", state.savedDisplayName.ifBlank { "-" })
                StatusLine("Session mode", state.savedMode.ifBlank { "-" })
                StatusLine("Agents cached", state.agents.size.toString())
                StatusLine("Last pair code", state.pairCode.ifBlank { "-" })
                StatusLine("Pair status", state.pairStatus.ifBlank { "-" })
                if (state.lastAgentsRefreshMs > 0L) {
                    StatusLine("Agents refreshed", formatTime(state.lastAgentsRefreshMs))
                }
            }
        }
        item {
            GlassPanel(title = "Troubleshooting") {
                TroubleshootLine("Cannot connect", "Check server URL. Emulator uses 10.0.2.2; a real phone needs your PC LAN IP and open port 8787.")
                TroubleshootLine("Sign-in fails", "Confirm email/password and server auth mode. If Supabase is enabled, confirm the email first.")
                TroubleshootLine("No agents after pairing", "Refresh the Agents tab. Make sure the desktop agent is running and paired to the same server.")
                TroubleshootLine("Pair code expired", "Create a new code and enter it on the desktop within the time limit.")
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

@Composable
private fun InlineStatus(state: AppUiState) {
    if (state.busy) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            CircularProgressIndicator(modifier = Modifier.size(18.dp), strokeWidth = 2.dp)
            Spacer(Modifier.width(10.dp))
            Text(state.status, color = CpTextMuted, style = MaterialTheme.typography.bodySmall)
        }
    } else {
        Text(
            text = state.status,
            color = if (state.lastError.isBlank()) CpTextMuted else CpWarn,
            style = MaterialTheme.typography.bodySmall
        )
    }
}

@Composable
private fun EmptyState(icon: androidx.compose.ui.graphics.vector.ImageVector, title: String, body: String) {
    Column(modifier = Modifier.fillMaxWidth().padding(vertical = 6.dp)) {
        Icon(icon, contentDescription = null, tint = CpTextMuted, modifier = Modifier.size(28.dp))
        Spacer(Modifier.height(8.dp))
        Text(title, color = CpText, fontWeight = FontWeight.SemiBold)
        Spacer(Modifier.height(4.dp))
        Text(body, color = CpTextMuted, style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun StepLine(number: String, text: String) {
    Row(modifier = Modifier.padding(vertical = 3.dp), verticalAlignment = Alignment.Top) {
        Surface(color = Color(0x334CC9FF), shape = MaterialTheme.shapes.small) {
            Text(
                number,
                color = CpAccent,
                style = MaterialTheme.typography.labelMedium,
                modifier = Modifier.padding(horizontal = 7.dp, vertical = 2.dp),
                fontWeight = FontWeight.Bold
            )
        }
        Spacer(Modifier.width(10.dp))
        Text(text, color = CpTextMuted, style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun StatusBadge(
    label: String,
    color: Color,
    icon: androidx.compose.ui.graphics.vector.ImageVector
) {
    Surface(color = color.copy(alpha = 0.14f), shape = MaterialTheme.shapes.large) {
        Row(
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Icon(icon, contentDescription = null, tint = color, modifier = Modifier.size(14.dp))
            Spacer(Modifier.width(6.dp))
            Text(label, color = color, style = MaterialTheme.typography.labelMedium, fontWeight = FontWeight.Medium)
        }
    }
}

@Composable
private fun InfoBanner(text: String, color: Color) {
    Surface(color = color.copy(alpha = 0.10f), shape = MaterialTheme.shapes.medium) {
        Row(modifier = Modifier.padding(10.dp), verticalAlignment = Alignment.Top) {
            Icon(Icons.Default.WarningAmber, contentDescription = null, tint = color, modifier = Modifier.size(16.dp))
            Spacer(Modifier.width(8.dp))
            Text(text, color = CpText, style = MaterialTheme.typography.bodySmall)
        }
    }
}

@Composable
private fun TroubleshootLine(problem: String, solution: String) {
    Column(modifier = Modifier.padding(vertical = 4.dp)) {
        Text(problem, color = CpText, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyMedium)
        Text(solution, color = CpTextMuted, style = MaterialTheme.typography.bodySmall)
    }
}

private fun agentKey(agent: com.coreide.corepair.data.AgentDevice): String {
    return agent.id.ifBlank { "${agent.name}|${agent.platform}|${agent.paired_at ?: ""}" }
}

private fun modeLabel(mode: String): String = when (mode.lowercase(Locale.ROOT)) {
    "supabase" -> "Supabase"
    "local" -> "Local (dev)"
    "" -> "unknown"
    else -> mode
}

private fun statusLabel(status: String): String = when (status.lowercase(Locale.ROOT)) {
    "online", "active" -> "Online"
    "offline" -> "Offline"
    "pending" -> "Pending"
    "unknown", "" -> "Unknown"
    else -> status.replaceFirstChar { if (it.isLowerCase()) it.titlecase(Locale.ROOT) else it.toString() }
}

private fun agentStatusColor(status: String): Color = when (status.lowercase(Locale.ROOT)) {
    "online", "active" -> CpSuccess
    "offline" -> CpDanger
    "pending" -> CpWarn
    else -> CpTextMuted
}

private fun formatUptime(seconds: Long): String {
    if (seconds <= 0) return "0s"
    val h = seconds / 3600
    val m = (seconds % 3600) / 60
    val s = seconds % 60
    return when {
        h > 0 -> "${h}h ${m}m ${s}s"
        m > 0 -> "${m}m ${s}s"
        else -> "${s}s"
    }
}

private fun formatTime(ms: Long): String {
    return try {
        SimpleDateFormat("HH:mm:ss", Locale.getDefault()).format(Date(ms))
    } catch (_: Throwable) {
        ms.toString()
    }
}

private fun buildDiagnostics(state: AppUiState): String {
    val cfg = state.config
    val health = state.health
    return buildString {
        appendLine("CorePair Android diagnostics")
        appendLine("status=${state.status}")
        appendLine("busy=${state.busy}")
        appendLine("last_error=${state.lastError.ifBlank { "none" }}")
        appendLine("server_url=${state.serverUrl}")
        appendLine("server_mode=${cfg?.mode ?: health?.auth_mode ?: "unknown"}")
        appendLine("supabase_configured=${cfg?.supabase_configured ?: health?.supabase_configured}")
        appendLine("supabase_url=${cfg?.supabase_url ?: ""}")
        appendLine("health=${health?.status ?: "unknown"}")
        appendLine("version=${health?.version ?: ""}")
        appendLine("uptime_seconds=${health?.uptime_seconds ?: 0}")
        appendLine("signed_in=${state.isSignedIn}")
        appendLine("saved_email=${state.savedEmail}")
        appendLine("saved_mode=${state.savedMode}")
        appendLine("agents_count=${state.agents.size}")
        appendLine("pair_status=${state.pairStatus}")
        appendLine("has_pair_code=${state.pairCode.isNotBlank()}")
    }
}
