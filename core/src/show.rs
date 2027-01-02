//! Writes an answer as a person expects to read it.

use crate::fraction::Fraction;
use crate::whole::Whole;

/// Whole answers are written out to this length, others are rounded sooner.
const WHOLE_DIGITS: usize = 40;

/// How numbers look in a language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signs {
    /// Between the whole part and the rest.
    pub point: char,
    /// Between each three digits of the whole part.
    pub gap: char,
}

impl Signs {
    /// A point and narrow spaces, for numbers that belong to no language.
    pub const PLAIN: Self = Self {
        point: '.',
        gap: '\u{202f}',
    };

    /// How a locale such as `de_CH.UTF-8` writes numbers. One that is not known gets a point and commas.
    #[must_use]
    pub fn of(locale: &str) -> Self {
        let name = locale.split(['.', '@']).next().unwrap_or_default();
        let (point, gap) = match (name, name.split('_').next().unwrap_or_default()) {
            ("de_CH" | "it_CH" | "de_LI", _) => ('.', '’'),
            ("es_MX" | "es_US", _) => ('.', ','),
            ("de_AT", _) => (',', '\u{a0}'),
            (_, "de" | "nl" | "it" | "es" | "pt" | "da" | "tr" | "el" | "id" | "ro" | "hr" | "sl" | "vi") => (',', '.'),
            (
                _,
                "fr" | "ru" | "uk" | "pl" | "cs" | "sk" | "sv" | "nb" | "nn" | "fi" | "hu" | "bg" | "et" | "lt" | "lv",
            ) => (',', '\u{202f}'),
            _ => ('.', ','),
        };
        Self { point, gap }
    }
}

/// Write `number` with at most `digits` digits that count. The second value is true when it was rounded.
#[must_use]
pub fn show(number: &Fraction, digits: usize, signs: Signs) -> (String, bool) {
    if number.is_zero() {
        return ("0".to_owned(), !number.exact);
    }
    let digits = digits.max(1);
    let whole = number.top.split(&number.bottom).0;
    if number.bottom == Whole::from(1) && whole.digits().len() <= WHOLE_DIGITS {
        return (signed(number, &grouped(&whole.digits(), signs.gap)), !number.exact);
    }
    let (written, power, rounded) = rounded(number, digits);
    let kept = written.trim_end_matches('0');
    let text = if power >= digits as i64 || power < -7 {
        scientific(kept, power, signs.point)
    } else {
        plain(kept, power, signs)
    };
    (signed(number, &text), rounded || !number.exact)
}

fn signed(number: &Fraction, text: &str) -> String {
    let sign = if number.below_zero { "−" } else { "" };
    format!("{sign}{text}")
}

/// Its first digits, the power of ten of the very first one, and whether something was cut off.
fn rounded(number: &Fraction, digits: usize) -> (String, i64, bool) {
    let power = power_of_ten(number);
    let (mut kept, rest, bottom) = shifted(number, digits as i64 - 1 - power);
    if rest.plus(&rest) >= bottom {
        kept = kept.plus(&Whole::from(1));
    }
    let text = kept.digits();
    // 9.96 with two digits is 10: one place more.
    let power = power + i64::from(text.len() > digits);
    (text, power, !rest.is_zero())
}

/// The place of its first digit: 0 for 1 to 9, 1 for 10 to 99, -1 for a tenth.
fn power_of_ten(number: &Fraction) -> i64 {
    // The lengths tell it, or one more than it.
    let power = number.top.digits().len() as i64 - number.bottom.digits().len() as i64;
    let is_smaller = shifted(number, -power).0.is_zero();
    power - i64::from(is_smaller)
}

/// The whole part of a number times a power of ten, what is left, and by what that is divided.
fn shifted(number: &Fraction, places: i64) -> (Whole, Whole, Whole) {
    let ten = Whole::from(10).to_the(places.unsigned_abs() as u32);
    let (top, bottom) = if places >= 0 {
        (number.top.times(&ten), number.bottom.clone())
    } else {
        (number.top.clone(), number.bottom.times(&ten))
    };
    let (kept, rest) = top.split(&bottom);
    (kept, rest, bottom)
}

fn plain(kept: &str, power: i64, signs: Signs) -> String {
    let Ok(power) = usize::try_from(power) else {
        let zeros = "0".repeat(power.unsigned_abs() as usize - 1);
        return format!("0{}{zeros}{kept}", signs.point);
    };
    let kept = format!("{kept:0<length$}", length = power + 1);
    let (whole, rest) = kept.split_at(power + 1);
    let whole = grouped(whole, signs.gap);
    if rest.is_empty() {
        whole
    } else {
        format!("{whole}{}{rest}", signs.point)
    }
}

fn scientific(kept: &str, power: i64, point: char) -> String {
    let (first, rest) = kept.split_at(1);
    let rest = if rest.is_empty() {
        String::new()
    } else {
        format!("{point}{rest}")
    };
    let power: String = power.to_string().chars().map(raised).collect();
    format!("{first}{rest} × 10{power}")
}

fn raised(sign: char) -> char {
    match sign.to_digit(10) {
        Some(digit) => ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][digit as usize],
        None => '⁻',
    }
}

fn grouped(digits: &str, gap: char) -> String {
    let mut out = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place) % 3 == 0 {
            out.push(gap);
        }
        out.push(digit);
    }
    out
}
