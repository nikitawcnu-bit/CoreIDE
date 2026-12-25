package com.coreide.corepair.ui

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Cloud
import androidx.compose.material.icons.filled.ContentCopy
import androidx.compose.material.icons.filled.Dns
import androidx.compose.material.icons.filled.ErrorOutline
import androidx.compose.material.icons.filled.Info
import androidx.compose.material.icons.filled.Key
import androidx.compose.material.icons.filled.Link
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Visibility
import androidx.compose.material.icons.filled.VisibilityOff
import androidx.compose.material.icons.filled.WarningAmber
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

private val ScreenContentPadding = PaddingValues(bottom = 28.dp)
private val CardSpacing = 14.dp
private val SectionSpacing = 12.dp
private val ItemSpacing = 8.dp

@Composable
fun ConnectScreen(state: AppUiState, vm: AppViewModel) {
    LazyColumn(
        verticalArrangement = Arrangement.spacedBy(CardSpacing),
        contentPadding = ScreenContentPadding
    ) {
        item {
            GlassPanel(title = "Подключение к серверу") {
                Text(
                    "Подключите приложение к серверу CorePair на том же компьютере или в локальной сети.",
                    color = cpTextSecondary,
                    style = MaterialTheme.typography.bodyMedium
                )
                Spacer(Modifier.height(SectionSpacing))
                OutlinedTextField(
                    value = state.serverUrl,
                    onValueChange = vm::onServerUrlChange,
                    label = { Text("Адрес сервера CorePair") },
                    singleLine = true,
                    leadingIcon = { Icon(Icons.Default.Cloud, contentDescription = null) },
                    modifier = Modifier.fillMaxWidth(),
                    supportingText = {
                        Text("Эмулятор: http://10.0.2.2:8787  •  Телефон: http://<IP-ПК>:8787")
                    }
                )
                Spacer(Modifier.height(SectionSpacing))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    Button(
                        onClick = vm::saveServerAndCheck,
                        enabled = !state.busy,
                        modifier = Modifier.cpTouchTarget
                    ) {
                        Icon(Icons.Default.Dns, contentDescription = null)
                        Spacer(Modifier.size(8.dp))
                        Text(if (state.hasServerInfo) "Проверить снова" else "Сохранить и проверить")
                    }
                    OutlinedButton(
                        onClick = { vm.onServerUrlChange("http://10.0.2.2:8787") },
                        enabled = !state.busy,
                        modifier = Modifier.cpTouchTarget
                    ) {
                        Text("Адрес эмулятора")
                    }
                }
                Spacer(Modifier.height(ItemSpacing))
                Text(
                    "Совет: на реальном телефоне укажите LAN-IP компьютера и откройте порт 8787 в брандмауэре.",
                    color = cpTextSecondary,
                    style = MaterialTheme.typography.bodySmall
                )
            }
        }
        item {
            GlassPanel(title = "Состояние подключения") {
                val cfg = state.config
                val health = state.health
                when {
                    state.busy && !state.hasServerInfo -> {
                        SkeletonLines(count = 4)
                        Spacer(Modifier.height(10.dp))
                        InlineStatus(state = state, onRetry = vm::saveServerAndCheck)
                    }
                    cfg == null && health == null -> {
                        EmptyState(
                            icon = Icons.Default.Info,
                            title = "??????????? ??? ?? ?????????",
                            body = "??????? ????????? CorePair-?????? ?? ??????????. ????? ??????? ????? ??????? (??? ?????????: http://10.0.2.2:8787, ??? ????????? ????????: http://LAN-IP:8787) ? ??????? ?????????? ? ??????????.",
                            actionLabel = "????????? ???????????",
                            onAction = vm::saveServerAndCheck,
                            actionEnabled = !state.busy
                        )
                        Spacer(Modifier.height(6.dp))
                        InlineStatus(state = state, onRetry = vm::saveServerAndCheck)
                    }
                    else -> {
                        val mode = cfg?.mode ?: health?.auth_mode ?: "-"
                        val supa = cfg?.supabase_configured ?: health?.supabase_configured
                        StatusLine("Режим авторизации", modeLabel(mode))
                        StatusLine(
                            "Supabase настроен",
                            when (supa) {
                                null -> "Неизвестно"
                                true -> "Да"
                                false -> "Нет (локальный режим)"
                            }
                        )
                        StatusLine("URL Supabase", cfg?.supabase_url?.ifBlank { "(не задан)" } ?: "(не задан)")
                        if (health != null) {
                            StatusLine("Здоровье сервера", healthStatusLabel(health.status))
                            StatusLine("Сервис", "${health.service} ${health.version}".trim().ifBlank { "-" })
                            StatusLine("Время работы", formatUptime(health.uptime_seconds))
                        } else {
                            StatusLine("Здоровье сервера", "Недоступно (конфигурация загружена)")
                        }
                        Spacer(Modifier.height(10.dp))
                        InlineStatus(state = state, onRetry = vm::saveServerAndCheck)
                        if (state.lastError.isBlank() && !state.busy) {
                            Spacer(Modifier.height(ItemSpacing))
                            Text(
                                "Дальше: перейдите во вкладку «Аккаунт», чтобы войти, затем «Сопряжение», чтобы привязать телефон к агенту на ПК.",
                                color = cpTextSecondary,
                                style = MaterialTheme.typography.bodySmall
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun AccountScreen(state: AppUiState, vm: AppViewModel) {
    var showPassword by remember { mutableStateOf(false) }
    val signedIn = state.isSignedIn

    LazyColumn(
        verticalArrangement = Arrangement.spacedBy(CardSpacing),
        contentPadding = ScreenContentPadding
    ) {
        item {
            GlassPanel(title = "Аккаунт") {
                if (signedIn) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Icon(
                            Icons.Default.CheckCircle,
                            contentDescription = null,
                            tint = cpSuccessColor,
                            modifier = Modifier.size(20.dp)
                        )
                        Spacer(Modifier.width(8.dp))
                        Text("Вы вошли в аккаунт", color = cpSuccessColor, fontWeight = FontWeight.SemiBold)
                    }
                    Spacer(Modifier.height(ItemSpacing))
                    StatusLine("Email", state.savedEmail.ifBlank { "-" })
                    StatusLine("Имя", state.savedDisplayName.ifBlank { "-" })
                    StatusLine("Режим авторизации", state.savedMode.ifBlank { "-" })
                    Spacer(Modifier.height(SectionSpacing))
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        OutlinedButton(onClick = vm::loadProfile, enabled = !state.busy, modifier = Modifier.cpTouchTarget) {
                            Text("Обновить профиль")
                        }
                        OutlinedButton(onClick = vm::logout, enabled = !state.busy, modifier = Modifier.cpTouchTarget) {
                            Text("Выйти")
                        }
                    }
                    Spacer(Modifier.height(ItemSpacing))
                    Text(
                        "Теперь перейдите во вкладку «Сопряжение», чтобы привязать этот телефон к агенту на компьютере.",
                        color = cpTextSecondary,
                        style = MaterialTheme.typography.bodySmall
                    )
                } else {
                    Text(
                        "Войдите под тем же аккаунтом, чтобы использовать данные CorePair на устройствах.",
                        color = cpTextSecondary,
                        style = MaterialTheme.typography.bodyMedium
                    )
                    Spacer(Modifier.height(SectionSpacing))
                    if (isAuthRequiredMessage(state.lastError)) {
                        AuthRequiredBanner()
                        Spacer(Modifier.height(10.dp))
                    }
                    OutlinedTextField(
                        value = state.email,
                        onValueChange = vm::onEmailChange,
                        label = { Text("Email") },
                        singleLine = true,
                        leadingIcon = { Icon(Icons.Default.Person, contentDescription = null) },
                        modifier = Modifier.fillMaxWidth()
                    )
                    Spacer(Modifier.height(ItemSpacing))
                    OutlinedTextField(
                        value = state.password,
                        onValueChange = vm::onPasswordChange,
                        label = { Text("Пароль") },
                        singleLine = true,
                        visualTransformation = if (showPassword) VisualTransformation.None else PasswordVisualTransformation(),
                        leadingIcon = { Icon(Icons.Default.Key, contentDescription = null) },
                        trailingIcon = {
                            IconButton(onClick = { showPassword = !showPassword }, modifier = Modifier.cpTouchTarget) {
                                Icon(
                                    imageVector = if (showPassword) Icons.Default.VisibilityOff else Icons.Default.Visibility,
                                    contentDescription = if (showPassword) "Скрыть пароль" else "Показать пароль"
                                )
                            }
                        },
                        modifier = Modifier.fillMaxWidth(),
                        supportingText = { Text("Для новой записи пароль должен быть не менее 6 символов.") }
                    )
                    Spacer(Modifier.height(ItemSpacing))
                    OutlinedTextField(
                        value = state.displayName,
                        onValueChange = vm::onDisplayNameChange,
                        label = { Text("Имя (необязательно, для регистрации)") },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth()
                    )
                    Spacer(Modifier.height(SectionSpacing))
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        Button(
                            onClick = vm::login,
                            enabled = !state.busy && state.email.isNotBlank() && state.password.isNotBlank(),
                            modifier = Modifier.cpTouchTarget
                        ) { Text("Войти") }
                        OutlinedButton(
                            onClick = vm::register,
                            enabled = !state.busy && state.email.isNotBlank() && state.password.isNotBlank(),
                            modifier = Modifier.cpTouchTarget
                        ) { Text("Создать аккаунт") }
                    }
                    Spacer(Modifier.height(ItemSpacing))
                    Text(
                        "Если сервер использует Supabase, после регистрации может потребоваться подтверждение email.",
                        color = cpTextSecondary,
                        style = MaterialTheme.typography.bodySmall
                    )
                }
                Spacer(Modifier.height(ItemSpacing))
                InlineStatus(
                    state = state,
                    onRetry = if (signedIn) vm::loadProfile else null
                )
            }
        }
        if (signedIn) {
            item {
                GlassPanel(title = "Смена аккаунта") {
                    Text(
                        "Чтобы использовать другой аккаунт, сначала выйдите из текущего. Данные сервера и список сопряжений на этом устройстве сохранятся.",
                        color = cpTextSecondary,
                        style = MaterialTheme.typography.bodySmall
                    )
                }
            }
        }
    }
}

@Composable
fun PairingScreen(state: AppUiState, vm: AppViewModel) {
    val clipboard = LocalClipboardManager.current
    var copied by remember { mutableStateOf(false) }

    // Лёгкий авто-опрос, пока сопряжение ожидает подтверждения.
    LaunchedEffect(state.pairDeviceCode, state.pairStatus) {
        if (state.pairDeviceCode.isNotBlank() && state.pairStatus == "pending") {
            while (true) {
                delay(5000)
                val s = vm.ui.value
                if (s.pairDeviceCode.isBlank() || s.pairStatus != "pending" || s.busy) continue
                vm.pollPairStatus(manual = false)
            }
        }
    }
    LaunchedEffect(copied) {
        if (copied) {
            delay(2000)
            copied = false
        }
    }

    val pairStatus = state.pairStatus.ifBlank { if (state.pairCode.isNotBlank()) "pending" else "" }
    val isPending = pairStatus == "pending" && state.pairCode.isNotBlank()
    val isConfirmed = pairStatus == "confirmed"
    val isExpired = pairStatus == "expired"

    LazyColumn(
        verticalArrangement = Arrangement.spacedBy(CardSpacing),
        contentPadding = ScreenContentPadding
    ) {
        item {
            GlassPanel(title = "Сопряжение телефона") {
                Text(
                    "Привяжите этот телефон к агенту CorePair на компьютере. Код действует ограниченное время — это безопаснее, чем вручную создавать запись.",
                    color = cpTextSecondary,
                    style = MaterialTheme.typography.bodyMedium
                )
                Spacer(Modifier.height(10.dp))
                StepLine("1", "Создайте код сопряжения на этом телефоне.")
                StepLine("2", "Откройте агент CorePair на ПК и введите код.")
                StepLine("3", "Дождитесь подтверждения (статус проверится автоматически).")
                if (!state.isSignedIn) {
                    Spacer(Modifier.height(10.dp))
                    if (isAuthRequiredMessage(state.lastError)) {
                        AuthRequiredBanner()
                    } else {
                        InfoBanner(
                            text = "Совет: если в вашей конфигурации требуется аккаунт, сначала войдите на вкладке «Аккаунт». На локальном сервере сопряжение может работать и без входа.",
                            color = cpWarnColor
                        )
                    }
                }
                Spacer(Modifier.height(SectionSpacing))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    Button(
                        onClick = vm::createPairCode,
                        enabled = !state.busy,
                        modifier = Modifier.cpTouchTarget
                    ) {
                        Text(if (state.pairCode.isBlank() || isExpired || isConfirmed) "Создать код" else "Новый код")
                    }
                    OutlinedButton(
                        onClick = { vm.pollPairStatus(manual = true) },
                        enabled = !state.busy && state.pairDeviceCode.isNotBlank(),
                        modifier = Modifier.cpTouchTarget
                    ) {
                        Text("Проверить сейчас")
                    }
                }
                Spacer(Modifier.height(ItemSpacing))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    OutlinedButton(onClick = vm::refreshAgents, enabled = !state.busy, modifier = Modifier.cpTouchTarget) {
                        Text("Обновить агентов")
                    }
                    if (state.pairCode.isNotBlank() || state.pairDeviceCode.isNotBlank()) {
                        TextButton(onClick = vm::clearPairingSession, enabled = !state.busy, modifier = Modifier.cpTouchTarget) {
                            Text("Сбросить сеанс")
                        }
                    }
                }
                Spacer(Modifier.height(6.dp))
                InlineStatus(
                    state = state,
                    onRetry = when {
                        isPending && state.pairDeviceCode.isNotBlank() -> ({ vm.pollPairStatus(manual = true) })
                        state.lastError.isNotBlank() && state.pairCode.isBlank() -> vm::createPairCode
                        else -> null
                    }
                )
            }
        }
        item {
            GlassPanel(title = "Код сопряжения") {
                when {
                    state.busy && state.pairCode.isBlank() && state.pairDeviceCode.isBlank() && state.lastError.isBlank() -> {
                        SkeletonLines(count = 3)
                    }
                    state.pairCode.isBlank() -> {
                        EmptyState(
                            icon = Icons.Default.Link,
                            title = "Активного кода нет",
                            body = "Нажмите «Создать код», чтобы получить код сопряжения. Затем введите его в агенте CorePair на компьютере.",
                            actionLabel = "Создать код",
                            onAction = vm::createPairCode,
                            actionEnabled = !state.busy
                        )
                    }
                    else -> {
                        val (badgeLabel, badgeColor, badgeIcon) = when {
                            isConfirmed -> Triple("Подтверждено", cpSuccessColor, Icons.Default.CheckCircle)
                            isExpired -> Triple("Срок действия истёк", cpDangerColor, Icons.Default.ErrorOutline)
                            isPending -> Triple("Ожидает подтверждения", cpAccentSecondary, Icons.Default.Info)
                            else -> Triple(pairStatus.ifBlank { "Неизвестно" }, cpTextSecondary, Icons.Default.Info)
                        }
                        StatusBadge(label = badgeLabel, color = badgeColor, icon = badgeIcon)
                        Spacer(Modifier.height(SectionSpacing))
                        Text("Код для ввода на компьютере", color = cpTextSecondary, style = MaterialTheme.typography.labelLarge)
                        Spacer(Modifier.height(ItemSpacing))
                        Surface(
                            color = cpAccent.copy(alpha = 0.08f),
                            shape = MaterialTheme.shapes.medium,
                            border = androidx.compose.foundation.BorderStroke(1.dp, cpAccent.copy(alpha = 0.22f))
                        ) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 14.dp, vertical = 10.dp)
                            ) {
                                SelectionContainer(modifier = Modifier.weight(1f)) {
                                    Text(
                                        text = state.pairCode,
                                        style = MaterialTheme.typography.headlineMedium,
                                        fontWeight = FontWeight.Bold,
                                        color = if (isExpired) cpTextSecondary else cpAccent,
                                        fontFamily = FontFamily.Monospace
                                    )
                                }
                                IconButton(
                                    onClick = {
                                        clipboard.setText(AnnotatedString(state.pairCode))
                                        copied = true
                                    },
                                    modifier = Modifier.cpTouchTarget
                                ) {
                                    Icon(Icons.Default.ContentCopy, contentDescription = "Скопировать код", tint = cpAccent)
                                }
                            }
                        }
                        if (copied) {
                            Spacer(Modifier.height(6.dp))
                            Text("Код скопирован.", color = cpSuccessColor, style = MaterialTheme.typography.bodySmall)
                        }
                        if (state.pairExpiresIn > 0 && !isConfirmed) {
                            Spacer(Modifier.height(6.dp))
                            Text(
                                "Срок действия: около ${state.pairExpiresIn} сек.",
                                color = cpTextSecondary,
                                style = MaterialTheme.typography.bodySmall
                            )
                        }
                        Spacer(Modifier.height(ItemSpacing))
                        if (state.pairPollMessage.isNotBlank()) {
                            Text(state.pairPollMessage, color = cpTextPrimary, style = MaterialTheme.typography.bodyMedium)
                        }
                        if (isPending) {
                            Spacer(Modifier.height(ItemSpacing))
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                CircularProgressIndicator(
                                    modifier = Modifier.size(14.dp),
                                    strokeWidth = 2.dp,
                                    color = cpAccentSecondary
                                )
                                Spacer(Modifier.width(8.dp))
                                Text(
                                    "Автопроверка каждые 5 секунд, пока экран открыт.",
                                    color = cpTextSecondary,
                                    style = MaterialTheme.typography.bodySmall
                                )
                            }
                        }
                        if (isExpired) {
                            Spacer(Modifier.height(ItemSpacing))
                            InfoBanner("Код больше не действует. Создайте новый код и введите его на компьютере.", cpWarnColor)
                            Spacer(Modifier.height(ItemSpacing))
                            OutlinedButton(onClick = vm::createPairCode, enabled = !state.busy, modifier = Modifier.cpTouchTarget) {
                                Icon(Icons.Default.Refresh, contentDescription = null)
                                Spacer(Modifier.size(8.dp))
                                Text("Создать новый код")
                            }
                        }
                        if (isConfirmed) {
                            Spacer(Modifier.height(ItemSpacing))
                            InfoBanner(
                                text = "Сопряжение завершено. Если агент ещё не появился, нажмите «Обновить агентов» или откройте вкладку «Агенты».",
                                color = cpSuccessColor,
                                icon = Icons.Default.CheckCircle
                            )
                        }
                    }
                }
            }
        }
    }
}
@Composable
fun AgentsScreen(state: AppUiState, vm: AppViewModel) {
    val needsSignIn = !state.isSignedIn || state.phase == UiPhase.NEEDS_SIGN_IN || isAuthRequiredMessage(state.lastError)

    LazyColumn(
        verticalArrangement = Arrangement.spacedBy(CardSpacing),
        contentPadding = ScreenContentPadding
    ) {
        item {
            GlassPanel(title = "???????????? ??????") {
                Text(
                    "??????????, ??????? ???????????????? ?? ???? ??????? CorePair.",
                    color = cpTextSecondary,
                    style = MaterialTheme.typography.bodyMedium
                )
                Spacer(Modifier.height(SectionSpacing))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                    OutlinedButton(onClick = vm::refreshAgents, enabled = !state.busy, modifier = Modifier.cpTouchTarget) {
                        Icon(Icons.Default.Refresh, contentDescription = null)
                        Spacer(Modifier.size(8.dp))
                        Text("????????")
                    }
                    if (state.busy) {
                        CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.dp, color = cpAccent)
                    }
                    Spacer(Modifier.weight(1f))
                    Text("?????: ${state.agents.size}", color = cpTextSecondary, style = MaterialTheme.typography.labelLarge)
                }
                if (state.lastAgentsRefreshMs > 0L) {
                    Spacer(Modifier.height(6.dp))
                    Text(
                        "?????????: ${formatTime(state.lastAgentsRefreshMs)}",
                        color = cpTextSecondary,
                        style = MaterialTheme.typography.bodySmall
                    )
                }
                Spacer(Modifier.height(6.dp))
                if (needsSignIn) {
                    AuthRequiredBanner()
                    Spacer(Modifier.height(6.dp))
                }
                InlineStatus(state = state, onRetry = vm::refreshAgents)
            }
        }
        when {
            state.busy && state.agents.isEmpty() -> {
                item {
                    GlassPanel(title = "???????? ??????") {
                        SkeletonLines(count = 4)
                    }
                }
            }
            state.agents.isEmpty() -> {
                item {
                    GlassPanel {
                        val hadError = state.lastError.isNotBlank()
                        when {
                            needsSignIn -> {
                                EmptyState(
                                    icon = Icons.Default.Key,
                                    title = "????? ???? ? ???????",
                                    body = "?????? ??????? ???????? ?????? ????? ?????. ???????? ??????? ?????????, ??????? (??? ?????????????????), ????? ????????? ???? ? ??????? ??????????.",
                                    actionLabel = "???????? ????? ?????",
                                    onAction = vm::refreshAgents,
                                    actionEnabled = !state.busy
                                )
                            }
                            hadError -> {
                                EmptyState(
                                    icon = Icons.Default.ErrorOutline,
                                    title = "?? ??????? ????????? ???????",
                                    body = "????????? ??????????? ? ??????? ? ?????????? ??? ???. ???? ???????? ????????, ???????? ??????? ????????????? ? ?????????, ??? ????? ??????? ?????? ? ?????? ???????.",
                                    actionLabel = "????????? ????????",
                                    onAction = vm::refreshAgents,
                                    actionEnabled = !state.busy
                                )
                            }
                            else -> {
                                EmptyState(
                                    icon = Icons.Default.Dns,
                                    title = "??????? ???? ???",
                                    body = "??? ?????? ??????: 1) ????????? CorePair-?????? ? ????????? ????? ?? ??????? ?????????????; 2) ??????? ? ??????? ?? ??????? ?????????; 3) ???????? ??? ?? ??????? ???????????? ? ??????????? ??? ? ??????? ?? ??????????; 4) ????????? ???? ? ??????? ??????????.",
                                    actionLabel = "???????? ??????",
                                    onAction = vm::refreshAgents,
                                    actionEnabled = !state.busy
                                )
                            }
                        }
                    }
                }
            }
            else -> {
                items(state.agents, key = { agentKey(it) }) { agent ->
                    GlassPanel(title = agent.name.ifBlank { "????? ??? ?????" }) {
                        val status = agent.status.ifBlank { "unknown" }
                        StatusBadge(
                            label = statusLabel(status),
                            color = agentStatusColor(status),
                            icon = if (status.equals("online", true) || status.equals("active", true)) Icons.Default.CheckCircle else Icons.Default.Info
                        )
                        Spacer(Modifier.height(ItemSpacing))
                        StatusLine("?????????", agent.platform.ifBlank { "-" })
                        StatusLine("??????", statusLabel(status))
                        StatusLine("ID ??????", agent.id.ifBlank { "-" }, monospace = true)
                        if (!agent.client_version.isNullOrBlank()) StatusLine("?????? ???????", agent.client_version)
                        if (agent.capabilities.isNotEmpty()) StatusLine("???????????", agent.capabilities.joinToString(", "))
                        if (!agent.paired_at.isNullOrBlank()) StatusLine("????????", formatIsoDateTime(agent.paired_at))
                        if (!agent.last_seen_at.isNullOrBlank()) StatusLine("????????? ???????", formatIsoDateTime(agent.last_seen_at))
                    }
                }
            }
        }
    }
}

