//! What a person types, and what they get.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_calculator_core::{Fault, Fraction, Signs, show};

const ENGLISH: Signs = Signs { point: '.', gap: ',' };
const FRENCH: Signs = Signs {
    point: ',',
    gap: '\u{202f}',
};

const GERMAN: Signs = Signs { point: ',', gap: '.' };

fn work_out(typed: &str) -> Result<Fraction, Fault> {
    beonux_calculator_core::work_out(typed, ENGLISH)
}

fn said(typed: &str) -> String {
    let (text, rounded) = show(
        &work_out(typed).unwrap_or_else(|why| panic!("{typed}: {why:?}")),
        15,
        ENGLISH,
    );
    format!("{}{text}", if rounded { "≈ " } else { "" })
}

#[test]
fn everyday_sums_have_the_answer_from_school() {
    for (typed, answer) in [
        ("0.1+0.2", "0.3"),
        ("1/3*3", "1"),
        ("1 / 3", "≈ 0.333333333333333"),
        ("2/3", "≈ 0.666666666666667"),
        ("2+3×4", "14"),
        ("(2+3)×4", "20"),
        ("2(3+4)", "14"),
        ("10−2−3", "5"),
        ("100÷5÷2", "10"),
        ("−3²", "−9"),
        ("(−3)²", "9"),
        ("2^3^2", "512"),
        ("2^-2", "0.25"),
        ("--5", "5"),
        ("5-+3", "2"),
        ("1000000", "1,000,000"),
        ("1234.5", "1,234.5"),
        ("0-0", "0"),
        ("1,000+1", "1,001"),
        (".5", "0.5"),
        ("(1+2", "3"),
        ("2:4", "0.5"),
        ("3·4", "12"),
        ("1.50*2", "3"),
        ("99999999999999.96", "≈ 100,000,000,000,000"),
    ] {
        assert_eq!(said(typed), answer, "{typed}");
    }
}

#[test]
fn a_percentage_is_one_of_what_stands_before_it() {
    for (typed, answer) in [
        ("200+10%", "220"),
        ("200-10%", "180"),
        ("200×10%", "20"),
        ("10%", "0.1"),
        ("50%%", "0.005"),
        ("5+2×10%", "5.2"),
        ("80+-25%", "60"),
    ] {
        assert_eq!(said(typed), answer, "{typed}");
    }
}

#[test]
fn a_root_is_exact_when_it_ends() {
    for (typed, answer) in [
        ("√9", "3"),
        ("√0.25", "0.5"),
        ("√(4/9)*3", "2"),
        ("2√9", "6"),
        ("√2", "≈ 1.4142135623731"),
        ("√0", "0"),
        ("√√16", "2"),
    ] {
        assert_eq!(said(typed), answer, "{typed}");
    }
    assert!(!work_out("√2").expect("a number").is_exact());
    assert_eq!(said("√2-√2"), "≈ 0");
}

#[test]
fn long_and_tiny_answers_stay_readable() {
    let forty = "1234567890123456789012345678901234567890";
    assert_eq!(
        said(&format!("{forty}+1")).replace(',', ""),
        "1234567890123456789012345678901234567891"
    );
    assert_eq!(said("10^50"), "1 × 10⁵⁰");
    assert_eq!(said("1.5/10^12"), "1.5 × 10⁻¹²");
    assert_eq!(said("1/10^7"), "0.0000001");
    assert_eq!(said("2^200"), "≈ 1.60693804425899 × 10⁶⁰");
}

#[test]
fn french_numbers_have_a_comma_and_narrow_spaces() {
    let number = beonux_calculator_core::work_out("1234567,25", FRENCH).expect("a number");
    assert_eq!(show(&number, 15, FRENCH).0, "1\u{202f}234\u{202f}567,25");
    assert_eq!(show(&number, 0, FRENCH).0, "1 × 10⁶");
}

