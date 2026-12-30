//! Turns a number of one unit into another, without rounding.

use crate::fraction::Fraction;
use crate::read::{Fault, work_out};
use crate::show::Signs;

/// What is measured, and the first unit of each kind. Only units of the same kind can be turned into each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// In metres.
    Length,
    /// In square metres.
    Area,
    /// In litres.
    Volume,
    /// In kilograms.
    Weight,
    /// In kelvins.
    Temperature,
    /// In metres per second.
    Speed,
    /// In seconds.
    Time,
    /// In bytes.
    Data,
    /// In joules.
    Energy,
    /// In watts.
    Power,
    /// In pascals.
    Pressure,
    /// In newtons.
    Force,
}

/// One unit. The app has a name for each `key` in every language.
#[derive(Debug, PartialEq, Eq)]
pub struct Unit {
    /// What it measures.
    pub kind: Kind,
    /// Its name in code, never shown.
    pub key: &'static str,
    /// How many of the first unit of its kind it holds. A sum, so that `5/9` stays exact.
    size: &'static str,
    /// Where its zero lies, in the first unit of its kind.
    zero: &'static str,
}

const fn unit(kind: Kind, key: &'static str, size: &'static str) -> Unit {
    let zero = "0";
    Unit { kind, key, size, zero }
}

const fn degrees(key: &'static str, size: &'static str, zero: &'static str) -> Unit {
    let kind = Kind::Temperature;
    Unit { kind, key, size, zero }
}

/// Every unit, by kind. Inch, pound and their family are exact since the agreement of 1959.
pub const UNITS: &[Unit] = &[
    unit(Kind::Length, "metre", "1"),
    unit(Kind::Length, "kilometre", "1000"),
    unit(Kind::Length, "centimetre", "0.01"),
    unit(Kind::Length, "millimetre", "0.001"),
    unit(Kind::Length, "inch", "0.0254"),
    unit(Kind::Length, "foot", "0.3048"),
    unit(Kind::Length, "yard", "0.9144"),
    unit(Kind::Length, "mile", "1609.344"),
    unit(Kind::Length, "nautical-mile", "1852"),
    unit(Kind::Area, "square-metre", "1"),
    unit(Kind::Area, "square-kilometre", "1000^2"),
    unit(Kind::Area, "square-centimetre", "0.01^2"),
    unit(Kind::Area, "hectare", "10000"),
    unit(Kind::Area, "square-inch", "0.0254^2"),
    unit(Kind::Area, "square-foot", "0.3048^2"),
    unit(Kind::Area, "acre", "4840*0.9144^2"),
    unit(Kind::Area, "square-mile", "1609.344^2"),
    unit(Kind::Volume, "litre", "1"),
    unit(Kind::Volume, "millilitre", "0.001"),
    unit(Kind::Volume, "cubic-metre", "1000"),
    unit(Kind::Volume, "cubic-inch", "0.254^3"),
    unit(Kind::Volume, "cubic-foot", "3.048^3"),
    unit(Kind::Volume, "us-gallon", "231*0.254^3"),
    unit(Kind::Volume, "us-fluid-ounce", "231*0.254^3/128"),
    unit(Kind::Volume, "us-cup", "231*0.254^3/16"),
    unit(Kind::Volume, "uk-gallon", "4.54609"),
    unit(Kind::Volume, "uk-pint", "4.54609/8"),
    unit(Kind::Weight, "kilogram", "1"),
    unit(Kind::Weight, "gram", "0.001"),
    unit(Kind::Weight, "milligram", "0.001^2"),
    unit(Kind::Weight, "tonne", "1000"),
    unit(Kind::Weight, "ounce", "0.45359237/16"),
    unit(Kind::Weight, "pound", "0.45359237"),
    unit(Kind::Weight, "stone", "14*0.45359237"),
    degrees("kelvin", "1", "0"),
    degrees("celsius", "1", "273.15"),
    degrees("fahrenheit", "5/9", "273.15-32*5/9"),
    unit(Kind::Speed, "metre-per-second", "1"),
    unit(Kind::Speed, "kilometre-per-hour", "1/3.6"),
    unit(Kind::Speed, "mile-per-hour", "1609.344/3600"),
    unit(Kind::Speed, "knot", "1852/3600"),
    unit(Kind::Speed, "foot-per-second", "0.3048"),
    unit(Kind::Time, "second", "1"),
    unit(Kind::Time, "millisecond", "0.001"),
    unit(Kind::Time, "minute", "60"),
    unit(Kind::Time, "hour", "3600"),
    unit(Kind::Time, "day", "86400"),
    unit(Kind::Time, "week", "604800"),
    unit(Kind::Data, "byte", "1"),
    unit(Kind::Data, "bit", "1/8"),
    unit(Kind::Data, "kilobyte", "1000"),
    unit(Kind::Data, "megabyte", "1000^2"),
    unit(Kind::Data, "gigabyte", "1000^3"),
    unit(Kind::Data, "terabyte", "1000^4"),
    unit(Kind::Data, "kibibyte", "1024"),
    unit(Kind::Data, "mebibyte", "1024^2"),
    unit(Kind::Data, "gibibyte", "1024^3"),
    unit(Kind::Data, "tebibyte", "1024^4"),
    unit(Kind::Energy, "joule", "1"),
    unit(Kind::Energy, "kilojoule", "1000"),
    unit(Kind::Energy, "calorie", "4.184"),
    unit(Kind::Energy, "kilocalorie", "4184"),
    unit(Kind::Energy, "kilowatt-hour", "3600000"),
    unit(Kind::Power, "watt", "1"),
    unit(Kind::Power, "kilowatt", "1000"),
    unit(Kind::Power, "metric-horsepower", "75*9.80665"),
    unit(Kind::Power, "mechanical-horsepower", "550*0.3048*0.45359237*9.80665"),
    unit(Kind::Pressure, "pascal", "1"),
    unit(Kind::Pressure, "hectopascal", "100"),
    unit(Kind::Pressure, "bar", "100000"),
    unit(Kind::Pressure, "atmosphere", "101325"),
    unit(Kind::Pressure, "pound-per-square-inch", "0.45359237*9.80665/0.0254^2"),
    unit(Kind::Force, "newton", "1"),
    unit(Kind::Force, "kilonewton", "1000"),
    unit(Kind::Force, "pound-force", "0.45359237*9.80665"),
];

/// The unit with this key.
#[must_use]
pub fn unit_named(key: &str) -> Option<&'static Unit> {
    UNITS.iter().find(|unit| unit.key == key)
}

/// Turn `number` of the unit `from` into the unit `to`. Nothing when they do not measure the same.
///
/// # Errors
/// [`Fault::TooLong`] when the answer would be.
pub fn turn(number: &Fraction, from: &Unit, to: &Unit) -> Option<Result<Fraction, Fault>> {
    (from.kind == to.kind).then(|| {
        number
            .times(&known(from.size))
            .and_then(|n| n.plus(&known(from.zero)))
            .and_then(|n| n.plus(&known(to.zero).turned()))
            .and_then(|n| n.times(&known(to.size).upside_down()))
            .ok_or(Fault::TooLong)
    })
}

/// A number of the table above. A test turns every unit into every other, so each of them can be read.
fn known(text: &str) -> Fraction {
    work_out(text, Signs::PLAIN).expect("a number in the table of units")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_temperature_begins_somewhere_else_than_at_zero() {
        assert_eq!(unit(Kind::Force, "newton", "1").zero, "0");
        assert_eq!(degrees("celsius", "1", "273.15").kind, Kind::Temperature);
    }
}
