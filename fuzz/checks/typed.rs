// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whatever is typed has one answer or one reason, and the answer means the same when it is typed again.

use beonux_calculator_core::{Fault, Signs, show, work_out};

/// The signs that mean something. Random bytes seldom spell a sum, so each byte picks one of these too.
const SIGNS: [char; 32] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '1', '2', '.', ',', '+', '-', '−', '*', '×', '·', '/', '÷',
    ':', '(', ')', '(', '√', '%', '²', '^', ' ',
];

/// English, German and French.
const LANGUAGES: [Signs; 3] = [
    Signs { point: '.', gap: ',' },
    Signs { point: ',', gap: '.' },
    Signs {
        point: ',',
        gap: '\u{202f}',
    },
];

fn one(typed: &str, signs: Signs) {
    let Ok(number) = work_out(typed, signs) else { return };
    if typed.len() < 3_000 {
        let again = work_out(&format!("({typed})"), signs);
        assert!(
            again == Ok(number.clone()) || again == Err(Fault::TooLong),
            "brackets around all change nothing"
        );
    }
    for digits in [1, 15] {
        let (text, rounded) = show(&number, digits, signs);
        assert!(
            !text.is_empty() && (number.is_exact() || rounded),
            "{typed}: {text} hides that it was rounded"
        );
        // A number with a power is for the eye only: its small digits cannot be typed.
        if !rounded && !text.contains('×') {
            assert_eq!(work_out(&text, signs), Ok(number.clone()), "{typed} shows {text}");
        }
    }
}

/// The check itself. It panics when something is wrong.
pub fn check(bytes: &[u8]) {
    if let Ok(typed) = std::str::from_utf8(bytes) {
        for signs in LANGUAGES {
            one(typed, signs);
        }
    }
    let typed: String = bytes.iter().map(|byte| SIGNS[usize::from(byte % 32)]).collect();
    for signs in LANGUAGES {
        one(&typed, signs);
    }
}
