package com.coreide.corepair.data

import android.content.Context
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map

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

    val serverUrl: Flow<String> = context.dataStore.data.map { it[serverUrlKey] ?: "http://10.0.2.2:8787" }
    val token: Flow<String> = context.dataStore.data.map { it[tokenKey] ?: "" }
    val email: Flow<String> = context.dataStore.data.map { it[emailKey] ?: "" }
    val displayName: Flow<String> = context.dataStore.data.map { it[displayNameKey] ?: "" }
    val mode: Flow<String> = context.dataStore.data.map { it[modeKey] ?: "" }
    val lastDeviceCode: Flow<String> = context.dataStore.data.map { it[lastDeviceCodeKey] ?: "" }
    val lastUserCode: Flow<String> = context.dataStore.data.map { it[lastUserCodeKey] ?: "" }

    suspend fun saveServerUrl(url: String) {
        context.dataStore.edit { it[serverUrlKey] = url.trim().trimEnd('/') }
    }

    suspend fun saveSession(auth: AuthResponse) {
        context.dataStore.edit {
            it[tokenKey] = auth.token
            it[refreshTokenKey] = auth.refresh_token ?: ""
            it[emailKey] = auth.user.email
            it[displayNameKey] = auth.user.display_name
            it[userIdKey] = auth.user.id
            it[modeKey] = auth.mode
        }
    }

    suspend fun savePairCode(deviceCode: String, userCode: String) {
        context.dataStore.edit {
            it[lastDeviceCodeKey] = deviceCode
            it[lastUserCodeKey] = userCode
        }
    }

    suspend fun clearPairCode() {
        context.dataStore.edit {
            it.remove(lastDeviceCodeKey)
            it.remove(lastUserCodeKey)
        }
    }

    suspend fun clearSession() {
        context.dataStore.edit {
            it.remove(tokenKey)
            it.remove(refreshTokenKey)
            it.remove(emailKey)
            it.remove(displayNameKey)
            it.remove(userIdKey)
            it.remove(modeKey)
        }
    }
}
