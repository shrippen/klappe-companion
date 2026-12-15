//! The Android package: what its manifest and build file must say for the camera and the
//! microphone (LF-79).

#[test]
fn android_package_may_use_camera_microphone_and_position() {
    // Photos and voice notes (LF-79): Qt asks the system for each of these when it is first
    // needed, which Android answers with "denied" for a permission the manifest lacks. The
    // camera stays optional so a device without one can install the app.
    let manifest = include_str!("../../../../app/android/AndroidManifest.xml");

    for permission in [
        "CAMERA",
        "RECORD_AUDIO",
        "ACCESS_FINE_LOCATION",
        "ACCESS_COARSE_LOCATION",
    ] {
        let line = format!(r#"<uses-permission android:name="android.permission.{permission}" />"#);
        assert!(manifest.contains(&line), "{permission}");
    }
    assert!(manifest.contains(
        r#"<uses-feature android:name="android.hardware.camera" android:required="false" />"#
    ));
}

#[test]
fn android_package_leaves_out_the_ffmpeg_backend() {
    // The Android backend of Qt Multimedia is the only one: the FFmpeg plugin and libraries would
    // be dead weight, and the plugin's name in libs.xml would stop Qt's loader at start.
    let gradle = include_str!("../../../../app/android/build.gradle");
    let main = include_str!("../../../../app/main.cpp");

    assert!(gradle.contains("libplugins_multimedia_ffmpegmediaplugin_arm64-v8a.so"));
    assert!(gradle.contains("'avcodec'"));
    assert!(main.contains(r#"qputenv("QT_MEDIA_BACKEND", "android")"#));
}

#[test]
fn the_files_of_this_phone_stay_out_of_every_backup() {
    // What the sync and the trash keep about this phone (when it saw a deletion, which media
    // files the server holds) is wrong on another one.
    let rules = [
        include_str!("../../../../app/android/res/xml/data_extraction_rules.xml"),
        include_str!("../../../../app/android/res/xml/backup_rules.xml"),
    ];

    for doc in ["abgleich", "tagesabschluss", "papierkorb", "medienserver"] {
        let line = format!(r#"<exclude domain="file" path="data/{doc}.yaml" />"#);
        // Cloud backup and device transfer in the first file, the one block of the second.
        assert_eq!(rules[0].matches(&line).count(), 2, "{doc}");
        assert_eq!(rules[1].matches(&line).count(), 1, "{doc}");
    }
}

/// What the app says of its Rust crates is what it is built with: else a release stops at its
/// last step (review #200).
#[test]
fn the_licences_of_the_crates_are_current() {
    let script = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/crate-licences.py"
    );
    let run = std::process::Command::new("python3")
        .args([script, "--check"])
        .output()
        .unwrap();

    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

/// The parts a reviewer found missing before the first release (#200), and the texts they ask.
#[test]
fn the_app_carries_the_licences_of_what_is_built_in() {
    let qt = include_str!("../../../../app/third_party/qt.txt");
    let rust = include_str!("../../../../app/third_party/rust-std.txt");

    for part in [
        "Freetype",
        "Harfbuzz",
        "Libpng",
        "Pcre2",
        "Libjpeg",
        "doubleconversion",
        "md4c",
        "yoga",
        "The FreeType Project LICENSE",
        "Independent JPEG Group",
    ] {
        assert!(qt.contains(part), "{part}");
    }
    for part in ["The Rust Project Developers", "gimli", "Unicode"] {
        assert!(rust.contains(part), "{part}");
    }
}

/// The lists name the versions a release is built with.
#[test]
fn the_licences_are_those_of_the_versions_built_with() {
    let build = include_str!("../../../../scripts/build-deps-android.sh");
    let version = |name: &str| {
        let start = format!("{name}=\"");
        let line = build.lines().find_map(|l| l.strip_prefix(&start)).unwrap();
        line.split('"').next().unwrap().to_owned()
    };
    let qt = include_str!("../../../../app/third_party/qt.txt");
    let rust = include_str!("../../../../app/third_party/rust-std.txt");

    assert!(qt.contains(&format!("Qt {} ", version("QT_VERSION"))));
    assert!(rust.contains(&format!("Rust {}:", version("RUST_VERSION"))));
}