@Composable
fun StatusScreen(state: AppUiState, vm: AppViewModel) {
    val clipboard = LocalClipboardManager.current
    var copied by remember { mutableStateOf(false) }
    LaunchedEffect(copied) {
        if (copied) { delay(2000); copied = false }
    }

    LazyColumn(
        verticalArrangement = Arrangement.spacedBy(CardSpacing),
        contentPadding = ScreenContentPadding
    ) {
        item {
            GlassPanel(title = "Текущее состояние") {
                StatusLine("Статус", state.status.ifBlank { "Готово." })
                StatusLine("Выполняется запрос", if (state.busy) "Да" else "Нет")
                StatusLine("Последняя ошибка", state.lastError.ifBlank { "Нет" })
                if (state.phase == UiPhase.NEEDS_SIGN_IN || isAuthRequiredMessage(state.lastError)) {
                    Spacer(Modifier.height(ItemSpacing))
                    AuthRequiredBanner()
                }
                Spacer(Modifier.height(10.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    OutlinedButton(onClick = vm::clearError, enabled = state.lastError.isNotBlank(), modifier = Modifier.cpTouchTarget) {
                        Text("Сбросить ошибку")
                    }
                    OutlinedButton(
                        onClick = {
                            clipboard.setText(AnnotatedString(buildDiagnostics(state)))
                            copied = true
                        },
                        modifier = Modifier.cpTouchTarget
                    ) {
                        Icon(Icons.Default.ContentCopy, contentDescription = null)
                        Spacer(Modifier.size(8.dp))
                        Text(if (copied) "Скопировано" else "Скопировать диагностику")
                    }
                }
            }
        }
        item {
            GlassPanel(title = "Подключение") {
                StatusLine("Адрес сервера", state.serverUrl)
                val cfg = state.config
                val health = state.health
                StatusLine("Режим сервера", modeLabel(cfg?.mode ?: health?.auth_mode ?: ""))
                StatusLine("Supabase настроен", when (cfg?.supabase_configured ?: health?.supabase_configured) {
                    null -> "Неизвестно"
                    true -> "Да"
                    false -> "Нет"
                })
                StatusLine("URL Supabase", cfg?.supabase_url?.ifBlank { "(не задан)" } ?: "(не задан)")
                if (health != null) {
                    StatusLine("Здоровье", healthStatusLabel(health.status))
                    StatusLine("Версия", health.version.ifBlank { "-" })
                    StatusLine("Аптайм", formatUptime(health.uptime_seconds))
                } else {
                    StatusLine("Здоровье", "Не загружено")
                }
            }
        }
        item {
            GlassPanel(title = "Сессия и сопряжение") {
                StatusLine("Вход выполнен", if (state.isSignedIn) "Да" else "Нет")
                StatusLine("Email", state.savedEmail.ifBlank { "-" })
                StatusLine("Имя", state.savedDisplayName.ifBlank { "-" })
                StatusLine("Режим сессии", state.savedMode.ifBlank { "-" })
                StatusLine("Агентов в списке", state.agents.size.toString())
                StatusLine("Последний код", state.pairCode.ifBlank { "-" }, monospace = true)
                StatusLine("Статус сопряжения", pairStatusLabel(state.pairStatus))
                if (state.lastAgentsRefreshMs > 0L) {
                    StatusLine("Список обновлён", formatTime(state.lastAgentsRefreshMs))
                }
            }
        }
        item {
            GlassPanel(title = "Что проверить, если не работает") {
                TroubleshootLine("Не удаётся подключиться", "Проверьте адрес сервера. Для эмулятора — 10.0.2.2; для реального телефона — LAN-IP компьютера и открытый порт 8787.")
                TroubleshootLine("Не получается войти", "Проверьте email/пароль и режим авторизации сервера. При использовании Supabase подтвердите email перед входом.")
                TroubleshootLine("После сопряжения нет агентов", "Нажмите кнопку «Обновить». Убедитесь, что агент на ПК подтверждён и привязан к тому же серверу.")
                TroubleshootLine("Код сопряжения истёк", "Создайте новый код и введите его на компьютере, пока он не истёк.")
                TroubleshootLine("Ошибка «Нужна авторизация»", "Сессия истекла или отсутствует. Откройте вкладку «Аккаунт» и войдите снова.")
            }
        }
    }
}

@Composable
fun StatusLine(
    label: String,
    value: String,
    monospace: Boolean = false,
    maxLines: Int = 3
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 4.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Text(
            text = label,
            color = cpTextSecondary,
            style = MaterialTheme.typography.bodyMedium,
            modifier = Modifier.weight(0.9f)
        )
        Text(
            text = value,
            color = cpTextPrimary,
            style = MaterialTheme.typography.bodyMedium,
            fontWeight = FontWeight.Medium,
            fontFamily = if (monospace) FontFamily.Monospace else null,
            maxLines = maxLines,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1.1f)
        )
    }
}

