package com.coreide.corepair.data

import com.squareup.moshi.Moshi
import com.squareup.moshi.kotlin.reflect.KotlinJsonAdapterFactory
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import java.io.IOException
import java.io.InterruptedIOException
import java.net.ConnectException
import java.net.SocketTimeoutException
import java.net.UnknownHostException
import java.util.concurrent.TimeUnit

class CorePairApi {
    private val client = OkHttpClient.Builder()
        .connectTimeout(10, TimeUnit.SECONDS)
        .readTimeout(15, TimeUnit.SECONDS)
        .writeTimeout(15, TimeUnit.SECONDS)
        .callTimeout(20, TimeUnit.SECONDS)
        .retryOnConnectionFailure(true)
        .build()

    private val moshi: Moshi = Moshi.Builder()
        .add(KotlinJsonAdapterFactory())
        .build()
    private val jsonMedia = "application/json; charset=utf-8".toMediaType()

    private fun base(url: String) = url.trim().trimEnd('/')

    suspend fun getHealth(serverUrl: String): Result<HealthResponse> = withContext(Dispatchers.IO) {
        runCatching {
            requestJson(
                request = Request.Builder().url(base(serverUrl) + "/health").get().build(),
                adapter = moshi.adapter(HealthResponse::class.java),
                emptyMessage = "Сервер вернул пустой ответ health.",
                allowRetry = true
            )
        }.mapFailure()
    }

    suspend fun getConfig(serverUrl: String): Result<AuthConfigResponse> = withContext(Dispatchers.IO) {
        runCatching {
            requestJson(
                request = Request.Builder().url(base(serverUrl) + "/api/v1/auth/config").get().build(),
                adapter = moshi.adapter(AuthConfigResponse::class.java),
                emptyMessage = "Сервер вернул пустой ответ конфигурации.",
                allowRetry = true
            )
        }.mapFailure()
    }

    suspend fun register(
        serverUrl: String,
        email: String,
        password: String,
        displayName: String?
    ): Result<AuthResponse> = postAuth(
        base(serverUrl) + "/api/v1/auth/register",
        buildMap {
            put("email", email)
            put("password", password)
            if (!displayName.isNullOrBlank()) put("display_name", displayName)
        }
    )

    suspend fun login(serverUrl: String, email: String, password: String): Result<AuthResponse> =
        postAuth(base(serverUrl) + "/api/v1/auth/login", mapOf("email" to email, "password" to password))

    suspend fun me(serverUrl: String, token: String): Result<UserPublic> = withContext(Dispatchers.IO) {
        runCatching {
            val bearer = requireToken(token)
            requestJson(
                request = Request.Builder()
                    .url(base(serverUrl) + "/api/v1/auth/me")
                    .header("Authorization", "Bearer $bearer")
                    .get()
                    .build(),
                adapter = moshi.adapter(UserPublic::class.java),
                emptyMessage = "Сервер вернул пустой профиль.",
                allowRetry = true
            )
        }.mapFailure()
    }

    suspend fun logout(serverUrl: String, token: String): Result<Unit> = withContext(Dispatchers.IO) {
        runCatching {
            val bearer = requireToken(token)
            requestNoBody(
                request = Request.Builder()
                    .url(base(serverUrl) + "/api/v1/auth/logout")
                    .header("Authorization", "Bearer $bearer")
                    .post("{}".toRequestBody(jsonMedia))
                    .build(),
                allowRetry = true // идемпотентно
            )
        }.mapFailure()
    }

