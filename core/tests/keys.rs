//! What each key does to a sum.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_calculator_core::{Answer, Fault, Signs, Typed, unit_named};

const ENGLISH: Signs = Signs { point: '.', gap: ',' };

/// Type these signs one after the other. `=` ends the sum, `<` takes back, `~` is the key for the other side of zero.
fn pressed(keys: &str) -> Typed {
    let mut typed = Typed::new(ENGLISH);
    for key in keys.chars() {
        match key {
            '=' => typed.finish(),
            '<' => typed.take_back(),
            '~' => typed.other_side(),
            sign => typed.add(&sign.to_string()),
        }
    }
    typed
}

fn answer(typed: &Typed) -> String {
    let Answer { text, rounded } = typed.answer(None).unwrap();
    format!("{}{text}", if rounded { "≈ " } else { "" })
}

#[test]
fn the_keys_of_the_keyboard_look_as_in_a_book() {
    let typed = pressed("8*3/4-1");
    assert_eq!((typed.text().as_str(), typed.place()), ("8×3÷4−1", 7));
    assert_eq!(answer(&typed), "5");
}

#[test]
fn an_answer_goes_on_or_makes_room_for_a_new_sum() {
    for (keys, text, number) in [
        ("2+3=×4", "5×4", "20"),
        ("2+3=7", "7", "7"),
        ("2+3=(", "(", ""),
        ("1000×2=+1", "2,000+1", "2,001"),
        ("1/3=*3", "(1÷3)×3", "1"),
        ("2-5=^2", "(2−5)^2", "9"),
        ("10^50=*2", "(10^50)×2", "2 × 10⁵⁰"),
        // A bracket at the end may stay open, and closes before the next sign.
        ("1-(5=*3", "(1−(5))×3", "−12"),
        ("1+√(2=*2", "(1+√(2))×2", "4.82842712474619"),
        ("1-(2+(4=*3", "(1−(2+(4)))×3", "−15"),
        ("5=<", "", ""),
        ("5=~", "−5", "−5"),
    ] {
        let typed = pressed(keys);
        assert_eq!(typed.text(), text, "{keys}");
        assert_eq!(typed.answer(None).map_or(String::new(), |a| a.text), number, "{keys}");
    }
}

#[test]
fn the_other_side_of_zero_is_one_key_away_and_back() {
    for (keys, text) in [
        ("5~", "−5"),
        ("5~~", "5"),
        ("7-5~", "7−−5"),
        ("7-5~~", "7−5"),
        ("7-5", "7−5"),
        ("(1.5~", "(−1.5"),
        ("(1.5~~", "(1.5"),
        ("~", "−"),
        ("~~", ""),
    ] {
        assert_eq!(pressed(keys).text(), text, "{keys}");
    }
}

#[test]
fn a_sign_goes_where_the_person_is() {
    let mut typed = Typed::new(ENGLISH);
    typed.set("12", 1);
    typed.add("0\n");
    assert_eq!((typed.text().as_str(), typed.place()), ("102", 2));
    typed.add("\n");
    typed.take_back();
    assert_eq!((typed.text().as_str(), typed.place()), ("12", 1));
    typed.set("12", 0);
    typed.take_back();
    assert_eq!(typed.text(), "12");
    typed.clear();
    assert_eq!((typed.text().as_str(), typed.place()), ("", 0));
}

#[test]
fn a_look_around_does_not_begin_a_new_sum() {
    let mut typed = pressed("2+3=");
    typed.set("2+3", 1);
    typed.add("9");
    assert_eq!(typed.text(), "9", "still the answer that was finished");
    let mut typed = pressed("2+3=");
    typed.set("2+4", 3);
    typed.add("0");
    assert_eq!(typed.text(), "2+40", "the person has gone on with the sum");
}

#[test]
fn an_answer_can_be_in_another_unit() {
    let units = |from, to| Some((unit_named(from).unwrap(), unit_named(to).unwrap()));
    let typed = pressed("10+2.5");
    assert_eq!(typed.answer(units("inch", "centimetre")).unwrap().text, "31.75");
    assert_eq!(typed.answer(units("inch", "hour")).unwrap().text, "12.5");
    let long = pressed("2^9999*2^9990");
    assert_eq!(long.answer(units("terabyte", "bit")), Err(Fault::TooLong));
    assert_eq!(pressed("2+").answer(None), Err(Fault::Unfinished));
}

#[test]
fn each_language_has_its_signs() {
    for (locale, point, gap) in [
        ("en_GB.UTF-8", '.', ','),
        ("C", '.', ','),
        ("", '.', ','),
        ("fr_FR.UTF-8", ',', '\u{202f}'),
        ("de_DE@euro", ',', '.'),
        ("de_AT", ',', '\u{a0}'),
        ("de_CH.UTF-8", '.', '’'),
        ("es_ES", ',', '.'),
        ("es_MX", '.', ','),
    ] {
        assert_eq!(Signs::of(locale), Signs { point, gap }, "{locale}");
    }
}
