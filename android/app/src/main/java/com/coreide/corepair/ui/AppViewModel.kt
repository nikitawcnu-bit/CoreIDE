package com.coreide.corepair.ui

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.coreide.corepair.data.AgentDevice
import com.coreide.corepair.data.AuthConfigResponse
import com.coreide.corepair.data.CorePairApi
import com.coreide.corepair.data.HealthResponse
import com.coreide.corepair.data.SessionStore
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

data class AppUiState(
    val serverUrl: String = "http://10.0.2.2:8787",
    val email: String = "",
    val password: String = "",
    val displayName: String = "",
    val token: String = "",
    val savedEmail: String = "",
    val savedDisplayName: String = "",
    val savedMode: String = "",
    val config: AuthConfigResponse? = null,
    val health: HealthResponse? = null,
    val agents: List<AgentDevice> = emptyList(),
    val pairCode: String = "",
    val pairDeviceCode: String = "",
    val pairExpiresIn: Long = 0,
    val pairStatus: String = "",
    val pairPollMessage: String = "",
    val status: String = "Ready",
    val busy: Boolean = false,
    val lastError: String = ""
)

class AppViewModel(app: Application) : AndroidViewModel(app) {
    private val store = SessionStore(app)
    private val api = CorePairApi()

    private val _ui = MutableStateFlow(AppUiState())
    val ui: StateFlow<AppUiState> = _ui.asStateFlow()

    private var initializedUrl = false

    init {
        observeStore()
    }

    private fun observeStore() {
        viewModelScope.launch {
            store.serverUrl.collect { url ->
                _ui.update { current ->
                    val nextUrl = if (!initializedUrl && current.serverUrl == "http://10.0.2.2:8787") url else current.serverUrl
                    initializedUrl = true
                    current.copy(serverUrl = nextUrl)
                }
            }
        }
        viewModelScope.launch {
            store.token.collect { token -> _ui.update { it.copy(token = token) } }
        }
        viewModelScope.launch {
            store.email.collect { email -> _ui.update { it.copy(savedEmail = email) } }
        }
        viewModelScope.launch {
            store.displayName.collect { name -> _ui.update { it.copy(savedDisplayName = name) } }
        }
        viewModelScope.launch {
            store.mode.collect { mode -> _ui.update { it.copy(savedMode = mode) } }
        }
        viewModelScope.launch {
            store.lastDeviceCode.collect { code -> _ui.update { it.copy(pairDeviceCode = code) } }
        }
        viewModelScope.launch {
            store.lastUserCode.collect { code -> _ui.update { it.copy(pairCode = code) } }
        }
    }

    fun onServerUrlChange(v: String) = _ui.update { it.copy(serverUrl = v) }
    fun onEmailChange(v: String) = _ui.update { it.copy(email = v) }
    fun onPasswordChange(v: String) = _ui.update { it.copy(password = v) }
    fun onDisplayNameChange(v: String) = _ui.update { it.copy(displayName = v) }
    fun clearError() = _ui.update { it.copy(lastError = "") }