    /**
     * Список агентов (защищённый endpoint, owner Bearer token).
     * token по умолчанию берётся из SessionStore.lastKnownToken() для обратной совместимости
     * со старыми вызовами listAgents(serverUrl).
     */
    suspend fun listAgents(
        serverUrl: String,
        token: String = SessionStore.lastKnownToken()
    ): Result<AgentsResponse> = withContext(Dispatchers.IO) {
        runCatching {
            val bearer = requireToken(token)
            requestJson(
                request = Request.Builder()
                    .url(base(serverUrl) + "/api/v1/agents")
                    .header("Authorization", "Bearer $bearer")
                    .get()
                    .build(),
                adapter = moshi.adapter(AgentsResponse::class.java),
                emptyMessage = "Сервер вернул пустой список агентов.",
                allowRetry = true,
                defaultValue = AgentsResponse()
            )
        }.mapFailure()
    }

    suspend fun createPairCode(serverUrl: String, deviceName: String, platform: String): Result<DeviceCodeResponse> =
        withContext(Dispatchers.IO) {
            runCatching {
                val payload = mapAdapter().toJson(mapOf("device_name" to deviceName, "platform" to platform))
                requestJson(
                    request = Request.Builder()
                        .url(base(serverUrl) + "/api/v1/pair/device-code")
                        .post(payload.toRequestBody(jsonMedia))
                        .build(),
                    adapter = moshi.adapter(DeviceCodeResponse::class.java),
                    emptyMessage = "Сервер вернул пустой ответ при создании кода.",
                    allowRetry = false // не дублируем создание кода
                )
            }.mapFailure()
        }

    suspend fun pollPairStatus(serverUrl: String, deviceCode: String): Result<PairPollResponse> =
        withContext(Dispatchers.IO) {
            runCatching {
                val payload = mapAdapter().toJson(mapOf("device_code" to deviceCode))
                requestJson(
                    request = Request.Builder()
                        .url(base(serverUrl) + "/api/v1/pair/poll")
                        .post(payload.toRequestBody(jsonMedia))
                        .build(),
                    adapter = moshi.adapter(PairPollResponse::class.java),
                    emptyMessage = "Сервер вернул пустой ответ статуса пары.",
                    allowRetry = true // безопасен для повтора
                )
            }.mapFailure()
        }

    private suspend fun postAuth(url: String, payload: Map<String, String>): Result<AuthResponse> = withContext(Dispatchers.IO) {
        runCatching {
            val json = mapAdapter().toJson(payload)
            requestJson(
                request = Request.Builder().url(url).post(json.toRequestBody(jsonMedia)).build(),
                adapter = moshi.adapter(AuthResponse::class.java),
                emptyMessage = "Сервер вернул пустой ответ авторизации.",
                allowRetry = false // не дублируем вход/регистрацию
            )
        }.mapFailure()
    }

    private fun requireToken(token: String): String {
        val trimmed = token.trim()
        if (trimmed.isBlank()) {
            throw CorePairApiException(
                ApiErrorKind.UNAUTHORIZED,
                "Нужна авторизация. Войдите в аккаунт заново.",
                httpCode = 401,
                requiresReauth = true
            )
        }
        return trimmed
    }

    @Suppress("UNCHECKED_CAST")
    private fun mapAdapter(): com.squareup.moshi.JsonAdapter<Map<String, String>> =
        moshi.adapter(Map::class.java) as com.squareup.moshi.JsonAdapter<Map<String, String>>

    /**
     * Выполняет запрос с одной повторной попыткой для временных сетевых ошибок.
     * Повтор допускается только там, где это безопасно (allowRetry = true).
     */
    private fun <T> requestJson(
        request: Request,
        adapter: com.squareup.moshi.JsonAdapter<T>,
        emptyMessage: String,
        allowRetry: Boolean,
        defaultValue: T? = null
    ): T {
        val body = executeWithRetry(request, allowRetry)
        if (body.isBlank()) {
            return defaultValue ?: throw CorePairApiException(
                ApiErrorKind.PROTOCOL,
                emptyMessage
            )
        }
        return try {
            adapter.lenient().fromJson(body) ?: (defaultValue ?: throw CorePairApiException(
                ApiErrorKind.PROTOCOL,
                emptyMessage
            ))
        } catch (e: CorePairApiException) {
            throw e
        } catch (e: Throwable) {
            throw CorePairApiException(
                ApiErrorKind.PROTOCOL,
                "Не удалось разобрать ответ сервера. Попробуйте обновить приложение или проверьте сервер.",
                cause = e
            )
        }
    }

