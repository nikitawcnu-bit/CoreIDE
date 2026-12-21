package com.coreide.corepair.data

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

data class AgentDevice(
    val id: String = "",
    val name: String = "",
    val platform: String = "",
    val paired_at: String? = null,
    val last_seen_at: String? = null,
    val status: String = ""
)

data class AgentsResponse(
    val agents: List<AgentDevice> = emptyList()
)

data class DeviceCodeResponse(
    val device_code: String = "",
    val user_code: String = "",
    val verification_uri: String = "",
    val expires_in_seconds: Long = 0,
    val interval_seconds: Long = 0
)

data class ApiErrorResponse(
    val error: String? = null,
    val message: String? = null
)
