python - <<'PY'
from pathlib import Path
files = [
 'android/app/src/main/java/com/coreide/corepair/data/CorePairApi.kt',
 'android/app/src/main/java/com/coreide/corepair/data/Models.kt',
 'android/app/src/main/java/com/coreide/corepair/data/SessionStore.kt',
]
for f in files:
    s = Path(f).read_text(encoding='utf-8')
    print(f)
    print('  braces', s.count('{')-s.count('}'))
    print('  parens', s.count('(')-s.count(')'))
    print('  brackets', s.count('[')-s.count(']'))
    # check common issues
    print('  has package', s.startswith('package com.coreide.corepair.data'))
PY
