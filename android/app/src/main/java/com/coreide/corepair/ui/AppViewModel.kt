package com.coreide.corepair.ui

import android.app.Application
import android.util.Patterns
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.SavedStateHandle
import androidx.lifecycle.viewModelScope
import com.coreide.corepair.data.AgentDevice
import com.coreide.corepair.data.ApiErrorKind
import com.coreide.corepair.data.AuthConfigResponse
import com.coreide.corepair.data.CorePairApi
import com.coreide.corepair.data.CorePairApiException
import com.coreide.corepair.data.HealthResponse
import com.coreide.corepair.data.SessionStore
import kotlinx.coroutines.Job
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

/**
 * Явная фаза UI для экрана-компаньона.
 * [busy]/[lastError]/[status] сохраняются для совместимости с текущими экранами.
 */
enum class UiPhase {
    /** Нет активной операции. */
    IDLE,
    /** Выполняется запрос/операция. */
    LOADING,
    /** Последняя операция завершилась успешно и есть данные. */
    DATA,
    /** Последняя операция завершилась ошибкой. */
    ERROR,
    /** Сессия отсутствует/протухла (401) — нужен вход. */
    NEEDS_SIGN_IN
}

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
    val status: String = "Готово. Начните с проверки подключения к серверу.",
    val busy: Boolean = false,
    val lastError: String = "",
    val lastAgentsRefreshMs: Long = 0L,
    val phase: UiPhase = UiPhase.IDLE
) {
    val isSignedIn: Boolean get() = token.isNotBlank()
    val hasServerInfo: Boolean get() = config != null || health != null
}

