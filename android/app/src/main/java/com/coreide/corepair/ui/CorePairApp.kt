package com.coreide.corepair.ui

import android.app.Application
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import com.coreide.corepair.data.AgentDevice
import com.coreide.corepair.data.AuthConfigResponse
import com.coreide.corepair.data.CorePairApi
import com.coreide.corepair.data.SessionStore
import kotlinx.coroutines.launch

private val GlassBg = Brush.verticalGradient(
    listOf(Color(0xFF12284A), Color(0xFF08111F))
)
private val GlassCard = Color(0x22FFFFFF)
private val GlassBorder = Color(0x44FFFFFF)

@Composable
fun CorePairApp() {
    val context = LocalContext.current
    val app = context.applicationContext as Application
    val store = remember { SessionStore(app) }
    val api = remember { CorePairApi() }
    val scope = rememberCoroutineScope()

    val savedUrl by store.serverUrl.collectAsState(initial = "http://10.0.2.2:8787")
    val savedToken by store.token.collectAsState(initial = "")
    val savedEmail by store.email.collectAsState(initial = "")
    val savedName by store.displayName.collectAsState(initial = "")
    val savedMode by store.mode.collectAsState(initial = "")

    var serverUrl by remember { mutableStateOf("") }
    var email by remember { mutableStateOf("") }
    var password by remember { mutableStateOf("") }
    var displayName by remember { mutableStateOf("") }
    var status by remember { mutableStateOf("Ready") }
    var config by remember { mutableStateOf<AuthConfigResponse?>(null) }
    var agents by remember { mutableStateOf<List<AgentDevice>>(emptyList()) }
    var pairCode by remember { mutableStateOf("") }

    LaunchedEffect(savedUrl) { if (serverUrl.isBlank()) serverUrl = savedUrl }

    fun refreshConfig() {
        scope.launch {
            status = "Checking server config..."
            val res = api.getConfig(serverUrl)
            res.onSuccess {
                config = it
                status = "Server mode: ${it.mode}" + if (it.supabase_configured) " (Supabase configured)" else " (Supabase not configured)"
            }.onFailure { status = "Config error: ${it.message}" }
        }
    }

    fun refreshAgents() {
        scope.launch {
            status = "Loading agents..."
            api.listAgents(serverUrl).onSuccess {
                agents = it.agents
                status = "Agents loaded: ${it.agents.size}"
            }.onFailure { status = "Agents error: ${it.message}" }
        }
    }

    MaterialTheme(colorScheme = darkColorScheme(primary = Color(0xFF7DD3FC), secondary = Color(0xFFA78BFA))) {
        Surface(modifier = Modifier.fillMaxSize(), color = Color.Transparent) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(GlassBg)
                    .padding(16.dp)
            ) {
                LazyColumn(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    item {
                        Text("CorePair", style = MaterialTheme.typography.headlineMedium, fontWeight = FontWeight.Bold, color = Color.White)
                        Text("Android companion (skeleton)", color = Color(0xFFB9C9DD))
                    }

                    item {
                        GlassCardBlock(title = "Server") {
                            OutlinedTextField(
                                value = serverUrl,
                                onValueChange = { serverUrl = it },
                                label = { Text("CorePair server URL") },
                                modifier = Modifier.fillMaxWidth(),
                                singleLine = true
                            )
                            Spacer(Modifier.height(8.dp))
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Button(onClick = {
                                    scope.launch { store.saveServerUrl(serverUrl); refreshConfig() }
                                }) { Text("Save / Check") }
                                OutlinedButton(onClick = { refreshAgents() }) { Text("Load agents") }
                            }
                            Spacer(Modifier.height(8.dp))
                            val cfg = config
                            Text(
                                text = when {
                                    cfg == null -> "Config not loaded yet."
                                    cfg.supabase_configured -> "Auth mode: Supabase (${cfg.supabase_url ?: "configured"})."
                                    else -> "Auth mode: local in-memory. Supabase is not configured on server (set SUPABASE_URL and SUPABASE_ANON_KEY)."
                                },
                                color = Color(0xFFD7E7FB)
                            )
                        }
                    }

                    item {
                        GlassCardBlock(title = "Account (Supabase / Local)") {
                            OutlinedTextField(value = email, onValueChange = { email = it }, label = { Text("Email") }, modifier = Modifier.fillMaxWidth(), singleLine = true)
                            Spacer(Modifier.height(8.dp))
                            OutlinedTextField(value = password, onValueChange = { password = it }, label = { Text("Password") }, modifier = Modifier.fillMaxWidth(), singleLine = true, visualTransformation = PasswordVisualTransformation())
                            Spacer(Modifier.height(8.dp))
                            OutlinedTextField(value = displayName, onValueChange = { displayName = it }, label = { Text("Display name (register)") }, modifier = Modifier.fillMaxWidth(), singleLine = true)
                            Spacer(Modifier.height(8.dp))
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Button(onClick = {
                                    scope.launch {
                                        status = "Registering..."
                                        api.register(serverUrl, email.trim(), password, displayName.trim().ifBlank { null })
                                            .onSuccess {
                                                if (it.token.isBlank()) {
                                                    status = "Registered. Email confirmation may be required before login."
                                                } else {
                                                    store.saveSession(it)
                                                    status = "Registered and signed in (${it.mode})"
                                                }
                                            }.onFailure { status = "Register error: ${it.message}" }
                                    }
                                }) { Text("Register") }
                                OutlinedButton(onClick = {
                                    scope.launch {
                                        status = "Signing in..."
                                        api.login(serverUrl, email.trim(), password)
                                            .onSuccess {
                                                store.saveSession(it)
                                                status = "Signed in (${it.mode})"
                                            }.onFailure { status = "Login error: ${it.message}" }
                                    }
                                }) { Text("Login") }
                            }
                            Spacer(Modifier.height(8.dp))
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                OutlinedButton(onClick = {
                                    scope.launch {
                                        if (savedToken.isBlank()) { status = "No local session token."; return@launch }
                                        status = "Loading profile..."
                                        api.me(serverUrl, savedToken)
                                            .onSuccess { status = "Profile: ${it.email} (${it.display_name})" }
                                            .onFailure { status = "Profile error: ${it.message}" }
                                    }
                                }) { Text("Profile") }
                                OutlinedButton(onClick = {
                                    scope.launch {
                                        if (savedToken.isNotBlank()) {
                                            api.logout(serverUrl, savedToken)
                                        }
                                        store.clearSession()
                                        status = "Signed out (local session cleared)."
                                    }
                                }) { Text("Logout") }
                            }
                            Spacer(Modifier.height(8.dp))
                            Text("Local session: ${if (savedToken.isBlank()) "none" else savedEmail.ifBlank { "(token saved)" }}", color = Color(0xFFD7E7FB))
                            if (savedName.isNotBlank() || savedMode.isNotBlank()) {
                                Text("Name: $savedName | Mode: $savedMode", color = Color(0xFFB9C9DD))
                            }
                        }
                    }

                    item {
                        GlassCardBlock(title = "Pairing / Agents") {
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Button(onClick = {
                                    scope.launch {
                                        status = "Creating pair code..."
                                        api.createPairCode(serverUrl, "Android (CorePair skeleton)", "android")
                                            .onSuccess { pairCode = it.user_code; status = "Pair code created" }
                                            .onFailure { status = "Pair code error: ${it.message}" }
                                    }
                                }) { Text("Create pair code") }
                                OutlinedButton(onClick = { refreshAgents() }) { Text("Refresh") }
                            }
                            if (pairCode.isNotBlank()) {
                                Spacer(Modifier.height(8.dp))
                                Text("Pair code: $pairCode", color = Color.White, fontWeight = FontWeight.Bold)
                            }
                            Spacer(Modifier.height(8.dp))
                            Text("Agents: ${agents.size}", color = Color(0xFFD7E7FB))
                        }
                    }

                    items(agents) { agent ->
                        GlassCardBlock(title = agent.name.ifBlank { "Agent" }) {
                            Text("Platform: ${agent.platform}", color = Color(0xFFD7E7FB))
                            Text("Status: ${agent.status}", color = Color(0xFFD7E7FB))
                            Text("ID: ${agent.id}", color = Color(0xFFB9C9DD), style = MaterialTheme.typography.bodySmall)
                        }
                    }

                    item {
                        GlassCardBlock(title = "Status") {
                            Text(status, color = Color.White)
                        }
                        Spacer(Modifier.height(24.dp))
                    }
                }
            }
        }
    }
}

@Composable
private fun GlassCardBlock(title: String, content: @Composable ColumnScope.() -> Unit) {
    Card(
        colors = CardDefaults.cardColors(containerColor = GlassCard),
        shape = RoundedCornerShape(20.dp),
        border = androidx.compose.foundation.BorderStroke(1.dp, GlassBorder),
        modifier = Modifier.fillMaxWidth()
    ) {
        Column(modifier = Modifier.padding(16.dp)) {
            Text(title, style = MaterialTheme.typography.titleMedium, color = Color.White, fontWeight = FontWeight.SemiBold)
            Spacer(Modifier.height(8.dp))
            content()
        }
    }
}
