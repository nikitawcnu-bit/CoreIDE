package com.coreide.corepair.data

import com.squareup.moshi.Moshi
import com.squareup.moshi.kotlin.reflect.KotlinJsonAdapterFactory
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody

class CorePairApi {
    private val client = OkHttpClient()
    private val moshi: Moshi = Moshi.Builder().add(KotlinJsonAdapterFactory()).build()
    private val jsonMedia = "application/json; charset=utf-8".toMediaType()

    private fun base(url: String) = url.trim().trimEnd('/')

    suspend fun getConfig(serverUrl: String): Result<AuthConfigResponse> = withContext(Dispatchers.IO) {
        runCatching {
            val req = Request.Builder().url(base(serverUrl) + "/api/v1/auth/config").get().build()
            client.newCall(req).execute().use { resp ->
                val body = resp.body?.string().orEmpty()
                if (!resp.isSuccessful) error(parseError(body, resp.code))
                moshi.adapter(AuthConfigResponse::class.java).fromJson(body) ?: error("Empty response")
            }
        }
    }

    suspend fun register(serverUrl: String, email: String, password: String, displayName: String?): Result<AuthResponse> =
        postAuth(base(serverUrl) + "/api/v1/auth/register", mapOf(
            "email" to email,
            "password" to password,
            "display_name" to (displayName ?: "")
        ).filterValues { it.isNotEmpty() })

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
                moshi.adapter(UserPublic::class.java).fromJson(body) ?: error("Empty response")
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
                val payload = moshi.adapter(Map::class.java).toJson(mapOf("device_name" to deviceName, "platform" to platform))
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

    private suspend fun postAuth(url: String, payload: Map<String, String>): Result<AuthResponse> = withContext(Dispatchers.IO) {
        runCatching {
            val json = moshi.adapter(Map::class.java).toJson(payload)
            val req = Request.Builder().url(url).post(json.toRequestBody(jsonMedia)).build()
            client.newCall(req).execute().use { resp ->
                val body = resp.body?.string().orEmpty()
                if (!resp.isSuccessful) error(parseError(body, resp.code))
                moshi.adapter(AuthResponse::class.java).fromJson(body) ?: error("Empty response")
            }
        }
    }

    private fun parseError(body: String, code: Int): String {
        return try {
            val err = moshi.adapter(ApiErrorResponse::class.java).fromJson(body)
            (err?.message ?: err?.error ?: body).ifBlank { "HTTP $code" }
        } catch (_: Throwable) {
            if (body.isBlank()) "HTTP $code" else body
        }
    }
}
