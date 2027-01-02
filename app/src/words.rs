// SPDX-License-Identifier: GPL-3.0-or-later
//! What the app says, in the language of the person.

use std::sync::LazyLock;

use beonux_calculator_core::{Fault, Kind, Signs};
use beonux_texts::Language;

const FRENCH: &str = include_str!("../languages/fr.txt");

/// A text of the app in the language of the person.
pub fn say(text: &str) -> String {
    static LANGUAGE: LazyLock<Language> = LazyLock::new(|| Language::chosen(FRENCH));
    LANGUAGE.say(text)
}

/// How the person's region writes numbers.
pub fn signs() -> Signs {
    let chosen = ["LC_ALL", "LC_NUMERIC", "LANG"].map(|name| std::env::var(name).unwrap_or_default());
    Signs::of(
        chosen
            .iter()
            .find(|locale| !locale.is_empty())
            .map_or("", String::as_str),
    )
}

/// Why there is no answer, for a person.
pub fn reason(fault: Fault) -> String {
    match fault {
        Fault::Unfinished => say("Something is still missing."),
        Fault::Strange(sign) => say(&format!("“{sign}” does not fit here.")),
        Fault::ByZero => say("Nothing can be divided by zero."),
        Fault::RootBelowZero => say("A number below zero has no square root."),
        Fault::PartPower => say("The power has to be a whole number."),
        Fault::TooLong => say("The answer is too long to show."),
    }
}

/// Everything that is measured, in the order of the list.
pub const KINDS: [(Kind, &str); 12] = [
    (Kind::Length, "Length"),
    (Kind::Weight, "Weight"),
    (Kind::Temperature, "Temperature"),
    (Kind::Volume, "Volume"),
    (Kind::Area, "Area"),
    (Kind::Speed, "Speed"),
    (Kind::Time, "Time"),
    (Kind::Data, "Data"),
    (Kind::Energy, "Energy"),
    (Kind::Power, "Power"),
    (Kind::Pressure, "Pressure"),
    (Kind::Force, "Force"),
];

/// The English name of a unit, made from its key: `us-gallon` is `US gallon`.
pub fn unit(key: &str) -> String {
    let words = key.replace('-', " ");
    for (country, name) in [("us ", "US "), ("uk ", "UK ")] {
        if let Some(rest) = words.strip_prefix(country) {
            return format!("{name}{rest}");
        }
    }
    let (first, rest) = words.split_at(1);
    first.to_uppercase() + rest
}

#[cfg(test)]
mod tests {
    use super::*;
    use beonux_calculator_core::UNITS;

    /// Every text that the app says, as it stands in the code.
    fn texts() -> Vec<String> {
        let code = [
            include_str!("keys.rs"),
            include_str!("lib.rs"),
            include_str!("past.rs"),
            include_str!("units.rs"),
            include_str!("window.rs"),
        ];
        let said = |code: &str| -> Vec<String> {
            let pieces = code.split("say(\"").skip(1);
            pieces
                .map(|piece| piece.split('"').next().unwrap().to_owned())
                .collect()
        };
        code.into_iter().flat_map(said).collect()
    }

    #[test]
    fn every_text_has_a_french_one() {
        let french = Language::new("fr", FRENCH);
        let line = |text: &str| {
            let known = FRENCH.lines().any(|line| line.starts_with(&format!("{text} = ")));
            assert!(known, "no French for {text}");
        };
        let texts = texts();
        assert!(texts.len() > 8, "{texts:?}");
        texts.iter().for_each(|text| line(text));
        KINDS.iter().for_each(|(_, name)| line(name));
        crate::keys::NAMES.iter().for_each(|(_, name)| line(name));
        UNITS.iter().for_each(|one| line(&unit(one.key)));
        assert_eq!(
            french.say("“a” does not fit here."),
            "«\u{a0}a\u{a0}» n’a pas sa place ici."
        );
        let entry = include_str!("../../share/org.beonux.Calculator.desktop");
        assert!(entry.contains(&format!("\nName[fr]={}\n", french.say("Calculator"))));
    }

    #[test]
    fn every_kind_of_unit_is_in_the_list() {
        for one in UNITS {
            assert!(KINDS.iter().any(|(kind, _)| *kind == one.kind), "{}", one.key);
        }
        assert_eq!(unit("us-fluid-ounce"), "US fluid ounce");
        assert_eq!(unit("uk-pint"), "UK pint");
        assert_eq!(unit("kilometre-per-hour"), "Kilometre per hour");
    }

    #[test]
    fn every_reason_is_a_sentence() {
        for fault in [
            Fault::Unfinished,
            Fault::Strange('a'),
            Fault::ByZero,
            Fault::RootBelowZero,
            Fault::PartPower,
            Fault::TooLong,
        ] {
            assert!(reason(fault).ends_with('.'));
        }
    }
}
