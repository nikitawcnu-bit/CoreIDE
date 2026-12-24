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
import java.net.ConnectException
import java.net.SocketTimeoutException
import java.net.UnknownHostException
import java.util.concurrent.TimeUnit

class CorePairApi {
    private val client = OkHttpClient.Builder()
        .connectTimeout(10, TimeUnit.SECONDS)
        .readTimeout(15, TimeUnit.SECONDS)
        .writeTimeout(15, TimeUnit.SECONDS)
        .build()

    private val moshi: Moshi = Moshi.Builder().add(KotlinJsonAdapterFactory()).build()
    private val jsonMedia = "application/json; charset=utf-8".toMediaType()

    private fun base(url: String) = url.trim().trimEnd('/')

    suspend fun getHealth(serverUrl: String): Result<HealthResponse> = withContext(Dispatchers.IO) {
        runCatching {
            val req = Request.Builder().url(base(serverUrl) + "/health").get().build()
            client.newCall(req).execute().use { resp ->
                val body = resp.body?.string().orEmpty()
                if (!resp.isSuccessful) error(parseError(body, resp.code))
                moshi.adapter(HealthResponse::class.java).fromJson(body) ?: error("Empty health response")
            }
        }
    }

    suspend fun getConfig(serverUrl: String): Result<AuthConfigResponse> = withContext(Dispatchers.IO) {
        runCatching {
            val req = Request.Builder().url(base(serverUrl) + "/api/v1/auth/config").get().build()
            client.newCall(req).execute().use { resp ->
                val body = resp.body?.string().orEmpty()
                if (!resp.isSuccessful) error(parseError(body, resp.code))
                moshi.adapter(AuthConfigResponse::class.java).fromJson(body) ?: error("Empty config response")
            }
        }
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
            val req = Request.Builder()
                .url(base(serverUrl) + "/api/v1/auth/me")
                .header("Authorization", "Bearer $token")
                .get()
                .build()
            client.newCall(req).execute().use { resp ->
                val body = resp.body?.string().orEmpty()
                if (!resp.isSuccessful) error(parseError(body, resp.code))
                moshi.adapter(UserPublic::class.java).fromJson(body) ?: error("Empty profile response")
            }
        }
    }

    suspend fun logout(serverUrl: String, token: String): Result<Unit> = withContext(Dispatchers.IO) {
        runCatching {
            val req = Request.Builder()
                .url(base(serverUrl) + "/api/v1/auth/logout")
                .header("Authorization", "Bearer $token")
                .post("{}".toRequestBody(jsonMedia))
                .build()
            client.newCall(req).execute().use { resp ->
                val body = resp.body?.string().orEmpty()
                if (!resp.isSuccessful) error(parseError(body, resp.code))
            }
        }
    }

    suspend fun listAgents(serverUrl: String): Result<AgentsResponse> = withContext(Dispatchers.IO) {
        runCatching {
            val req = Request.Builder().url(base(serverUrl) + "/api/v1/agents").get().build()
            client.newCall(req).execute().use { resp ->
                val body = resp.body?.string().orEmpty()
                if (!resp.isSuccessful) error(parseError(body, resp.code))
                moshi.adapter(AgentsResponse::class.java).fromJson(body) ?: AgentsResponse()
            }
        }
    }

    suspend fun createPairCode(serverUrl: String, deviceName: String, platform: String): Result<DeviceCodeResponse> =
        withContext(Dispatchers.IO) {
            runCatching {
                val payload = mapAdapter().toJson(mapOf("device_name" to deviceName, "platform" to platform))
                val req = Request.Builder()
                    .url(base(serverUrl) + "/api/v1/pair/device-code")
                    .post(payload.toRequestBody(jsonMedia))
                    .build()
                client.newCall(req).execute().use { resp ->
                    val body = resp.body?.string().orEmpty()
                    if (!resp.isSuccessful) error(parseError(body, resp.code))
                    moshi.adapter(DeviceCodeResponse::class.java).fromJson(body) ?: error("Empty response")
                }
            }
        }

    suspend fun pollPairStatus(serverUrl: String, deviceCode: String): Result<PairPollResponse> =
        withContext(Dispatchers.IO) {
            runCatching {
                val payload = mapAdapter().toJson(mapOf("device_code" to deviceCode))
                val req = Request.Builder()
                    .url(base(serverUrl) + "/api/v1/pair/poll")
                    .post(payload.toRequestBody(jsonMedia))
                    .build()
                client.newCall(req).execute().use { resp ->
                    val body = resp.body?.string().orEmpty()
                    if (!resp.isSuccessful) error(parseError(body, resp.code))
                    moshi.adapter(PairPollResponse::class.java).fromJson(body) ?: error("Empty response")
                }
            }
        }

    private suspend fun postAuth(url: String, payload: Map<String, String>): Result<AuthResponse> = withContext(Dispatchers.IO) {
        runCatching {
            val json = mapAdapter().toJson(payload)
            val req = Request.Builder().url(url).post(json.toRequestBody(jsonMedia)).build()
            client.newCall(req).execute().use { resp ->
                val body = resp.body?.string().orEmpty()
                if (!resp.isSuccessful) error(parseError(body, resp.code))
                moshi.adapter(AuthResponse::class.java).fromJson(body) ?: error("Empty response")
            }
        }
    }

    @Suppress("UNCHECKED_CAST")
    private fun mapAdapter(): com.squareup.moshi.JsonAdapter<Map<String, String>> =
        moshi.adapter(Map::class.java) as com.squareup.moshi.JsonAdapter<Map<String, String>>

    private fun parseError(body: String, code: Int): String {
        val parsed = try {
            val err = moshi.adapter(ApiErrorResponse::class.java).fromJson(body)
            (err?.message ?: err?.error)?.takeIf { it.isNotBlank() }
        } catch (_: Throwable) {
            null
        }
        val raw = parsed ?: body.takeIf { it.isNotBlank() }?.take(200)
        val prefix = when (code) {
            400 -> "Bad request"
            401 -> "Unauthorized"
            403 -> "Forbidden"
            404 -> "Not found"
            408 -> "Request timeout"
            409 -> "Conflict"
            422 -> "Validation error"
            429 -> "Too many requests"
            in 500..599 -> "Server error ($code)"
            else -> "HTTP $code"
        }
        return when {
            raw.isNullOrBlank() -> prefix
            raw.equals(prefix, ignoreCase = true) -> prefix
            else -> "$prefix: $raw"
        }
    }

    companion object {
        fun friendlyMessage(t: Throwable): String {
            return when (t) {
                is UnknownHostException -> "Cannot resolve server address. Check the URL and your network connection."
                is ConnectException -> "Cannot connect to server. Is CorePair running and the URL correct?"
                is SocketTimeoutException -> "Server did not respond in time. Check network/server and try again."
                is IOException -> t.message?.takeIf { it.isNotBlank() } ?: "Network error. Check your connection."
                else -> t.message?.takeIf { it.isNotBlank() } ?: "Unexpected error"
            }
        }
    }
}
