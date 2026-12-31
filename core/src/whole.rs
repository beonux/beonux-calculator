//! Whole numbers from zero up, as long as they need to be.

use std::cmp::Ordering;

/// The parts of a number, the smallest first, each worth 2³² times the one before. No zero at the end.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Whole(Vec<u32>);

impl Whole {
    pub fn from(number: u32) -> Self {
        Self::trimmed(vec![number])
    }

    fn trimmed(mut parts: Vec<u32>) -> Self {
        while parts.last() == Some(&0) {
            parts.pop();
        }
        Self(parts)
    }

    fn from_the_highest(parts: impl Iterator<Item = u32>) -> Self {
        let mut parts: Vec<_> = parts.collect();
        parts.reverse();
        Self::trimmed(parts)
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// How many binary digits it has.
    pub fn bits(&self) -> usize {
        let top = self.0.last().map_or(0, |part| 32 - part.leading_zeros());
        (self.0.len().max(1) - 1) * 32 + top as usize
    }

    pub fn plus(&self, other: &Self) -> Self {
        let mut out = Vec::with_capacity(self.0.len().max(other.0.len()) + 1);
        let mut over = 0;
        for place in 0..self.0.len().max(other.0.len()) {
            let part = |of: &Self| u64::from(of.0.get(place).copied().unwrap_or(0));
            let sum = part(self) + part(other) + over;
            out.push(sum as u32);
            over = sum >> 32;
        }
        out.push(over as u32);
        Self::trimmed(out)
    }

    /// `self` less `other`, which is not larger.
    pub fn minus(&self, other: &Self) -> Self {
        let mut out = Vec::with_capacity(self.0.len());
        let mut owed = 0;
        for (place, part) in self.0.iter().enumerate() {
            let less = i64::from(other.0.get(place).copied().unwrap_or(0)) + owed;
            let rest = i64::from(*part) - less;
            owed = i64::from(rest < 0);
            out.push(rest as u32);
        }
        Self::trimmed(out)
    }

    pub fn times(&self, other: &Self) -> Self {
        let mut out = vec![0_u32; self.0.len() + other.0.len()];
        for (low, a) in self.0.iter().enumerate() {
            let mut over = 0;
            for (high, b) in other.0.iter().enumerate() {
                let sum = u64::from(*a) * u64::from(*b) + u64::from(out[low + high]) + over;
                out[low + high] = sum as u32;
                over = sum >> 32;
            }
            out[low + other.0.len()] = over as u32;
        }
        Self::trimmed(out)
    }

    /// How often `by`, which is not zero, fits into `self`, and what is left.
    ///
    /// Division as on paper, with parts for digits (Knuth, The Art of Computer Programming, 4.3.1, algorithm D).
    pub fn split(&self, by: &Self) -> (Self, Self) {
        if self < by {
            return (Self::default(), self.clone());
        }
        // Both grow by the same factor, until `by` fills its highest part. Then a guess is almost always right.
        let shift = by.0.last().map_or(0, |part| part.leading_zeros());
        let (by, mut rest) = (by.raised(shift).0, self.raised(shift).0);
        rest.resize(self.0.len() + 1, 0);
        let places = (0..rest.len() - by.len()).rev();
        let often = Self::from_the_highest(places.map(|place| divide(&mut rest[place..], &by)));
        (often, Self::trimmed(rest).lowered(shift))
    }

    /// Times two, as often as `shift` says, which is less than 32.
    fn raised(&self, shift: u32) -> Self {
        let mut over = 0;
        let mut out: Vec<_> = self
            .0
            .iter()
            .map(|part| {
                let next = u64::from(*part) << shift | over;
                over = next >> 32;
                next as u32
            })
            .collect();
        out.push(over as u32);
        Self::trimmed(out)
    }

    /// Half of it, as often as `shift` says, which is less than 32.
    fn lowered(&self, shift: u32) -> Self {
        let above = self.0.iter().skip(1).chain([&0]);
        let both = self.0.iter().zip(above);
        Self::trimmed(
            both.map(|(part, above)| ((u64::from(*above) << 32 | u64::from(*part)) >> shift) as u32)
                .collect(),
        )
    }

    /// The largest number that divides both.
    pub fn shared(&self, other: &Self) -> Self {
        let (mut a, mut b) = (self.clone(), other.clone());
        while !b.is_zero() {
            let rest = a.split(&b).1;
            a = b;
            b = rest;
        }
        a
    }

    pub fn to_the(&self, power: u32) -> Self {
        let mut out = Self::from(1);
        for place in (0..32 - power.leading_zeros()).rev() {
            out = out.times(&out);
            if (power >> place) & 1 == 1 {
                out = out.times(self);
            }
        }
        out
    }

    /// The largest number whose square is not larger than `self`. Newton's way: from above, each step has twice the
    /// right digits of the one before.
    pub fn root(&self) -> Self {
        if self.is_zero() {
            return Self::default();
        }
        let mut root = Self::from(2).to_the(self.bits().div_ceil(2) as u32);
        loop {
            let next = root.plus(&self.split(&root).0).lowered(1);
            if next >= root {
                return root;
            }
            root = next;
        }
    }

    /// Its decimal digits.
    pub fn digits(&self) -> String {
        let billion = Self::from(1_000_000_000);
        let (mut rest, mut groups) = (self.clone(), Vec::new());
        while !rest.is_zero() {
            let (more, group) = rest.split(&billion);
            groups.push(group.0.first().copied().unwrap_or(0));
            rest = more;
        }
        let mut out = groups.pop().unwrap_or(0).to_string();
        for group in groups.iter().rev() {
            out.push_str(&format!("{group:09}"));
        }
        out
    }

    /// The number that these decimal digits write.
    pub fn read(digits: impl Iterator<Item = u32>) -> Self {
        let ten = Self::from(10);
        digits.fold(Self::default(), |so_far, digit| {
            so_far.times(&ten).plus(&Self::from(digit))
        })
    }
}

/// How often `by` fits into `part`, which keeps what is left.
fn divide(part: &mut [u32], by: &[u32]) -> u32 {
    let fits = guess(part, by);
    if take(part, by, fits) {
        give_back(part, by);
        return fits - 1;
    }
    fits
}

/// Two parts as one number.
fn both(high: u32, low: u32) -> u64 {
    u64::from(high) << 32 | u64::from(low)
}

/// How often `by` fits into `part`, from their highest parts. It is right, or one too many.
fn guess(part: &[u32], by: &[u32]) -> u32 {
    let last = by.len() - 1;
    let below = |of: &[u32]| last.checked_sub(1).map_or(0, |place| of[place]);
    let first = u64::from(by[last]);
    let top = both(part[last + 1], part[last]);
    let (mut fits, mut left) = (top / first, top % first);
    while is_too_many(fits, below(by), left, below(part)) {
        fits -= 1;
        left += first;
    }
    fits as u32
}

/// Whether a guess is too large, when the second parts are counted too. What is left for them must fit into one part. If
/// it does not, the guess is small enough.
fn is_too_many(fits: u64, second: u32, left: u64, third: u32) -> bool {
    u32::try_from(left).is_ok_and(|left| fits >> 32 > 0 || fits * u64::from(second) > both(left, third))
}

/// Take `by` away from `part`, `fits` times. True when that was once too often.
fn take(part: &mut [u32], by: &[u32], fits: u32) -> bool {
    let (mut over, mut owed) = (0, false);
    for (part, by) in part.iter_mut().zip(by.iter().chain([&0])) {
        let less = u64::from(*by) * u64::from(fits) + over;
        over = less >> 32;
        let (rest, one) = part.overflowing_sub(less as u32);
        let (rest, two) = rest.overflowing_sub(u32::from(owed));
        (*part, owed) = (rest, one || two);
    }
    owed
}

/// Add `by` to `part` once. What does not fit is what was owed.
fn give_back(part: &mut [u32], by: &[u32]) {
    let mut over = 0;
    for (part, by) in part.iter_mut().zip(by.iter().chain([&0])) {
        let sum = u64::from(*part) + u64::from(*by) + over;
        *part = sum as u32;
        over = sum >> 32;
    }
}

impl Ord for Whole {
    fn cmp(&self, other: &Self) -> Ordering {
        let length = self.0.len().cmp(&other.0.len());
        length.then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}

impl PartialOrd for Whole {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(mut number: u128) -> Whole {
        let mut parts = Vec::new();
        while number > 0 {
            parts.push(number as u32);
            number >>= 32;
        }
        Whole(parts)
    }

