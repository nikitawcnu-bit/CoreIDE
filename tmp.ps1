$path = "android/app/src/main/java/com/coreide/corepair/data/SessionStore.kt"
$c = Get-Content -Raw $path
# show around saveSession
$idx = $c.IndexOf("suspend fun saveSession")
$c.Substring($idx, 400)
