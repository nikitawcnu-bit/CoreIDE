package com.coreide.corepair.data

/**
 * Серверные модели.
 * Все поля имеют значения по умолчанию, чтобы парсинг не падал при отсутствии
 * отдельных полей в ответе сервера. Неизвестные поля игнорируются настройкой Moshi.
 */
data class UserPublic(
    val id: String = "",
    val email: String = "",
    val display_name: String = ""
)

data class AuthResponse(
    val token: String = "",
    val refresh_token: String? = null,
    val expires_in: Long? = null,
    val user: UserPublic = UserPublic(),
    val mode: String = "local"
)

data class AuthConfigResponse(
    val mode: String = "local",
    val supabase_configured: Boolean = false,
    val supabase_url: String? = null
)

data class HealthResponse(
    val status: String = "",
    val service: String = "",
    val version: String = "",
    val uptime_seconds: Long = 0,
    val auth_mode: String = "",
    val supabase_configured: Boolean = false
)

data class AgentDevice(
    val id: String = "",
    val name: String = "",
    val platform: String = "",
    val paired_at: String? = null,
    val last_seen_at: String? = null,
    val status: String = "",
    val client_version: String? = null,
    val capabilities: List<String> = emptyList()
)

data class AgentsResponse(
    val agents: List<AgentDevice> = emptyList()
)

data class DeviceCodeResponse(
    val device_code: String = "",
    val user_code: String = "",
    val verification_uri: String = "",
    val expires_in_seconds: Long = 0,
    val interval_seconds: Long = 5
)

data class PairPollResponse(
    val status: String = "",
    val agent: AgentDevice? = null,
    val access_token: String? = null,
    val retry_in_seconds: Long = 5
)

data class ApiErrorResponse(
    val error: String? = null,
    val message: String? = null
)

/** Типизированная категория ошибок API/сети для понятной обработки в UI. */
enum class ApiErrorKind {
    NETWORK,      // нет сети / DNS / соединение
    TIMEOUT,      // таймаут
    UNAUTHORIZED, // 401
    FORBIDDEN,    // 403
    NOT_FOUND,    // 404
    VALIDATION,   // 400/422
    CONFLICT,     // 409
    RATE_LIMIT,   // 429
    SERVER,       // 5xx
    PROTOCOL,     // неожиданный ответ/парсинг
    UNKNOWN
}

/**
 * Типизированная ошибка CorePair API с понятным сообщением для пользователя.
 * Сообщение [userMessage] безопасно показывать в UI (без секретов).
 */
class CorePairApiException(
    val kind: ApiErrorKind,
    val userMessage: String,
    val httpCode: Int? = null,
    cause: Throwable? = null
) : Exception(userMessage, cause)
