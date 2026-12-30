// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every input that the fuzzer kept, and every one that once found a fault, without a fuzzer.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

#[path = "../../fuzz/checks/typed.rs"]
mod typed;
#[path = "../../fuzz/checks/units.rs"]
mod units;

fn replay(name: &str, check: fn(&[u8])) {
    let folder = format!("{}/../fuzz/corpus/{name}", env!("CARGO_MANIFEST_DIR"));
    let mut count = 0;
    for file in std::fs::read_dir(&folder).expect(&folder) {
        check(&std::fs::read(file.unwrap().path()).unwrap());
        count += 1;
    }
    assert!(count > 9, "{folder} holds only {count} inputs");
}

#[test]
fn whatever_is_typed_has_one_answer_or_one_reason() {
    replay("typed", typed::check);
}

#[test]
fn a_unit_there_and_back_loses_nothing() {
    replay("units", units::check);
}
