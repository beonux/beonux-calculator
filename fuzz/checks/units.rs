// SPDX-License-Identifier: MIT OR Apache-2.0
//! A number that is turned into another unit and back is the same number, and only units of one kind meet.

use beonux_calculator_core::{Signs, UNITS, turn, unit_named, work_out};

/// The check itself. It panics when something is wrong.
pub fn check(bytes: &[u8]) {
    let [from, to, typed @ ..] = bytes else { return };
    let (from, to) = (
        &UNITS[usize::from(*from) % UNITS.len()],
        &UNITS[usize::from(*to) % UNITS.len()],
    );
    let typed = String::from_utf8_lossy(typed);
    assert!(unit_named(&typed).is_none_or(|unit| unit.key == typed));
    let Ok(number) = work_out(&typed, Signs::PLAIN) else {
        return;
    };
    let there = turn(&number, from, to);
    assert_eq!(there.is_some(), from.kind == to.kind);
    if let Some(Ok(there)) = there {
        let back = turn(&there, to, from).expect("one kind");
        assert!(
            back.is_err() || back == Ok(number),
            "{typed} {} is lost in {}",
            from.key,
            to.key
        );
    }
}
