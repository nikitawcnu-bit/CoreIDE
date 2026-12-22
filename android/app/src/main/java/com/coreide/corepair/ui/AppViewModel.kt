package com.coreide.corepair.ui

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.coreide.corepair.data.AgentDevice
import com.coreide.corepair.data.AuthConfigResponse
import com.coreide.corepair.data.CorePairApi
import com.coreide.corepair.data.SessionStore
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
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
    val agents: List<AgentDevice> = emptyList(),
    val pairCode: String = "",
    val pairExpiresIn: Long = 0,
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
        viewModelScope.launch {
            combine(
                store.serverUrl,
                store.token,
                store.email,
                store.displayName,
                store.mode
            ) { url, token, email, name, mode ->
                SessionSnapshot(url, token, email, name, mode)
            }.collect { snap ->
                _ui.update { current ->
                    val nextUrl = if (!initializedUrl && current.serverUrl == "http://10.0.2.2:8787") snap.url else current.serverUrl
                    initializedUrl = true
                    current.copy(
                        serverUrl = nextUrl,
                        token = snap.token,
                        savedEmail = snap.email,
                        savedDisplayName = snap.name,
                        savedMode = snap.mode
                    )
                }
            }
        }
    }

    fun onServerUrlChange(v: String) = _ui.update { it.copy(serverUrl = v) }
    fun onEmailChange(v: String) = _ui.update { it.copy(email = v) }
    fun onPasswordChange(v: String) = _ui.update { it.copy(password = v) }
    fun onDisplayNameChange(v: String) = _ui.update { it.copy(displayName = v) }
    fun clearError() = _ui.update { it.copy(lastError = "") }

    fun saveServerAndCheck() {
        val url = ui.value.serverUrl.trim().trimEnd('/')
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Checking server config...", lastError = "") }
            store.saveServerUrl(url)
            val res = api.getConfig(url)
            _ui.update { s ->
                res.fold(
                    onSuccess = { cfg ->
                        val modeNote = if (cfg.supabase_configured) "Supabase configured" else "Supabase not configured"
                        s.copy(
                            busy = false,
                            config = cfg,
                            status = "Server mode: ${cfg.mode} ($modeNote)"
                        )
                    },
                    onFailure = { e ->
                        s.copy(busy = false, lastError = e.message ?: "Config error", status = "Config error")
                    }
                )
            }
        }
    }

    fun register() {
        val s = ui.value
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Registering...", lastError = "") }
            val res = api.register(s.serverUrl, s.email.trim(), s.password, s.displayName.trim().ifBlank { null })
            res.fold(
                onSuccess = { auth ->
                    if (auth.token.isBlank()) {
                        _ui.update {
                            it.copy(busy = false, status = "Registered. Email confirmation may be required before login.")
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
        viewModelScope.launch {
            _ui.update { it.copy(busy = true, status = "Signing in...", lastError = "") }
            val res = api.login(s.serverUrl, s.email.trim(), s.password)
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
            _ui.update { it.copy(busy = true, status = "Creating pair code...", lastError = "") }
            val res = api.createPairCode(s.serverUrl, "Android (CorePair)", "android")
            _ui.update { cur ->
                res.fold(
                    onSuccess = { code ->
                        cur.copy(
                            busy = false,
                            pairCode = code.user_code,
                            pairExpiresIn = code.expires_in_seconds,
                            status = "Pair code created. Enter it in the desktop agent."
                        )
                    },
                    onFailure = { e ->
                        cur.copy(busy = false, lastError = e.message ?: "Pair code error", status = "Pair code error")
                    }
                )
            }
        }
    }

    private data class SessionSnapshot(
        val url: String,
        val token: String,
        val email: String,
        val name: String,
        val mode: String
    )
}
