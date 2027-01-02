//! Works out what a person types into a calculator.
//!
//! A number is kept as a fraction of two whole numbers of any length, so `0.1 + 0.2` is `0.3` and
//! `1 ÷ 3 × 3` is `1`. Only a root that never ends is rounded, after 40 digits, and the answer says so.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod fraction;
mod read;
mod show;
mod typed;
mod units;
mod whole;

pub use fraction::Fraction;
pub use read::{Fault, work_out};
pub use show::{Signs, show};
pub use typed::{Answer, Typed};
pub use units::{Kind, UNITS, Unit, turn, unit_named};