@Composable
private fun InlineStatus(
    state: AppUiState,
    onRetry: (() -> Unit)? = null
) {
    if (state.busy) {
        Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(vertical = 4.dp)) {
            CircularProgressIndicator(modifier = Modifier.size(18.dp), strokeWidth = 2.dp, color = cpAccent)
            Spacer(Modifier.width(10.dp))
            Text(
                text = state.status.ifBlank { "Загрузка…" },
                color = cpTextSecondary,
                style = MaterialTheme.typography.bodySmall,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis
            )
        }
        return
    }

    val isError = state.lastError.isNotBlank()
    val text = when {
        isError -> "Ошибка: ${state.lastError}"
        state.status.isNotBlank() -> state.status
        else -> "Готово."
    }
    Column(modifier = Modifier.padding(vertical = 2.dp)) {
        Row(verticalAlignment = Alignment.Top) {
            if (isError) {
                Icon(
                    Icons.Default.ErrorOutline,
                    contentDescription = null,
                    tint = cpDangerColor,
                    modifier = Modifier.size(16.dp)
                )
                Spacer(Modifier.width(8.dp))
            }
            Text(
                text = text,
                color = if (isError) cpDangerColor else cpTextSecondary,
                style = MaterialTheme.typography.bodySmall,
                modifier = Modifier.weight(1f, fill = false)
            )
        }
        if (isError && onRetry != null) {
            Spacer(Modifier.height(8.dp))
            OutlinedButton(onClick = onRetry, modifier = Modifier.cpTouchTarget) {
                Icon(Icons.Default.Refresh, contentDescription = null, modifier = Modifier.size(16.dp))
                Spacer(Modifier.width(8.dp))
                Text("Повторить")
            }
        }
    }
}