    private fun requestNoBody(request: Request, allowRetry: Boolean) {
        executeWithRetry(request, allowRetry)
    }

    private fun executeWithRetry(request: Request, allowRetry: Boolean): String {
        var lastNetworkError: Throwable? = null
        val attempts = if (allowRetry) 2 else 1
        for (attempt in 1..attempts) {
            try {
                return executeOnce(request)
            } catch (e: CorePairApiException) {
                // HTTP/протокол ошибки не повторяем.
                throw e
            } catch (e: Throwable) {
                val mapped = asNetworkException(e)
                lastNetworkError = mapped
                val transient = isTransientNetworkError(e)
                if (!allowRetry || !transient || attempt >= attempts) throw mapped
                // Короткая пауза перед повторной попыткой.
                try {
                    Thread.sleep(350)
                } catch (_: InterruptedException) {
                    Thread.currentThread().interrupt()
                    throw mapped
                }
            }
        }
        throw (lastNetworkError ?: CorePairApiException(ApiErrorKind.UNKNOWN, "Неизвестная ошибка сети."))
    }

    private fun executeOnce(request: Request): String {
        client.newCall(request).execute().use { resp ->
            val body = resp.body?.string().orEmpty()
            if (!resp.isSuccessful) {
                throw httpError(body = body, code = resp.code)
            }
            return body
        }
    }

    private fun isTransientNetworkError(t: Throwable): Boolean {
        return when (t) {
            is SocketTimeoutException -> true
            is InterruptedIOException -> true // таймаут OkHttp или обрыв соединения
            is ConnectException -> true
            is UnknownHostException -> false // DNS не резолвится — повтор бесполезен
            is IOException -> true
            else -> false
        }
    }

    private fun asNetworkException(t: Throwable): CorePairApiException {
        if (t is CorePairApiException) return t
        return when (t) {
            is UnknownHostException -> CorePairApiException(
                ApiErrorKind.NETWORK,
                "Не удалось найти сервер. Проверьте адрес и подключение к интернету.",
                cause = t
            )
            is SocketTimeoutException -> CorePairApiException(
                ApiErrorKind.TIMEOUT,
                "Сервер не ответил вовремя. Проверьте URL или состояние сервера и попробуйте снова.",
                cause = t
            )
            is InterruptedIOException -> CorePairApiException(
                ApiErrorKind.TIMEOUT,
                "Сервер не ответил вовремя. Проверьте URL или состояние сервера и попробуйте снова.",
                cause = t
            )
            is ConnectException -> CorePairApiException(
                ApiErrorKind.NETWORK,
                "Не удалось подключиться к серверу. Проверьте, запущен ли CorePair и верен ли адрес.",
                cause = t
            )
            is IOException -> CorePairApiException(
                ApiErrorKind.NETWORK,
                "Ошибка сети. Проверьте подключение к интернету.",
                cause = t
            )
            else -> CorePairApiException(
                ApiErrorKind.UNKNOWN,
                "Неожиданная ошибка. Попробуйте ещё раз.",
                cause = t
            )
        }
    }

