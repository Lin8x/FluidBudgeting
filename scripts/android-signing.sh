#!/usr/bin/env bash
# Wire the release keystore into the generated Android project. Reads only environment
# variables (CI secrets); with none set, the APK is built unsigned for local testing.
source "$(dirname "$0")/lib.sh"
gradle=apps/desktop/src-tauri/gen/android/app/build.gradle.kts
[ -f "$gradle" ] || die "Run 'pnpm exec tauri android init' first"
if [ -z "${ANDROID_KEYSTORE_B64:-}" ]; then warn "ANDROID_KEYSTORE_B64 not set: building an unsigned APK"; exit 0; fi
ks="$RUNNER_TEMP/fluidbudgeting-release.p12"
[ -n "${RUNNER_TEMP:-}" ] || ks="$(mktemp -d)/fluidbudgeting-release.p12"
printf '%s' "$ANDROID_KEYSTORE_B64" | base64 -d > "$ks"
props=apps/desktop/src-tauri/gen/android/keystore.properties
{ echo "storeFile=$ks"; echo "keyAlias=${ANDROID_KEY_ALIAS:-fluidbudgeting}"; } > "$props"
grep -q "fluidbudgetingRelease" "$gradle" && exit 0
python3 - "$gradle" <<'PY'
import sys, re
p = sys.argv[1]
s = open(p).read()
signing = '''
    signingConfigs {
        create("fluidbudgetingRelease") {
            val props = Properties().apply { load(rootProject.file("keystore.properties").inputStream()) }
            storeFile = file(props.getProperty("storeFile"))
            keyAlias = props.getProperty("keyAlias")
            // Passwords come from the environment only, never from a file.
            storePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
            keyPassword = System.getenv("ANDROID_KEY_PASSWORD")
            storeType = "PKCS12"
        }
    }
'''
# In the Kotlin DSL `java` means the Java extension, so import Properties instead of java.util.Properties.
if "import java.util.Properties" not in s:
    s = "import java.util.Properties\n" + s
s = s.replace("android {", "android {" + signing, 1)
s = re.sub(r'(getByName\("release"\)\s*\{)', r'\1\n            signingConfig = signingConfigs.getByName("fluidbudgetingRelease")', s, count=1)
open(p, "w").write(s)
PY
say "Release signing configured"