@Composable
private fun EmptyState(
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    title: String,
    body: String,
    actionLabel: String? = null,
    onAction: (() -> Unit)? = null,
    actionEnabled: Boolean = true
) {
    Column(modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp)) {
        Icon(icon, contentDescription = null, tint = cpAccent, modifier = Modifier.size(32.dp))
        Spacer(Modifier.height(10.dp))
        Text(title, color = cpTextPrimary, style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
        Spacer(Modifier.height(4.dp))
        Text(body, color = cpTextSecondary, style = MaterialTheme.typography.bodySmall)
        if (actionLabel != null && onAction != null) {
            Spacer(Modifier.height(SectionSpacing))
            OutlinedButton(onClick = onAction, enabled = actionEnabled, modifier = Modifier.cpTouchTarget) {
                Text(actionLabel)
            }
        }
    }
}

@Composable
private fun SkeletonLines(count: Int) {
    val transition = rememberInfiniteTransition(label = "skeleton")
    val alpha by transition.animateFloat(
        initialValue = 0.35f,
        targetValue = 0.85f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 900, easing = LinearEasing),
            repeatMode = RepeatMode.Reverse
        ),
        label = "skeletonAlpha"
    )
    val base = cpTextSecondary.copy(alpha = 0.18f)
    Column(verticalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
        repeat(count) { index ->
            val fraction = when {
                index == count - 1 && count > 1 -> 0.55f
                index % 2 == 0 -> 1f
                else -> 0.78f
            }
            Box(
                modifier = Modifier
                    .fillMaxWidth(fraction)
                    .height(14.dp)
                    .alpha(alpha)
                    .background(base, shape = MaterialTheme.shapes.small)
            )
        }
    }
}

