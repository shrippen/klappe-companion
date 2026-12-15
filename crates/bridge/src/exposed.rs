//! Every method the bridge names for QML is one QML can call or hear: a `#[cxx_name]` without
//! `#[qinvokable]` or `#[qsignal]` builds, but QML finds no such function on the device (#57).

const SOURCES: [(&str, &str); 4] = [
    ("light.rs", include_str!("light.rs")),
    ("shell.rs", include_str!("shell.rs")),
    ("sucher.rs", include_str!("sucher.rs")),
    ("vfx.rs", include_str!("vfx.rs")),
];
const NAMED: &str = "#[cxx_name";
const MARKS: [&str; 2] = ["#[qinvokable]", "#[qsignal]"];

#[test]
fn every_named_method_is_invokable_or_a_signal() {
    for (file, source) in SOURCES {
        check(file, source);
    }
}

fn check(file: &str, source: &str) {
    let lines: Vec<&str> = source.lines().map(str::trim).collect();

    for (at, line) in lines.iter().enumerate() {
        if !line.starts_with(NAMED) {
            continue;
        }
        // The attribute above the name, past doc comments.
        let above = lines[..at].iter().rev().find(|l| !l.starts_with("///"));
        let marked = above.is_some_and(|l| MARKS.contains(l));
        assert!(
            marked,
            "{file} line {}: {line} is neither invokable nor a signal",
            at + 1
        );
    }
}
