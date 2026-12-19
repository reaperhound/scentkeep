use std::{env, fs, path::PathBuf};

fn main() {
    tauri_build::build();
    // Android init regenerates the Gradle project. Keep our app plugin in source control.
    println!("cargo:rerun-if-env-changed=TAURI_ANDROID_PROJECT_PATH");
    println!("cargo:rerun-if-changed=android/ParfumoPlugin.kt");
    if let Some(project) = env::var_os("TAURI_ANDROID_PROJECT_PATH") {
        let package = PathBuf::from(project).join("app/src/main/java/com/scentkeep/app");
        fs::create_dir_all(&package).expect("create Android app package");
        fs::copy("android/ParfumoPlugin.kt", package.join("ParfumoPlugin.kt"))
            .expect("install the Android Parfumo browser");
    }
}
