package com.coreide.corepair.data

import android.content.Context
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.emptyPreferences
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.map
import java.io.IOException

// Приватное хранилище приложения (app-private DataStore). Токены/сессия не логируются.
private val Context.dataStore by preferencesDataStore(name = "corepair_session")

class SessionStore(private val context: Context) {
    private val serverUrlKey = stringPreferencesKey("server_url")
    private val tokenKey = stringPreferencesKey("token")
    private val refreshTokenKey = stringPreferencesKey("refresh_token")
    private val emailKey = stringPreferencesKey("email")
    private val displayNameKey = stringPreferencesKey("display_name")
    private val userIdKey = stringPreferencesKey("user_id")
    private val modeKey = stringPreferencesKey("mode")
    private val lastDeviceCodeKey = stringPreferencesKey("last_device_code")
    private val lastUserCodeKey = stringPreferencesKey("last_user_code")

    val serverUrl: Flow<String> = context.dataStore.data
        .safe()
        .map { it[serverUrlKey]?.trimEnd('/').orEmpty().ifBlank { DEFAULT_SERVER_URL } }

    // Кэшируем последний известный токен в памяти процесса, чтобы API-слой мог
    // прикладывать owner Bearer-токен к защищённым запросам без изменения сигнатур.
    val token: Flow<String> = context.dataStore.data.safe().map {
        val value = it[tokenKey].orEmpty()
        cachedToken = value
        value
    }
    val email: Flow<String> = context.dataStore.data.safe().map { it[emailKey].orEmpty() }
    val displayName: Flow<String> = context.dataStore.data.safe().map { it[displayNameKey].orEmpty() }
    val mode: Flow<String> = context.dataStore.data.safe().map { it[modeKey].orEmpty() }
    val lastDeviceCode: Flow<String> = context.dataStore.data.safe().map { it[lastDeviceCodeKey].orEmpty() }
    val lastUserCode: Flow<String> = context.dataStore.data.safe().map { it[lastUserCodeKey].orEmpty() }

    suspend fun saveServerUrl(url: String) {
        val normalized = url.trim().trimEnd('/')
        context.dataStore.edit { prefs ->
            if (normalized.isBlank()) prefs.remove(serverUrlKey) else prefs[serverUrlKey] = normalized
        }
    }

    suspend fun saveSession(auth: AuthResponse) {
        // Важно: не логируем token/refresh_token и не отдаём их дальше сохранённого состояния.
        val tokenValue = auth.token.trim()
        val refresh = auth.refresh_token?.trim().orEmpty()
        context.dataStore.edit { prefs ->
            prefs[tokenKey] = tokenValue
            if (refresh.isBlank()) prefs.remove(refreshTokenKey) else prefs[refreshTokenKey] = refresh
            prefs[emailKey] = auth.user.email.trim()
            prefs[displayNameKey] = auth.user.display_name.trim()
            prefs[userIdKey] = auth.user.id.trim()
            prefs[modeKey] = auth.mode.trim().ifBlank { "local" }
        }
        cachedToken = tokenValue
    }

    suspend fun savePairCode(deviceCode: String, userCode: String) {
        context.dataStore.edit { prefs ->
            val dc = deviceCode.trim()
            val uc = userCode.trim()
            if (dc.isBlank()) prefs.remove(lastDeviceCodeKey) else prefs[lastDeviceCodeKey] = dc
            if (uc.isBlank()) prefs.remove(lastUserCodeKey) else prefs[lastUserCodeKey] = uc
        }
    }

    suspend fun clearPairCode() {
        context.dataStore.edit { prefs ->
            prefs.remove(lastDeviceCodeKey)
            prefs.remove(lastUserCodeKey)
        }
    }

    suspend fun clearSession() {
        context.dataStore.edit { prefs ->
            prefs.remove(tokenKey)
            prefs.remove(refreshTokenKey)
            prefs.remove(emailKey)
            prefs.remove(displayNameKey)
            prefs.remove(userIdKey)
            prefs.remove(modeKey)
            // Код пары не является auth-сессией; оставляем его, чтобы пользователь мог завершить pairing.
        }
        cachedToken = ""
    }

    private fun Flow<androidx.datastore.preferences.core.Preferences>.safe(): Flow<androidx.datastore.preferences.core.Preferences> {
        return catch { e ->
            // Не падаем на битых/недоступных prefs; отдаём пустое состояние вместо краша чтения.
            if (e is IOException) emit(emptyPreferences()) else throw e
        }
    }

    companion object {
        private const val DEFAULT_SERVER_URL = "http://10.0.2.2:8787"

        @Volatile
        private var cachedToken: String = ""

        /**
         * Последний известный owner-токен (в памяти процесса).
         * Используется как безопасный fallback для обратной совместимости сигнатур API.
         */
        fun lastKnownToken(): String = cachedToken
    }
}