@Composable
private fun StepLine(number: String, text: String) {
    Row(modifier = Modifier.padding(vertical = 4.dp), verticalAlignment = Alignment.Top) {
        Surface(color = cpAccent.copy(alpha = 0.14f), shape = MaterialTheme.shapes.small) {
            Text(
                number,
                color = cpAccent,
                style = MaterialTheme.typography.labelMedium,
                modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp),
                fontWeight = FontWeight.Bold
            )
        }
        Spacer(Modifier.width(10.dp))
        Text(text, color = cpTextSecondary, style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun StatusBadge(
    label: String,
    color: Color,
    icon: androidx.compose.ui.graphics.vector.ImageVector
) {
    Surface(color = color.copy(alpha = 0.14f), shape = MaterialTheme.shapes.large) {
        Row(
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Icon(icon, contentDescription = null, tint = color, modifier = Modifier.size(14.dp))
            Spacer(Modifier.width(6.dp))
            Text(label, color = color, style = MaterialTheme.typography.labelMedium, fontWeight = FontWeight.Medium)
        }
    }
}

@Composable
private fun InfoBanner(
    text: String,
    color: Color,
    icon: androidx.compose.ui.graphics.vector.ImageVector = Icons.Default.WarningAmber
) {
    Surface(color = color.copy(alpha = 0.10f), shape = MaterialTheme.shapes.medium) {
        Row(modifier = Modifier.padding(12.dp), verticalAlignment = Alignment.Top) {
            Icon(icon, contentDescription = null, tint = color, modifier = Modifier.size(16.dp))
            Spacer(Modifier.width(8.dp))
            Text(text, color = cpTextPrimary, style = MaterialTheme.typography.bodySmall)
        }
    }
}

@Composable
private fun AuthRequiredBanner() {
    InfoBanner(
        text = "Нужен вход в аккаунт. Откройте вкладку «Аккаунт» и войдите снова — после этого повторите действие.",
        color = cpWarnColor
    )
}

@Composable
private fun TroubleshootLine(problem: String, solution: String) {
    Column(modifier = Modifier.padding(vertical = 6.dp)) {
        Text(problem, color = cpTextPrimary, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyMedium)
        Spacer(Modifier.height(2.dp))
        Text(solution, color = cpTextSecondary, style = MaterialTheme.typography.bodySmall)
    }
}

private fun isAuthRequiredMessage(message: String): Boolean {
    if (message.isBlank()) return false
    val m = message.lowercase(Locale.ROOT)
    return "авториз" in m || "войдите в аккаунт" in m || "unauthorized" in m || "нужен вход" in m
}

private fun agentKey(agent: com.coreide.corepair.data.AgentDevice): String {
    return agent.id.ifBlank { "${agent.name}|${agent.platform}|${agent.paired_at ?: ""}" }
}

private fun modeLabel(mode: String): String = when (mode.lowercase(Locale.ROOT)) {
    "supabase" -> "Supabase"
    "local" -> "Локальный (разработка)"
    "" -> "Неизвестно"
    else -> mode
}

private fun statusLabel(status: String): String = when (status.lowercase(Locale.ROOT)) {
    "online", "active" -> "В сети"
    "offline" -> "Не в сети"
    "pending" -> "Ожидание"
    "unknown", "" -> "Неизвестно"
    else -> status.replaceFirstChar { if (it.isLowerCase()) it.titlecase(Locale.ROOT) else it.toString() }
}

private fun pairStatusLabel(status: String): String = when (status.lowercase(Locale.ROOT)) {
    "pending" -> "Ожидает подтверждения"
    "confirmed" -> "Подтверждено"
    "expired" -> "Срок действия истёк"
    "" -> "-"
    else -> status
}

private fun healthStatusLabel(status: String): String = when (status.lowercase(Locale.ROOT)) {
    "ok" -> "OK"
    "" -> "-"
    else -> status
}

@Composable
private fun agentStatusColor(status: String): Color = when (status.lowercase(Locale.ROOT)) {
    "online", "active" -> cpSuccessColor
    "offline" -> cpDangerColor
    "pending" -> cpWarnColor
    else -> cpTextSecondary
}

private fun formatUptime(seconds: Long): String {
    if (seconds <= 0) return "0 с"
    val h = seconds / 3600
    val m = (seconds % 3600) / 60
    val s = seconds % 60
    return when {
        h > 0 -> "${h} ч ${m} мин ${s} с"
        m > 0 -> "${m} мин ${s} с"
        else -> "${s} с"
    }
}

private fun formatIsoDateTime(raw: String): String {
    val value = raw.trim()
    if (value.isBlank()) return "-"
    val patterns = listOf(
        "yyyy-MM-dd'T'HH:mm:ss.SSSXXX",
        "yyyy-MM-dd'T'HH:mm:ssXXX",
        "yyyy-MM-dd'T'HH:mm:ss.SSS'Z'",
        "yyyy-MM-dd'T'HH:mm:ss'Z'",
        "yyyy-MM-dd'T'HH:mm:ss.SSS",
        "yyyy-MM-dd'T'HH:mm:ss",
        "yyyy-MM-dd HH:mm:ss"
    )
    for (pattern in patterns) {
        try {
            val parser = SimpleDateFormat(pattern, Locale.US)
            if (pattern.endsWith("'Z'")) {
                parser.timeZone = java.util.TimeZone.getTimeZone("UTC")
            }
            val date = parser.parse(value)
            if (date != null) {
                val out = SimpleDateFormat("dd.MM.yyyy HH:mm", Locale.getDefault())
                out.timeZone = java.util.TimeZone.getDefault()
                return out.format(date)
            }
        } catch (_: Throwable) {
            // try next pattern
        }
    }
    // Fallback: ??????? ???????? ???????? ? ?????????? ????
    return value.replace('T', ' ').removeSuffix("Z").take(19).ifBlank { value }
}

private fun formatTime(ms: Long): String {
    return try {
        SimpleDateFormat("HH:mm:ss", Locale.getDefault()).format(Date(ms))
    } catch (_: Throwable) {
        ms.toString()
    }
}

private fun buildDiagnostics(state: AppUiState): String {
    val cfg = state.config
    val health = state.health
    return buildString {
        appendLine("CorePair Android diagnostics")
        appendLine("status=${state.status}")
        appendLine("busy=${state.busy}")
        appendLine("last_error=${state.lastError.ifBlank { "none" }}")
        appendLine("server_url=${state.serverUrl}")
        appendLine("server_mode=${cfg?.mode ?: health?.auth_mode ?: "unknown"}")
        appendLine("supabase_configured=${cfg?.supabase_configured ?: health?.supabase_configured}")
        appendLine("supabase_url=${cfg?.supabase_url ?: ""}")
        appendLine("health=${health?.status ?: "unknown"}")
        appendLine("version=${health?.version ?: ""}")
        appendLine("uptime_seconds=${health?.uptime_seconds ?: 0}")
        appendLine("signed_in=${state.isSignedIn}")
        appendLine("saved_email=${state.savedEmail}")
        appendLine("saved_mode=${state.savedMode}")
        appendLine("agents_count=${state.agents.size}")
        appendLine("pair_status=${state.pairStatus}")
        appendLine("has_pair_code=${state.pairCode.isNotBlank()}")
    }
}