    /// Numbers of every length, the same in each run.
    fn many() -> Vec<u128> {
        let mut seed = 0x9e37_79b9_7f4a_7c15_u128;
        let mut out = vec![0, 1, 9, 10, u128::from(u32::MAX), 1 << 32, u128::from(u64::MAX)];
        for length in 0..60 {
            seed = seed.wrapping_mul(0x2545_f491_4f6c_dd1d_0000_0001).rotate_left(41) ^ 0x5bd1;
            out.push((seed & u128::from(u64::MAX)) >> length);
        }
        out
    }

    #[test]
    fn long_numbers_agree_with_those_of_the_processor() {
        for a in many() {
            assert_eq!(of(a).digits(), a.to_string());
            assert_eq!(Whole::read(a.to_string().chars().filter_map(|c| c.to_digit(10))), of(a));
            let root = of(a).root();
            assert_eq!(root, of(a.isqrt()));
            for b in many() {
                assert_eq!(of(a).plus(&of(b)), of(a + b));
                assert_eq!(of(a).times(&of(b)), of(a * b));
                assert_eq!(of(a).cmp(&of(b)), a.cmp(&b));
                if a >= b {
                    assert_eq!(of(a).minus(&of(b)), of(a - b));
                }
                if b > 0 {
                    assert_eq!(of(a).split(&of(b)), (of(a / b), of(a % b)));
                }
            }
        }
    }

    /// The guess for a part of the answer is one too many about once in two thousand million divisions. These are
    /// some of them.
    #[test]
    fn a_wrong_guess_in_a_division_is_put_right() {
        for (number, by) in [
            (vec![0, 0, 0x8000_0000, 0x7fff_ffff], vec![1, 0, 0x8000_0000]),
            (vec![0, 0xffff_fffe, 0x8000_0000], vec![0xffff_ffff, 0x8000_0000]),
            (vec![3, 0, 0x8000_0000], vec![1, 0, 0x2000_0000]),
            (vec![0, 0, 1, 0x7fff_ffff], vec![2, 0, 0x8000_0000]),
        ] {
            let (number, by) = (Whole(number), Whole(by));
            let (often, rest) = number.split(&by);
            assert!(rest < by);
            assert_eq!(often.times(&by).plus(&rest), number);
        }
    }

    #[test]
    fn a_power_grows_past_every_register() {
        assert_eq!(
            Whole::from(2).to_the(200).digits(),
            "1606938044258990275541962092341162602522202993782792835301376"
        );
        assert_eq!(Whole::from(7).to_the(0), Whole::from(1));
        assert_eq!(of(84).shared(&of(36)), of(12));
        assert_eq!(Whole::default().bits(), 0);
    }
}
