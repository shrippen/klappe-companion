//! Who changed a take or a splat last: "Zuletzt: VFX-Assistenz · 11:42" (LF-78).

use klappe_datenblatt::{Mark, Reg, Splat, Take, Values};
use serde_json::Value;
use std::collections::BTreeMap;

use crate::clock::stamp_at;
use crate::i18n::fill;
use crate::session::Session;

const THIS_KEY: &str = "ui.who.this";
const OTHER_KEY: &str = "ui.who.other";
const LAST_KEY: &str = "ui.who.last";

/// The latest mark among the values. `Values` gives its marks only through its stored form.
fn newest(values: &Values) -> Mark {
    let Ok(json) = serde_json::to_value(values) else {
        return Mark::ZERO;
    };
    let Ok(regs) = serde_json::from_value::<BTreeMap<String, Reg<Value>>>(json) else {
        return Mark::ZERO;
    };

    regs.values().map(|r| r.at).max().unwrap_or(Mark::ZERO)
}

impl Session {
    /// The latest change among the take's own parts and its setup's answers, as a line; empty
    /// for a take never edited.
    pub(super) fn take_who(&self, take: &Take) -> String {
        let setup = self.sheet().answers_of(take);
        let own = [
            take.slate.at,
            take.time.at,
            take.splat.at,
            newest(&take.values),
        ];
        let answers = setup.map_or(Mark::ZERO, |s| newest(&s.values).max(s.shot.at));

        self.who_line(own.into_iter().chain([answers]).max().unwrap_or(Mark::ZERO))
    }

    /// The latest change among the splat's own parts, as a line; empty for one never edited.
    pub(super) fn splat_who(&self, splat: &Splat) -> String {
        let own = [
            splat.room.at,
            splat.light.at,
            splat.time.at,
            newest(&splat.values),
        ];

        self.who_line(own.into_iter().max().unwrap_or(Mark::ZERO))
    }

    /// "Zuletzt: dieses Gerät · 11:42"; empty for `Mark::ZERO`.
    fn who_line(&self, mark: Mark) -> String {
        if mark == Mark::ZERO {
            return String::new();
        }

        let who = self.who(mark);
        let offset = self.now().offset().seconds();
        let when = self.when_stamp(stamp_at(mark.secs(), offset));

        fill(self.text(LAST_KEY), &[&who, &when])
    }

    /// This device, a named one, or an unnamed one.
    fn who(&self, mark: Mark) -> String {
        let device = mark.device();
        if device == self.device() {
            return self.text(THIS_KEY).to_string();
        }

        let name = self.name_of(device);
        if name.is_empty() {
            return self.text(OTHER_KEY).to_string();
        }

        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::Clock;
    use crate::Language;
    use klappe_datenblatt::Stamp;

    #[derive(Debug)]
    struct Noon;

    impl Clock for Noon {
        fn now(&self) -> Stamp {
            stamp_at(1_780_000_000, 0)
        }
    }

    #[test]
    fn a_mark_never_made_has_no_line_and_no_values_have_no_mark() {
        let dir = tempfile::TempDir::new().unwrap();
        let session = Session::open(
            &dir.path().join("data"),
            &dir.path().join("out"),
            Box::new(Noon),
            Language::German,
        )
        .unwrap();

        assert_eq!(session.who_line(Mark::ZERO), "");
        assert_eq!(newest(&Values::new()), Mark::ZERO);
    }
}
