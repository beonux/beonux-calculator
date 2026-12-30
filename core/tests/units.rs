//! Units, against values from their definitions.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_calculator_core::{Fault, Signs, UNITS, show, turn, unit_named, work_out};

fn turned(number: &str, from: &str, to: &str) -> String {
    let (from, to) = (unit_named(from).expect(from), unit_named(to).expect(to));
    let answer = turn(&work_out(number, Signs::PLAIN).unwrap(), from, to)
        .expect("one kind")
        .expect("short");
    let (text, rounded) = show(&answer, 12, Signs { point: '.', gap: ',' });
    format!("{}{text}", if rounded { "≈ " } else { "" })
}

#[test]
fn a_unit_becomes_another_by_its_definition() {
    for (number, from, to, answer) in [
        ("12.5", "inch", "centimetre", "31.75"),
        ("1", "mile", "kilometre", "1.609344"),
        ("1", "nautical-mile", "metre", "1,852"),
        ("1", "acre", "square-metre", "4,046.8564224"),
        ("1", "us-gallon", "litre", "3.785411784"),
        ("1", "us-gallon", "us-cup", "16"),
        ("1", "uk-gallon", "uk-pint", "8"),
        ("1", "stone", "kilogram", "6.35029318"),
        ("100", "kilometre-per-hour", "mile-per-hour", "≈ 62.1371192237"),
        ("1", "week", "hour", "168"),
        ("1", "gibibyte", "megabyte", "1,073.741824"),
        ("1", "byte", "bit", "8"),
        ("1", "kilowatt-hour", "kilojoule", "3,600"),
        ("1", "mechanical-horsepower", "watt", "≈ 745.699871582"),
        ("1", "pound-per-square-inch", "pascal", "≈ 6,894.75729317"),
        ("1", "atmosphere", "hectopascal", "1,013.25"),
        ("1", "pound-force", "newton", "≈ 4.44822161526"),
    ] {
        assert_eq!(turned(number, from, to), answer, "{number} {from} in {to}");
    }
}

#[test]
fn a_temperature_keeps_the_place_of_its_zero() {
    for (number, from, to, answer) in [
        ("100", "celsius", "fahrenheit", "212"),
        ("-40", "fahrenheit", "celsius", "−40"),
        ("0", "kelvin", "celsius", "−273.15"),
        ("98.6", "fahrenheit", "celsius", "37"),
    ] {
        assert_eq!(turned(number, from, to), answer, "{number} {from} in {to}");
    }
}

#[test]
fn every_unit_comes_back_unchanged_from_every_other_of_its_kind() {
    let number = work_out("-12.34", Signs::PLAIN).unwrap();
    for (place, from) in UNITS.iter().enumerate() {
        assert!(
            UNITS[..place].iter().all(|other| other.key != from.key),
            "{} occurs twice",
            from.key
        );
        for to in UNITS {
            let there = turn(&number, from, to);
            assert_eq!(there.is_some(), from.kind == to.kind);
            if let Some(there) = there {
                assert_eq!(
                    turn(&there.unwrap(), to, from).unwrap().unwrap(),
                    number,
                    "{} and {}",
                    from.key,
                    to.key
                );
            }
        }
    }
}

#[test]
fn an_unknown_unit_or_a_number_that_is_too_long_has_no_answer() {
    assert_eq!(unit_named("cubit"), None);
    let long = work_out("2^9999*2^9990", Signs::PLAIN).unwrap();
    let (from, to) = (unit_named("terabyte").unwrap(), unit_named("bit").unwrap());
    assert_eq!(turn(&long, from, to), Some(Err(Fault::TooLong)));
}
