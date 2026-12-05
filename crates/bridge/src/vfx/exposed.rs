//! Every method the bridge names for QML is one QML can call or hear: a `#[cxx_name]` without
//! `#[qinvokable]` or `#[qsignal]` builds, but QML finds no such function on the device (#57).

const SOURCE: &str = include_str!("../vfx.rs");
const NAMED: &str = "#[cxx_name";
const MARKS: [&str; 2] = ["#[qinvokable]", "#[qsignal]"];

#[test]
fn every_named_method_is_invokable_or_a_signal() {
    let lines: Vec<&str> = SOURCE.lines().map(str::trim).collect();

    for (at, line) in lines.iter().enumerate() {
        if !line.starts_with(NAMED) {
            continue;
        }
        // The attribute above the name, past doc comments.
        let above = lines[..at].iter().rev().find(|l| !l.starts_with("///"));
        let marked = above.is_some_and(|l| MARKS.contains(l));
        assert!(
            marked,
            "line {}: {line} is neither invokable nor a signal",
            at + 1
        );
    }
}
