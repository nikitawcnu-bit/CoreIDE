package com.coreide.corepair.ui

import android.app.Application
import android.util.Patterns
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
    val status: String = "Ready. Start by checking your server connection.",
    val busy: Boolean = false,
    val lastError: String = "",
    val lastAgentsRefreshMs: Long = 0L
) {
    val isSignedIn: Boolean get() = token.isNotBlank()
    val hasServerInfo: Boolean get() = config != null || health != null
}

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
        val validation = validateServerUrl(url)
        if (validation != null) {
            _ui.update { it.copy(lastError = validation, status = "Check server URL") }
            return
        }
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Checking server connection...", lastError = "") }
            store.saveServerUrl(url)

            val healthDef = async { api.getHealth(url) }
            val configDef = async { api.getConfig(url) }
            val healthRes = healthDef.await()
            val configRes = configDef.await()

            val health = healthRes.getOrNull()
            val config = configRes.getOrNull()
            val err = configRes.exceptionOrNull()?.let(CorePairApi::friendlyMessage)
                ?: healthRes.exceptionOrNull()?.let(CorePairApi::friendlyMessage)

            _ui.update { s ->
                val statusText = when {
                    config != null && health != null ->
                        "Connected to ${config.mode} server (v${health.version}, uptime ${health.uptime_seconds}s)."
                    config != null ->
                        "Config loaded (mode: ${config.mode}). Health endpoint unavailable."
                    health != null ->
                        "Health OK (v${health.version}), but auth config could not be loaded."
                    else -> "Could not connect to server."
                }
                s.copy(
                    busy = false,
                    config = config ?: s.config,
                    health = health ?: s.health,
                    status = statusText,
                    lastError = if (config == null && health == null) (err ?: "Unknown error") else (err ?: "")
                )
            }
        }
    }

    fun register() {
        val s = ui.value
        val email = s.email.trim()
        val password = s.password
        val name = s.displayName.trim().ifBlank { null }
        val err = validateCredentials(email, password, forRegister = true)
        if (err != null) {
            _ui.update { it.copy(lastError = err, status = "Fix account details") }
            return
        }
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Creating account...", lastError = "") }
            val res = api.register(s.serverUrl, email, password, name)
            res.fold(
                onSuccess = { auth ->
                    if (auth.token.isBlank()) {
                        _ui.update {
                            it.copy(
                                busy = false,
                                status = "Account created. Confirm your email (if required), then sign in."
                            )
                        }
                    } else {
                        store.saveSession(auth)
                        _ui.update {
                            it.copy(
                                busy = false,
                                password = "",
                                status = "Account created. Signed in (${auth.mode})."
                            )
                        }
                    }
                },
                onFailure = { e ->
                    _ui.update {
                        it.copy(
                            busy = false,
                            lastError = CorePairApi.friendlyMessage(e),
                            status = "Registration failed"
                        )
                    }
                }
            )
        }
    }

    fun login() {
        val s = ui.value
        val email = s.email.trim()
        val password = s.password
        val err = validateCredentials(email, password, forRegister = false)
        if (err != null) {
            _ui.update { it.copy(lastError = err, status = "Fix account details") }
            return
        }
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Signing in...", lastError = "") }
            val res = api.login(s.serverUrl, email, password)
            res.fold(
                onSuccess = { auth ->
                    store.saveSession(auth)
                    _ui.update {
                        it.copy(
                            busy = false,
                            password = "",
                            status = "Signed in (${auth.mode}). You can pair this device now."
                        )
                    }
                },
                onFailure = { e ->
                    _ui.update {
                        it.copy(
                            busy = false,
                            lastError = CorePairApi.friendlyMessage(e),
                            status = "Sign-in failed"
                        )
                    }
                }
            )
        }
    }

    fun loadProfile() {
        val s = ui.value
        if (s.token.isBlank()) {
            _ui.update { it.copy(status = "No active session.", lastError = "Sign in first to load your profile.") }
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
                            status = "Profile loaded: ${user.email.ifBlank { "unknown email" }}."
                        )
                    },
                    onFailure = { e ->
                        cur.copy(
                            busy = false,
                            lastError = CorePairApi.friendlyMessage(e),
                            status = "Could not load profile"
                        )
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
                    status = "Signed out. Local session cleared."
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
                        val count = agentsResp.agents.size
                        cur.copy(
                            busy = false,
                            agents = agentsResp.agents,
                            lastAgentsRefreshMs = System.currentTimeMillis(),
                            status = if (count == 0) "No agents found on this server yet." else "Loaded $count agent(s)."
                        )
                    },
                    onFailure = { e ->
                        cur.copy(
                            busy = false,
                            lastError = CorePairApi.friendlyMessage(e),
                            status = "Could not load agents"
                        )
                    }
                )
            }
        }
    }

    fun createPairCode() {
        val s = ui.value
        val urlErr = validateServerUrl(normalizedServerUrl())
        if (urlErr != null) {
            _ui.update { it.copy(lastError = urlErr, status = "Check server URL") }
            return
        }
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Creating pairing code...", lastError = "", pairPollMessage = "") }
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
                            pairPollMessage = "Waiting for desktop confirmation. Auto-check runs every 5 seconds.",
                            status = "Pairing code created. Enter it in the desktop CorePair agent."
                        )
                    }
                },
                onFailure = { e ->
                    _ui.update {
                        it.copy(
                            busy = false,
                            lastError = CorePairApi.friendlyMessage(e),
                            status = "Could not create pairing code"
                        )
                    }
                }
            )
        }
    }

    fun pollPairStatus(manual: Boolean = true) {
        val s = ui.value
        val deviceCode = s.pairDeviceCode.trim()
        if (deviceCode.isBlank()) {
            _ui.update { it.copy(pairPollMessage = "No active pairing session. Create a pairing code first.") }
            return
        }
        viewModelScope.launch {
            _ui.update {
                it.copy(
                    busy = manual,
                    status = if (manual) "Checking pairing status..." else it.status,
                    lastError = if (manual) "" else it.lastError
                )
            }
            val res = api.pollPairStatus(s.serverUrl, deviceCode)
            res.fold(
                onSuccess = { poll ->
                    val msg = when (poll.status) {
                        "confirmed" -> "Paired successfully${poll.agent?.name?.let { " with $it" } ?: ""}. Agents refreshed."
                        "pending" -> "Waiting for desktop confirmation. Auto-check runs every 5 seconds."
                        "expired" -> "Pairing code expired. Create a new code."
                        else -> "Pairing status: ${poll.status.ifBlank { "unknown" }}"
                    }
                    _ui.update { cur ->
                        cur.copy(
                            busy = false,
                            pairStatus = poll.status,
                            pairPollMessage = msg,
                            status = msg,
                            pairExpiresIn = if (poll.status == "expired") 0 else cur.pairExpiresIn,
                            lastError = ""
                        )
                    }
                    if (poll.status == "confirmed") {
                        // Auto-refresh agents so the user sees the result immediately.
                        refreshAgentsSilently()
                    }
                },
                onFailure = { e ->
                    val message = CorePairApi.friendlyMessage(e)
                    val expired = message.contains("expired", ignoreCase = true)
                    _ui.update { cur ->
                        cur.copy(
                            busy = false,
                            lastError = if (manual) message else cur.lastError,
                            status = if (manual) "Could not check pairing status" else cur.status,
                            pairStatus = if (expired) "expired" else cur.pairStatus,
                            pairPollMessage = if (manual || expired) message else cur.pairPollMessage
                        )
                    }
                }
            )
        }
    }

    private fun refreshAgentsSilently() {
        val s = ui.value
        viewModelScope.launch {
            val res = api.listAgents(s.serverUrl)
            res.onSuccess { agentsResp ->
                _ui.update { cur ->
                    cur.copy(
                        agents = agentsResp.agents,
                        lastAgentsRefreshMs = System.currentTimeMillis(),
                        status = "Paired successfully. Loaded ${agentsResp.agents.size} agent(s)."
                    )
                }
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

    private fun validateServerUrl(url: String): String? {
        if (url.isBlank()) return "Server URL is required."
        if (!url.startsWith("http://") && !url.startsWith("https://")) {
            return "Server URL must start with http:// or https://"
        }
        if (url.length < 10) return "Server URL looks too short."
        return null
    }

    private fun validateCredentials(email: String, password: String, forRegister: Boolean): String? {
        if (email.isBlank()) return "Email is required."
        if (!Patterns.EMAIL_ADDRESS.matcher(email).matches()) return "Enter a valid email address."
        if (password.isBlank()) return "Password is required."
        if (forRegister && password.length < 6) return "Password must be at least 6 characters."
        return null
    }
}