    fun saveServerAndCheck() {
        val url = normalizedServerUrl()
        if (url.isBlank()) {
            _ui.update { it.copy(lastError = "Server URL is required", status = "Config error") }
            return
        }
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Checking server...", lastError = "") }
            store.saveServerUrl(url)

            val healthDef = async { api.getHealth(url) }
            val configDef = async { api.getConfig(url) }
            val healthRes = healthDef.await()
            val configRes = configDef.await()

            val health = healthRes.getOrNull()
            val config = configRes.getOrNull()
            val err = configRes.exceptionOrNull()?.message ?: healthRes.exceptionOrNull()?.message

            _ui.update { s ->
                val modeText = config?.mode ?: health?.auth_mode
                val supa = config?.supabase_configured ?: health?.supabase_configured
                val statusText = when {
                    config != null && health != null ->
                        "Connected: ${config.mode}, v${health.version}, uptime ${health.uptime_seconds}s"
                    config != null ->
                        "Config loaded (mode: ${config.mode})"
                    health != null ->
                        "Health OK (v${health.version}) but config failed"
                    else -> "Server check failed"
                }
                s.copy(
                    busy = false,
                    config = config ?: s.config,
                    health = health ?: s.health,
                    status = if (err != null && config == null && health == null) "Server check failed" else statusText,
                    lastError = if (config == null && health == null) (err ?: "Unknown error") else (err ?: "")
                ).let {
                    // Keep a friendly hint if only one call failed.
                    if (supa == true && it.lastError.isBlank()) it.copy(status = it.status + " • Supabase configured") else it
                }
            }
        }
    }

    fun register() {
        val s = ui.value
        val email = s.email.trim()
        val password = s.password
        val name = s.displayName.trim().ifBlank { null }
        if (email.isBlank() || password.isBlank()) {
            _ui.update { it.copy(lastError = "Email and password are required", status = "Register error") }
            return
        }
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Registering...", lastError = "") }
            val res = api.register(s.serverUrl, email, password, name)
            res.fold(
                onSuccess = { auth ->
                    if (auth.token.isBlank()) {
                        _ui.update {
                            it.copy(
                                busy = false,
                                status = "Registered. Email confirmation may be required before login."
                            )
                        }
                    } else {
                        store.saveSession(auth)
                        _ui.update { it.copy(busy = false, password = "", status = "Registered and signed in (${auth.mode})") }
                    }
                },
                onFailure = { e ->
                    _ui.update { it.copy(busy = false, lastError = e.message ?: "Register error", status = "Register error") }
                }
            )
        }
    }

    fun login() {
        val s = ui.value
        val email = s.email.trim()
        val password = s.password
        if (email.isBlank() || password.isBlank()) {
            _ui.update { it.copy(lastError = "Email and password are required", status = "Login error") }
            return
        }
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Signing in...", lastError = "") }
            val res = api.login(s.serverUrl, email, password)
            res.fold(
                onSuccess = { auth ->
                    store.saveSession(auth)
                    _ui.update { it.copy(busy = false, password = "", status = "Signed in (${auth.mode})") }
                },
                onFailure = { e ->
                    _ui.update { it.copy(busy = false, lastError = e.message ?: "Login error", status = "Login error") }
                }
            )
        }
    }

    fun loadProfile() {
        val s = ui.value
        if (s.token.isBlank()) {
            _ui.update { it.copy(status = "No local session token.", lastError = "Sign in first to load profile.") }
            return
        }
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Loading profile...", lastError = "") }
            val res = api.me(s.serverUrl, s.token)
            _ui.update { cur ->
                res.fold(
                    onSuccess = { user ->
                        cur.copy(
                            busy = false,
                            savedEmail = user.email.ifBlank { cur.savedEmail },
                            savedDisplayName = user.display_name.ifBlank { cur.savedDisplayName },
                            status = "Profile: ${user.email} (${user.display_name.ifBlank { "no name" }})"
                        )
                    },
                    onFailure = { e ->
                        cur.copy(busy = false, lastError = e.message ?: "Profile error", status = "Profile error")
                    }
                )
            }
        }
    }

    fun logout() {
        val s = ui.value
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Signing out...", lastError = "") }
            if (s.token.isNotBlank()) {
                api.logout(s.serverUrl, s.token)
            }
            store.clearSession()
            _ui.update {
                it.copy(
                    busy = false,
                    token = "",
                    savedEmail = "",
                    savedDisplayName = "",
                    savedMode = "",
                    status = "Signed out (local session cleared)."
                )
            }
        }
    }

    fun refreshAgents() {
        val s = ui.value
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Loading agents...", lastError = "") }
            val res = api.listAgents(s.serverUrl)
            _ui.update { cur ->
                res.fold(
                    onSuccess = { agentsResp ->
                        cur.copy(
                            busy = false,
                            agents = agentsResp.agents,
                            status = "Agents loaded: ${agentsResp.agents.size}"
                        )
                    },
                    onFailure = { e ->
                        cur.copy(busy = false, lastError = e.message ?: "Agents error", status = "Agents error")
                    }
                )
            }
        }
    }

    fun createPairCode() {
        val s = ui.value
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Creating pair code...", lastError = "", pairPollMessage = "") }
            val res = api.createPairCode(s.serverUrl, "Android (CorePair)", "android")
            res.fold(
                onSuccess = { code ->
                    store.savePairCode(code.device_code, code.user_code)
                    _ui.update {
                        it.copy(
                            busy = false,
                            pairCode = code.user_code,
                            pairDeviceCode = code.device_code,
                            pairExpiresIn = code.expires_in_seconds,
                            pairStatus = "pending",
                            pairPollMessage = "Waiting for desktop confirmation...",
                            status = "Pair code created. Enter it in the desktop agent."
                        )
                    }
                },
                onFailure = { e ->
                    _ui.update { it.copy(busy = false, lastError = e.message ?: "Pair code error", status = "Pair code error") }
                }
            )
        }
    }

    fun pollPairStatus() {
        val s = ui.value
        val deviceCode = s.pairDeviceCode.trim()
        if (deviceCode.isBlank()) {
            _ui.update { it.copy(pairPollMessage = "No active pairing session. Create a pair code first.") }
            return
        }
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Checking pairing status...", lastError = "") }
            val res = api.pollPairStatus(s.serverUrl, deviceCode)
            _ui.update { cur ->
                res.fold(
                    onSuccess = { poll ->
                        val msg = when (poll.status) {
                            "confirmed" -> "Paired successfully${poll.agent?.name?.let { " with $it" } ?: ""}. Tap Refresh agents."
                            "pending" -> "Still pending. Confirm the code on desktop, then check again."
                            "expired" -> "Pairing code expired. Create a new one."
                            else -> "Pairing status: ${poll.status.ifBlank { "unknown" }}"
                        }
                        cur.copy(
                            busy = false,
                            pairStatus = poll.status,
                            pairPollMessage = msg,
                            status = msg,
                            pairExpiresIn = if (poll.status == "expired") 0 else cur.pairExpiresIn
                        )
                    },
                    onFailure = { e ->
                        val message = e.message ?: "Pair status error"
                        val expired = message.contains("expired", ignoreCase = true)
                        cur.copy(
                            busy = false,
                            lastError = message,
                            status = "Pair status error",
                            pairStatus = if (expired) "expired" else cur.pairStatus,
                            pairPollMessage = message
                        )
                    }
                )
            }
        }
    }

    fun clearPairingSession() {
        viewModelScope.launch {
            store.clearPairCode()
            _ui.update {
                it.copy(
                    pairCode = "",
                    pairDeviceCode = "",
                    pairExpiresIn = 0,
                    pairStatus = "",
                    pairPollMessage = "Pairing session cleared.",
                    status = "Pairing session cleared."
                )
            }
        }
    }

    private fun normalizedServerUrl(): String = ui.value.serverUrl.trim().trimEnd('/')
}