class AppViewModel(
    app: Application,
    private val savedStateHandle: SavedStateHandle
) : AndroidViewModel(app) {

    // Вторичный конструктор для совместимости (например, если фабрика создаёт без SavedStateHandle).
    constructor(app: Application) : this(app, SavedStateHandle())

    // Только applicationContext: исключаем утечку Activity.
    private val store = SessionStore(app.applicationContext)
    private val api = CorePairApi()

    private val _ui = MutableStateFlow(restoreState())
    val ui: StateFlow<AppUiState> = _ui.asStateFlow()

    private var initializedUrl = savedStateHandle.get<Boolean>(KEY_URL_INITIALIZED) == true
    private var observeJobs: List<Job> = emptyList()

    init {
        observeStore()
    }

    private fun observeStore() {
        // Коллекторы живут в viewModelScope и автоматически отменяются в onCleared().
        viewModelScope.launch {
            store.serverUrl.collect { url ->
                _ui.update { current ->
                    val nextUrl = if (!initializedUrl && current.serverUrl == DEFAULT_SERVER_URL) {
                        url
                    } else {
                        current.serverUrl
                    }
                    initializedUrl = true
                    persistUrlState(nextUrl)
                    current.copy(serverUrl = nextUrl)
                }
            }
        }
        viewModelScope.launch {
            store.token.collect { token ->
                _ui.update { current ->
                    val nextPhase = when {
                        current.busy -> current.phase
                        token.isBlank() && current.phase == UiPhase.NEEDS_SIGN_IN -> UiPhase.NEEDS_SIGN_IN
                        token.isBlank() && current.isSignedIn -> UiPhase.NEEDS_SIGN_IN
                        token.isNotBlank() && current.phase == UiPhase.NEEDS_SIGN_IN -> UiPhase.IDLE
                        else -> current.phase
                    }
                    current.copy(token = token, phase = nextPhase)
                }
            }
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
            store.lastDeviceCode.collect { code ->
                _ui.update { current ->
                    // Не перезатираем активный локальный ввод пустым значением из стора при гонке.
                    val next = if (code.isBlank() && current.pairDeviceCode.isNotBlank()) current.pairDeviceCode else code
                    current.copy(pairDeviceCode = next)
                }
            }
        }
        viewModelScope.launch {
            store.lastUserCode.collect { code ->
                _ui.update { current ->
                    val next = if (code.isBlank() && current.pairCode.isNotBlank()) current.pairCode else code
                    current.copy(pairCode = next)
                }
            }
        }
    }

    fun onServerUrlChange(v: String) = _ui.update {
        val next = it.copy(serverUrl = v)
        persistTransient(next)
        next
    }

    fun onEmailChange(v: String) = _ui.update {
        val next = it.copy(email = v)
        persistTransient(next)
        next
    }

    fun onPasswordChange(v: String) = _ui.update {
        val next = it.copy(password = v)
        // Пароль намеренно не сохраняем в SavedStateHandle.
        next
    }

    fun onDisplayNameChange(v: String) = _ui.update {
        val next = it.copy(displayName = v)
        persistTransient(next)
        next
    }

    fun clearError() = _ui.update {
        val nextPhase = when {
            it.busy -> UiPhase.LOADING
            it.phase == UiPhase.NEEDS_SIGN_IN -> UiPhase.NEEDS_SIGN_IN
            it.config != null || it.health != null || it.agents.isNotEmpty() -> UiPhase.DATA
            else -> UiPhase.IDLE
        }
        val next = it.copy(lastError = "", phase = nextPhase)
        persistTransient(next)
        next
    }

    fun saveServerAndCheck() {
        val url = normalizedServerUrl()
        val validation = validateServerUrl(url)
        if (validation != null) {
            setError(validation, status = "Проверьте адрес сервера")
            return
        }
        viewModelScope.launch {
            setLoading("Проверяем подключение к серверу...")
            store.saveServerUrl(url)

            val healthDef = async { api.getHealth(url) }
            val configDef = async { api.getConfig(url) }
            val healthRes = healthDef.await()
            val configRes = configDef.await()

            val health = healthRes.getOrNull()
            val config = configRes.getOrNull()
            val healthErr = healthRes.exceptionOrNull()
            val configErr = configRes.exceptionOrNull()

            // 401 здесь не ожидается, но обрабатываем единообразно.
            val authFailure = listOfNotNull(configErr, healthErr).firstOrNull { isUnauthorized(it) }
            if (authFailure != null) {
                handleUnauthorized(authFailure)
                return@launch
            }

            val errMsg = configErr?.let(::friendlyMessage)
                ?: healthErr?.let(::friendlyMessage)

            _ui.update { s ->
                val success = config != null || health != null
                val statusText = when {
                    config != null && health != null ->
                        "Подключено к серверу ${modeLabel(config.mode)} (v${health.version}, аптайм ${health.uptime_seconds} с)."
                    config != null ->
                        "Конфигурация загружена (режим: ${modeLabel(config.mode)}). Проверка health недоступна."
                    health != null ->
                        "Сервер отвечает (v${health.version}), но конфигурацию авторизации загрузить не удалось."
                    else -> "Не удалось подключиться к серверу."
                }
                val next = s.copy(
                    busy = false,
                    config = config ?: s.config,
                    health = health ?: s.health,
                    status = statusText,
                    lastError = if (!success) (errMsg ?: "Неизвестная ошибка") else (errMsg ?: ""),
                    phase = if (!success) UiPhase.ERROR else UiPhase.DATA
                )
                persistTransient(next)
                next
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
            setError(err, status = "Проверьте данные аккаунта")
            return
        }
        viewModelScope.launch {
            setLoading("Создаём аккаунт...")
            val res = api.register(s.serverUrl, email, password, name)
            res.fold(
                onSuccess = { auth ->
                    if (auth.token.isBlank()) {
                        _ui.update {
                            val next = it.copy(
                                busy = false,
                                phase = UiPhase.DATA,
                                lastError = "",
                                status = "Аккаунт создан. Подтвердите email (если требуется), затем войдите."
                            )
                            persistTransient(next)
                            next
                        }
                    } else {
                        store.saveSession(auth)
                        _ui.update {
                            val next = it.copy(
                                busy = false,
                                password = "",
                                phase = UiPhase.DATA,
                                lastError = "",
                                status = "Аккаунт создан. Вход выполнен (${modeLabel(auth.mode)})."
                            )
                            persistTransient(next)
                            next
                        }
                    }
                },
                onFailure = { e ->
                    handleFailure(e, fallbackStatus = "Не удалось создать аккаунт")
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
            setError(err, status = "Проверьте данные аккаунта")
            return
        }
        viewModelScope.launch {
            setLoading("Выполняем вход...")
            val res = api.login(s.serverUrl, email, password)
            res.fold(
                onSuccess = { auth ->
                    store.saveSession(auth)
                    _ui.update {
                        val next = it.copy(
                            busy = false,
                            password = "",
                            phase = UiPhase.DATA,
                            lastError = "",
                            status = "Вход выполнен (${modeLabel(auth.mode)}). Можно привязать устройство."
                        )
                        persistTransient(next)
                        next
                    }
                },
                onFailure = { e ->
                    handleFailure(e, fallbackStatus = "Не удалось войти")
                }
            )
        }
    }

    fun loadProfile() {
        val s = ui.value
        if (s.token.isBlank()) {
            setNeedsSignIn("Войдите в аккаунт, чтобы загрузить профиль.")
            return
        }
        viewModelScope.launch {
            setLoading("Загружаем профиль...")
            val res = api.me(s.serverUrl, s.token)
            res.fold(
                onSuccess = { user ->
                    _ui.update { cur ->
                        val next = cur.copy(
                            busy = false,
                            phase = UiPhase.DATA,
                            lastError = "",
                            savedEmail = user.email.ifBlank { cur.savedEmail },
                            savedDisplayName = user.display_name.ifBlank { cur.savedDisplayName },
                            status = "Профиль загружен: ${user.email.ifBlank { "email не указан" }}."
                        )
                        persistTransient(next)
                        next
                    }
                },
                onFailure = { e ->
                    handleFailure(e, fallbackStatus = "Не удалось загрузить профиль", clearSessionOn401 = true)
                }
            )
        }
    }

    fun logout() {
        val s = ui.value
        viewModelScope.launch {
            setLoading("Выходим из аккаунта...")
            if (s.token.isNotBlank()) {
                // Ошибка logout на сервере не должна блокировать локальный выход.
                runCatching { api.logout(s.serverUrl, s.token) }
            }
            store.clearSession()
            _ui.update {
                val next = it.copy(
                    busy = false,
                    token = "",
                    savedEmail = "",
                    savedDisplayName = "",
                    savedMode = "",
                    phase = UiPhase.DATA,
                    lastError = "",
                    status = "Вы вышли из аккаунта. Локальная сессия очищена."
                )
                persistTransient(next)
                next
            }
        }
    }

    fun refreshAgents() {
        val s = ui.value
        val urlErr = validateServerUrl(normalizedServerUrl())
        if (urlErr != null) {
            setError(urlErr, status = "Проверьте адрес сервера")
            return
        }
        viewModelScope.launch {
            setLoading("Загружаем список агентов...")
            val res = api.listAgents(s.serverUrl)
            res.fold(
                onSuccess = { agentsResp ->
                    val count = agentsResp.agents.size
                    _ui.update { cur ->
                        val next = cur.copy(
                            busy = false,
                            phase = UiPhase.DATA,
                            lastError = "",
                            agents = agentsResp.agents,
                            lastAgentsRefreshMs = System.currentTimeMillis(),
                            status = if (count == 0) "На этом сервере пока нет агентов." else "Загружено агентов: $count."
                        )
                        persistTransient(next)
                        next
                    }
                },
                onFailure = { e ->
                    handleFailure(e, fallbackStatus = "Не удалось загрузить агентов")
                }
            )
        }
    }

    fun createPairCode() {
        val s = ui.value
        val urlErr = validateServerUrl(normalizedServerUrl())
        if (urlErr != null) {
            setError(urlErr, status = "Проверьте адрес сервера")
            return
        }
        viewModelScope.launch {
            _ui.update {
                val next = it.copy(
                    busy = true,
                    phase = UiPhase.LOADING,
                    status = "Создаём код сопряжения...",
                    lastError = "",
                    pairPollMessage = ""
                )
                persistTransient(next)
                next
            }
            val res = api.createPairCode(s.serverUrl, "Android (CorePair)", "android")
            res.fold(
                onSuccess = { code ->
                    store.savePairCode(code.device_code, code.user_code)
                    _ui.update {
                        val next = it.copy(
                            busy = false,
                            phase = UiPhase.DATA,
                            lastError = "",
                            pairCode = code.user_code,
                            pairDeviceCode = code.device_code,
                            pairExpiresIn = code.expires_in_seconds,
                            pairStatus = "pending",
                            pairPollMessage = "Ждём подтверждения на компьютере. Проверка выполняется автоматически каждые 5 секунд.",
                            status = "Код создан. Введите его в агенте CorePair на компьютере."
                        )
                        persistTransient(next)
                        next
                    }
                },
                onFailure = { e ->
                    handleFailure(e, fallbackStatus = "Не удалось создать код сопряжения")
                }
            )
        }
    }

    fun pollPairStatus(manual: Boolean = true) {
        val s = ui.value
        val deviceCode = s.pairDeviceCode.trim()
        if (deviceCode.isBlank()) {
            _ui.update {
                val next = it.copy(
                    pairPollMessage = "Нет активной сессии сопряжения. Сначала создайте код.",
                    phase = if (it.phase == UiPhase.LOADING) UiPhase.LOADING else UiPhase.IDLE
                )
                persistTransient(next)
                next
            }
            return
        }
        viewModelScope.launch {
            if (manual) {
                setLoading("Проверяем статус сопряжения...")
            }
            val res = api.pollPairStatus(s.serverUrl, deviceCode)
            res.fold(
                onSuccess = { poll ->
                    val msg = when (poll.status) {
                        "confirmed" -> "Устройство привязано${poll.agent?.name?.let { " к агенту \"$it\"" } ?: ""}. Список агентов обновляется."
                        "pending" -> "Ждём подтверждения на компьютере. Проверка выполняется автоматически каждые 5 секунд."
                        "expired" -> "Срок действия кода истёк. Создайте новый код."
                        else -> "Статус сопряжения: ${poll.status.ifBlank { "неизвестно" }}."
                    }
                    _ui.update { cur ->
                        val next = cur.copy(
                            busy = false,
                            phase = UiPhase.DATA,
                            pairStatus = poll.status,
                            pairPollMessage = msg,
                            status = msg,
                            pairExpiresIn = if (poll.status == "expired") 0 else cur.pairExpiresIn,
                            lastError = ""
                        )
                        persistTransient(next)
                        next
                    }
                    if (poll.status == "confirmed") {
                        // Обновляем список агентов, чтобы пользователь сразу увидел результат.
                        refreshAgentsSilently()
                    }
                },
                onFailure = { e ->
                    if (isUnauthorized(e)) {
                        handleUnauthorized(e)
                        return@fold
                    }
                    val message = friendlyMessage(e)
                    val expired = message.contains("expired", ignoreCase = true) ||
                        message.contains("истёк", ignoreCase = true)
                    _ui.update { cur ->
                        val next = cur.copy(
                            busy = false,
                            phase = if (manual) UiPhase.ERROR else cur.phase,
                            lastError = if (manual) message else cur.lastError,
                            status = if (manual) "Не удалось проверить статус сопряжения" else cur.status,
                            pairStatus = if (expired) "expired" else cur.pairStatus,
                            pairPollMessage = if (manual || expired) message else cur.pairPollMessage
                        )
                        persistTransient(next)
                        next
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
                    val next = cur.copy(
                        agents = agentsResp.agents,
                        lastAgentsRefreshMs = System.currentTimeMillis(),
                        status = "Устройство привязано. Загружено агентов: ${agentsResp.agents.size}.",
                        phase = if (cur.busy) cur.phase else UiPhase.DATA
                    )
                    persistTransient(next)
                    next
                }
            }
            // Ошибку тихого обновления не показываем, чтобы не затирать успешный статус сопряжения.
        }
    }

    fun clearPairingSession() {
        viewModelScope.launch {
            store.clearPairCode()
            _ui.update {
                val next = it.copy(
                    pairCode = "",
                    pairDeviceCode = "",
                    pairExpiresIn = 0,
                    pairStatus = "",
                    pairPollMessage = "Сессия сопряжения очищена.",
                    status = "Сессия сопряжения очищена.",
                    phase = if (it.busy) UiPhase.LOADING else UiPhase.DATA,
                    lastError = ""
                )
                persistTransient(next)
                next
            }
        }
    }

    private fun setLoading(status: String) {
        _ui.update {
            val next = it.copy(busy = true, status = status, lastError = "", phase = UiPhase.LOADING)
            persistTransient(next)
            next
        }
    }

    private fun setError(message: String, status: String) {
        _ui.update {
            val next = it.copy(busy = false, lastError = message, status = status, phase = UiPhase.ERROR)
            persistTransient(next)
            next
        }
    }

    private fun setNeedsSignIn(message: String) {
        _ui.update {
            val next = it.copy(
                busy = false,
                lastError = message,
                status = "Нужен вход",
                phase = UiPhase.NEEDS_SIGN_IN
            )
            persistTransient(next)
            next
        }
    }

    private suspend fun handleFailure(
        e: Throwable,
        fallbackStatus: String,
        clearSessionOn401: Boolean = false
    ) {
        if (clearSessionOn401 && isUnauthorized(e)) {
            handleUnauthorized(e)
            return
        }
        if (isUnauthorized(e)) {
            // Единообразно: 401 означает, что локальная сессия больше не доверяется.
            handleUnauthorized(e)
            return
        }
        val msg = friendlyMessage(e)
        _ui.update {
            val next = it.copy(
                busy = false,
                lastError = msg,
                status = fallbackStatus,
                phase = UiPhase.ERROR
            )
            persistTransient(next)
            next
        }
    }

    private suspend fun handleUnauthorized(e: Throwable) {
        val msg = friendlyMessage(e).ifBlank { "Сессия истекла. Войдите снова." }
        // Очищаем только auth-сессию; сервер/код сопряжения сохраняем.
        runCatching { store.clearSession() }
        _ui.update {
            val next = it.copy(
                busy = false,
                token = "",
                savedEmail = "",
                savedDisplayName = "",
                savedMode = "",
                phase = UiPhase.NEEDS_SIGN_IN,
                lastError = msg,
                status = "Нужен вход"
            )
            persistTransient(next)
            next
        }
    }

    private fun isUnauthorized(t: Throwable): Boolean {
        return t is CorePairApiException &&
            (t.kind == ApiErrorKind.UNAUTHORIZED || t.httpCode == 401)
    }

    private fun friendlyMessage(t: Throwable): String = CorePairApi.friendlyMessage(t)

    private fun normalizedServerUrl(): String = ui.value.serverUrl.trim().trimEnd('/')

    private fun validateServerUrl(url: String): String? {
        if (url.isBlank()) return "Укажите адрес сервера."
        if (!url.startsWith("http://") && !url.startsWith("https://")) {
            return "Адрес сервера должен начинаться с http:// или https://"
        }
        if (url.length < 10) return "Адрес сервера выглядит слишком коротким."
        return null
    }

    private fun validateCredentials(email: String, password: String, forRegister: Boolean): String? {
        if (email.isBlank()) return "Укажите email."
        if (!Patterns.EMAIL_ADDRESS.matcher(email).matches()) return "Введите корректный email."
        if (password.isBlank()) return "Укажите пароль."
        if (forRegister && password.length < 6) return "Пароль должен содержать не менее 6 символов."
        return null
    }

    private fun modeLabel(mode: String): String = when (mode.lowercase()) {
        "supabase" -> "Supabase"
        "local" -> "локальный"
        else -> mode.ifBlank { "неизвестный" }
    }

    private fun restoreState(): AppUiState {
        val restoredServer = savedStateHandle.get<String>(KEY_SERVER_URL)?.trim()?.trimEnd('/')
        val restoredStatus = savedStateHandle.get<String>(KEY_STATUS)
        val restoredError = savedStateHandle.get<String>(KEY_LAST_ERROR).orEmpty()
        val restoredPhaseName = savedStateHandle.get<String>(KEY_PHASE)
        val restoredPhase = restoredPhaseName
            ?.let { runCatching { UiPhase.valueOf(it) }.getOrNull() }
            ?: UiPhase.IDLE
        val safePhase = when (restoredPhase) {
            UiPhase.LOADING -> UiPhase.IDLE // Не восстанавливаем "висящую" загрузку после смерти процесса.
            else -> restoredPhase
        }
        return AppUiState(
            serverUrl = restoredServer?.takeIf { it.isNotBlank() } ?: DEFAULT_SERVER_URL,
            email = savedStateHandle.get<String>(KEY_EMAIL).orEmpty(),
            // Пароль не восстанавливаем.
            password = "",
            displayName = savedStateHandle.get<String>(KEY_DISPLAY_NAME).orEmpty(),
            pairCode = savedStateHandle.get<String>(KEY_PAIR_CODE).orEmpty(),
            pairDeviceCode = savedStateHandle.get<String>(KEY_PAIR_DEVICE_CODE).orEmpty(),
            pairExpiresIn = savedStateHandle.get<Long>(KEY_PAIR_EXPIRES_IN) ?: 0L,
            pairStatus = savedStateHandle.get<String>(KEY_PAIR_STATUS).orEmpty(),
            pairPollMessage = savedStateHandle.get<String>(KEY_PAIR_POLL_MESSAGE).orEmpty(),
            status = restoredStatus?.takeIf { it.isNotBlank() } ?: "Готово. Начните с проверки подключения к серверу.",
            lastError = restoredError,
            busy = false,
            phase = safePhase
        )
    }

    private fun persistTransient(state: AppUiState) {
        // Сохраняем только лёгкие UI-поля; токены/сессия живут в SessionStore (DataStore).
        savedStateHandle[KEY_SERVER_URL] = state.serverUrl
        savedStateHandle[KEY_EMAIL] = state.email
        savedStateHandle[KEY_DISPLAY_NAME] = state.displayName
        savedStateHandle[KEY_PAIR_CODE] = state.pairCode
        savedStateHandle[KEY_PAIR_DEVICE_CODE] = state.pairDeviceCode
        savedStateHandle[KEY_PAIR_EXPIRES_IN] = state.pairExpiresIn
        savedStateHandle[KEY_PAIR_STATUS] = state.pairStatus
        savedStateHandle[KEY_PAIR_POLL_MESSAGE] = state.pairPollMessage
        savedStateHandle[KEY_STATUS] = state.status
        savedStateHandle[KEY_LAST_ERROR] = state.lastError
        savedStateHandle[KEY_PHASE] = state.phase.name
        savedStateHandle[KEY_URL_INITIALIZED] = initializedUrl
    }

    private fun persistUrlState(serverUrl: String) {
        savedStateHandle[KEY_SERVER_URL] = serverUrl
        savedStateHandle[KEY_URL_INITIALIZED] = initializedUrl
    }

    private companion object {
        const val DEFAULT_SERVER_URL = "http://10.0.2.2:8787"

        private const val KEY_SERVER_URL = "ui.serverUrl"
        private const val KEY_EMAIL = "ui.email"
        private const val KEY_DISPLAY_NAME = "ui.displayName"
        private const val KEY_PAIR_CODE = "ui.pairCode"
        private const val KEY_PAIR_DEVICE_CODE = "ui.pairDeviceCode"
        private const val KEY_PAIR_EXPIRES_IN = "ui.pairExpiresIn"
        private const val KEY_PAIR_STATUS = "ui.pairStatus"
        private const val KEY_PAIR_POLL_MESSAGE = "ui.pairPollMessage"
        private const val KEY_STATUS = "ui.status"
        private const val KEY_LAST_ERROR = "ui.lastError"
        private const val KEY_PHASE = "ui.phase"
        private const val KEY_URL_INITIALIZED = "ui.urlInitialized"
    }
}

