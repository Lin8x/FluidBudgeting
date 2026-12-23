#!/usr/bin/env bash
# Put the FluidBudgeting launcher icons into the generated Android project, and one launcher entry
# (activity alias) per icon people can choose. `tauri android init` fills the project with Tauri's
# placeholder icons, and gen/ isn't committed, so this runs before every Android build.
# Safe to run again.
source "$(dirname "$0")/lib.sh"
need node
main=apps/desktop/src-tauri/gen/android/app/src/main
[ -d "$main/res" ] || die "Run 'pnpm exec tauri android init' first"
cp -R apps/desktop/src-tauri/icons/android/. "$main/res/"

# The real activity becomes AppActivity; "MainActivity" stays as the default launcher entry, so home
# screen shortcuts made by older versions keep working.
src="$(dirname "$(find "$main/java" -name MainActivity.kt -o -name AppActivity.kt | head -1)")"
if [ -f "$src/MainActivity.kt" ]; then
  sed 's/class MainActivity/class AppActivity/' "$src/MainActivity.kt" > "$src/AppActivity.kt"
  rm "$src/MainActivity.kt"
fi
MANIFEST="$main/AndroidManifest.xml" node - <<'JS'
const fs = require("fs");
const file = process.env.MANIFEST;
const variants = Object.keys(JSON.parse(fs.readFileSync("design/icons/variants.json", "utf8")).variants);
let xml = fs.readFileSync(file, "utf8");
xml = xml.replace(/\n\s*<!-- icons:start -->[\s\S]*?<!-- icons:end -->/, "");
const activity = /<activity\b[^>]*android:name="\.(?:Main|App)Activity"[\s\S]*?<\/activity>/;
const found = xml.match(activity);
if (!found) throw new Error("AndroidManifest.xml has no main activity: did Tauri's template change?");
// The launcher filter moves from the activity to the aliases.
const bare = found[0].replace('android:name=".MainActivity"', 'android:name=".AppActivity"')
  .replace(/\s*<intent-filter>(?:(?!<\/intent-filter>)[\s\S])*android\.intent\.category\.LAUNCHER[\s\S]*?<\/intent-filter>/, "");
const aliases = variants.map((v) => {
  const name = v === "default" ? "MainActivity" : "Icon" + v[0].toUpperCase() + v.slice(1);
  const icon = v === "default" ? "ic_launcher" : "ic_launcher_" + v;
  return `        <activity-alias android:name=".${name}" android:targetActivity=".AppActivity" android:exported="true" android:enabled="${v === "default"}"
            android:icon="@mipmap/${icon}" android:roundIcon="@mipmap/${icon}_round" android:banner="@drawable/tv_banner" android:label="@string/main_activity_title">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
                <category android:name="android.intent.category.LEANBACK_LAUNCHER" />
            </intent-filter>
        </activity-alias>`;
}).join("\n");
xml = xml.replace(activity, () => `${bare}\n        <!-- icons:start -->\n${aliases}\n        <!-- icons:end -->`);
xml = xml.replace(/<application\b(?![^>]*roundIcon)/, '<application\n        android:roundIcon="@mipmap/ic_launcher_round"');
fs.writeFileSync(file, xml);
JS
say "Android launcher icons updated"