/// The same sign means a thousand times as much in one language as in another.
#[test]
fn a_number_is_read_as_its_language_writes_it() {
    let read = |typed, signs| {
        let number = beonux_calculator_core::work_out(typed, signs)?;
        Ok(show(&number, 15, Signs { point: '.', gap: '_' }).0.replace('_', ""))
    };
    for (typed, signs, number) in [
        ("1,000", ENGLISH, "1000"),
        ("1,234,567.5", ENGLISH, "1234567.5"),
        ("1.234.567,5", GERMAN, "1234567.5"),
        ("3,500", GERMAN, "3.5"),
        ("3,5", FRENCH, "3.5"),
        ("3.5", FRENCH, "3.5"),
        ("1 234 567,5", FRENCH, "1234567.5"),
        ("1\u{202f}234 + 1", FRENCH, "1235"),
        ("12 + 3 * 100", FRENCH, "312"),
    ] {
        assert_eq!(read(typed, signs), Ok(number.to_owned()), "{typed}");
    }
    for (typed, signs, fault) in [
        ("3,5", ENGLISH, Fault::Strange(',')),
        ("3.5", GERMAN, Fault::Strange('.')),
        ("1234,567", ENGLISH, Fault::Strange(',')),
        ("1,23,456", ENGLISH, Fault::Strange(',')),
        ("1,234,56", ENGLISH, Fault::Strange(',')),
        ("1,2345", ENGLISH, Fault::Strange(',')),
        (",123", ENGLISH, Fault::Strange(',')),
        ("1.5,000", ENGLISH, Fault::Strange(',')),
        ("1 23", FRENCH, Fault::Strange('2')),
    ] {
        assert_eq!(read(typed, signs), Err(fault), "{typed}");
    }
}

#[test]
fn what_has_no_answer_says_why() {
    for (typed, fault) in [
        ("", Fault::Unfinished),
        ("2+", Fault::Unfinished),
        ("(", Fault::Unfinished),
        ("()", Fault::Unfinished),
        (".", Fault::Unfinished),
        ("√", Fault::Unfinished),
        ("(1 2)", Fault::Unfinished),
        ("1/0", Fault::ByZero),
        ("0^-1", Fault::ByZero),
        ("1÷(2-2)", Fault::ByZero),
        ("√-4", Fault::RootBelowZero),
        ("2^0.5", Fault::PartPower),
        ("9^9^9^9", Fault::TooLong),
        ("2^99999999999", Fault::PartPower),
        ("(2^9999*2^9990)²", Fault::TooLong),
        ("2^9999*2^9990+(2^9999)%", Fault::TooLong),
        ("1.2.3", Fault::Strange('.')),
        ("2 apples", Fault::Strange('a')),
        ("x", Fault::Strange('x')),
        ("1)", Fault::Strange(')')),
    ] {
        assert_eq!(work_out(typed), Err(fault), "{typed}");
    }
}

#[test]
fn a_hostile_input_ends_at_once() {
    for typed in [
        "(".repeat(3_000),
        "√".repeat(1_000),
        "2^".repeat(1_900),
        "9".repeat(5_000),
        "-".repeat(3_900),
    ] {
        assert!(work_out(&typed).is_err());
    }
    let long = "9".repeat(3_900);
    assert_eq!(said(&format!("{}-{}", &long[..1_900], &long[..1_900])), "0");
    assert!(work_out(&format!("{long}*1")).is_ok());
    assert_eq!(work_out("9^999*".repeat(60).trim_end_matches('*')), Err(Fault::TooLong));
}

/// Long fractions in lowest terms are the hardest work. Dividing one bit at a time took two to seven seconds for each
/// of these on a fast laptop, and the window stood still. The limit is wide, for a slow machine without optimisation.
#[test]
fn the_longest_numbers_have_an_answer_before_anybody_waits() {
    for typed in [
        "2^9999/3^9999",
        "√(2^9999)",
        ".7^8^4(0.7^4^4-77)",
        "9^999/7^999+1/3^999+1/11^999",
    ] {
        let start = std::time::Instant::now();
        assert!(!said(typed).is_empty());
        assert!(
            start.elapsed().as_millis() < 1_000,
            "{typed} took {:?}",
            start.elapsed()
        );
    }
}

/// Found by the fuzzer: with one digit, 0.04 crashed. Beside it, 9.99999999999996 was shown as about 10.
#[test]
fn a_number_is_rounded_only_when_it_has_too_many_digits() {
    let shown = |typed, digits| show(&work_out(typed).unwrap(), digits, ENGLISH);
    for (typed, digits, answer, rounded) in [
        ("0.04", 1, "0.04", false),
        ("9.99999999999996", 15, "9.99999999999996", false),
        ("0.999999999999996", 15, "0.999999999999996", false),
        ("9.4", 1, "9", true),
        ("9.6", 1, "1 × 10¹", true),
        ("0.96", 1, "1", true),
        ("9.999999999999996", 15, "10", true),
    ] {
        assert_eq!(
            shown(typed, digits),
            (answer.to_owned(), rounded),
            "{typed} with {digits}"
        );
    }
}
