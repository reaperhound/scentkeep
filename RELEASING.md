# Releasing Scentkeep

The [Release workflow](.github/workflows/release.yml) runs when a `v*` tag is pushed. It builds Windows installers, a universal macOS disk image, and Linux packages for Arch, Debian, and Fedora plus an AppImage. It publishes the files to the GitHub Release for that tag.

## Prepare a version

From a clean working tree, choose an unused version and run:

```sh
python3 scripts/release.py prepare 0.2.0
```

The script uses the npm version pinned in `package.json`, matching CI. It updates the three version files and both JavaScript lockfiles, validates `npm ci`, refreshes the Rust lockfile, and runs `npm run check`. Review the diff and commit the release changes. If a check fails, fix it and rerun the failed check before committing.

Keep the npm pin when preparing releases: npm 11.6.2 can omit optional WebAssembly dependencies from this lockfile, producing a lockfile that npm 10 rejects.

## Publish

On `main`, with a clean working tree and the release commit in place, run:

```sh
python3 scripts/release.py publish
```

The script checks that all versions match, confirms the tag is unused and `main` is current, then asks before pushing the commit and tag. Follow the run under **GitHub → Actions → Release** and check its assets on the **Releases** page. If a tagged build fails, fix the problem in a new commit and use a new version and tag; rerunning an old tag uses the workflow from that tagged commit.

The updater artifacts require the repository's `TAURI_SIGNING_PRIVATE_KEY` GitHub Actions secret. Keep a secure backup of the signing key: future updates must use the same key so installed apps can verify them. The corresponding public key is in `src-tauri/tauri.conf.json`.

## Android APK

Tagged releases also build an ARM64 Android APK (Android 7 or newer). Before the first release, create an Android signing keystore and configure these repository Actions secrets:

- `ANDROID_KEYSTORE_BASE64`: the base64-encoded keystore file.
- `ANDROID_KEY_ALIAS`: the signing key alias.
- `ANDROID_KEYSTORE_PASSWORD`: the keystore password.
- `ANDROID_KEY_PASSWORD`: the key password.

Keep this keystore backed up: Android requires the same signing key for future updates. The Android job signs and verifies the APK before uploading it to the existing release; missing signing secrets fail the Android job. Desktop releases can still complete independently.

For local builds, install Java 17 and the Android SDK/NDK using the [Tauri Android prerequisites](https://v2.tauri.app/start/prerequisites/#android), set `JAVA_HOME`, `ANDROID_HOME`, and `NDK_HOME`, then run:

```sh
npm ci
npm run android:init -- --ci
npm run android:build
```

The unsigned release APK is under `src-tauri/gen/android/app/build/outputs/apk/universal/release/`. Sign it with your Android keystore before installing. For development on a connected device, use `npm run tauri -- android dev`. Android updates are installed from the release APK rather than the desktop updater. Android device behavior, including file pickers and Parfumo login, still needs device testing.