    private fun httpError(body: String, code: Int): CorePairApiException {
        val rawDetail = extractServerDetail(body)
        val kind = when (code) {
            400, 422 -> ApiErrorKind.VALIDATION
            401 -> ApiErrorKind.UNAUTHORIZED
            403 -> ApiErrorKind.FORBIDDEN
            404 -> ApiErrorKind.NOT_FOUND
            408 -> ApiErrorKind.TIMEOUT
            409 -> ApiErrorKind.CONFLICT
            429 -> ApiErrorKind.RATE_LIMIT
            in 500..599 -> ApiErrorKind.SERVER
            else -> ApiErrorKind.UNKNOWN
        }

        val baseMessage = when (code) {
            400 -> "Неверный запрос."
            401 -> "Нужна авторизация. Войдите в аккаунт снова."
            403 -> "Доступ запрещён."
            404 -> "Не найдено. Проверьте адрес сервера."
            408 -> "Время ожидания истекло. Попробуйте снова."
            409 -> "Конфликт данных. Возможно, такой аккаунт уже существует."
            422 -> "Не удалось проверить данные. Проверьте введённые значения."
            429 -> "Слишком много запросов. Подождите немного и попробуйте снова."
            in 500..599 -> "Ошибка сервера ($code). Попробуйте позже."
            else -> "Ошибка запроса (HTTP $code)."
        }

        val safeDetail = sanitizeDetail(rawDetail)
        val msg = when {
            safeDetail == null -> baseMessage
            // Сохраняем маркер "expired" для совместимости с текущей логикой UI.
            safeDetail.contains("expired", ignoreCase = true) && !baseMessage.contains("expired", ignoreCase = true) ->
                "$baseMessage Срок действия кода истёк (expired)."
            else -> "$baseMessage $safeDetail"
        }

        return CorePairApiException(
            kind = kind,
            userMessage = msg,
            httpCode = code,
            requiresReauth = code == 401
        )
    }

    private fun extractServerDetail(body: String): String? {
        val parsed = try {
            val err = moshi.adapter(ApiErrorResponse::class.java).lenient().fromJson(body)
            (err?.message ?: err?.error)?.takeIf { it.isNotBlank() }
        } catch (_: Throwable) {
            null
        }
        return parsed ?: body.takeIf { it.isNotBlank() }?.take(200)
    }

    /**
     * Оставляем только короткий безопасный текст для UI.
     * Не пропускаем технические/HTML ответы целиком.
     */
    private fun sanitizeDetail(detail: String?): String? {
        if (detail.isNullOrBlank()) return null
        val oneLine = detail.replace(Regex("\\s+"), " ").trim()
        if (oneLine.isBlank()) return null
        // Не показываем HTML/страницу целиком.
        if (oneLine.startsWith("<!DOCTYPE", ignoreCase = true) || oneLine.startsWith("<html", ignoreCase = true)) {
            return null
        }
        val trimmed = oneLine.take(160)
        // Если сервер отдал нечитабельный текст, не дублируем.
        return trimmed
    }

    private fun <T> Result<T>.mapFailure(): Result<T> {
        return fold(
            onSuccess = { Result.success(it) },
            onFailure = { Result.failure(asNetworkException(it)) }
        )
    }

    companion object {
        fun friendlyMessage(t: Throwable): String {
            return when (t) {
                is CorePairApiException -> t.userMessage
                is UnknownHostException -> "Не удалось найти сервер. Проверьте адрес и подключение к интернету."
                is SocketTimeoutException -> "Сервер не ответил вовремя. Проверьте URL или состояние сервера и попробуйте снова."
                is InterruptedIOException -> "Сервер не ответил вовремя. Проверьте URL или состояние сервера и попробуйте снова."
                is ConnectException -> "Не удалось подключиться к серверу. Проверьте, запущен ли CorePair и верен ли адрес."
                is IOException -> "Ошибка сети. Проверьте подключение к интернету."
                else -> t.message?.takeIf { it.isNotBlank() } ?: "Неожиданная ошибка. Попробуйте ещё раз."
            }
        }

        /** Сигнал для UI: ошибка означает, что нужна повторная авторизация. */
        fun requiresReauth(t: Throwable): Boolean {
            return when (t) {
                is CorePairApiException -> t.requiresReauth || t.kind == ApiErrorKind.UNAUTHORIZED
                else -> false
            }
        }
    }
}