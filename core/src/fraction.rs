//! Numbers as fractions, so nothing is lost between two steps.

use crate::whole::Whole;

/// Longer numbers are refused: a person cannot read them, and the computer would work for minutes.
const LONGEST: usize = 20_000;
/// A root that never ends is worked out to so many digits behind the point.
const ROOT_DIGITS: u32 = 40;

/// A number: `top` over `bottom`, in lowest terms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fraction {
    pub(crate) below_zero: bool,
    pub(crate) top: Whole,
    pub(crate) bottom: Whole,
    /// False once a root had to be rounded on the way here.
    pub(crate) exact: bool,
}

impl Fraction {
    /// In lowest terms, or nothing when it would be too long.
    fn new(below_zero: bool, top: Whole, bottom: Whole, exact: bool) -> Option<Self> {
        if top.bits().max(bottom.bits()) > LONGEST {
            return None;
        }
        let shared = top.shared(&bottom);
        let (top, bottom) = (top.split(&shared).0, bottom.split(&shared).0);
        Some(Self {
            below_zero: below_zero && !top.is_zero(),
            top,
            bottom,
            exact,
        })
    }

    /// The number that `digits` write, with the last `behind` of them behind the point.
    pub(crate) fn read(digits: impl Iterator<Item = u32>, behind: u32) -> Option<Self> {
        Self::new(false, Whole::read(digits), Whole::from(10).to_the(behind), true)
    }

    /// Whether it is not rounded.
    #[must_use]
    pub fn is_exact(&self) -> bool {
        self.exact
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.top.is_zero()
    }

    pub(crate) fn turned(mut self) -> Self {
        self.below_zero = !self.below_zero && !self.is_zero();
        self
    }

    pub(crate) fn plus(&self, other: &Self) -> Option<Self> {
        let (a, b) = (self.top.times(&other.bottom), other.top.times(&self.bottom));
        let (below, top) = match (self.below_zero == other.below_zero, a >= b) {
            (true, _) => (self.below_zero, a.plus(&b)),
            (false, true) => (self.below_zero, a.minus(&b)),
            (false, false) => (other.below_zero, b.minus(&a)),
        };
        Self::new(below, top, self.bottom.times(&other.bottom), self.exact && other.exact)
    }

    pub(crate) fn times(&self, other: &Self) -> Option<Self> {
        let below = self.below_zero != other.below_zero;
        Self::new(
            below,
            self.top.times(&other.top),
            self.bottom.times(&other.bottom),
            self.exact && other.exact,
        )
    }

    /// One over this number, which is not zero.
    pub(crate) fn upside_down(self) -> Self {
        Self {
            top: self.bottom,
            bottom: self.top,
            ..self
        }
    }

    /// A hundredth of it.
    pub(crate) fn percent(&self) -> Option<Self> {
        Self::new(
            self.below_zero,
            self.top.clone(),
            self.bottom.times(&Whole::from(100)),
            self.exact,
        )
    }

    /// Its value, when it is a whole number that is small enough for a power.
    pub(crate) fn small(&self) -> Option<u32> {
        (self.bottom == Whole::from(1))
            .then(|| self.top.digits().parse().ok())
            .flatten()
    }

    pub(crate) fn to_the(&self, power: u32) -> Option<Self> {
        let longest = self.top.bits().max(self.bottom.bits());
        if longest.saturating_mul(power as usize) > LONGEST {
            return None;
        }
        Self::new(
            self.below_zero && power % 2 == 1,
            self.top.to_the(power),
            self.bottom.to_the(power),
            self.exact,
        )
    }

    /// The square root of a number that is not below zero.
    pub(crate) fn root(&self) -> Option<Self> {
        let (top, bottom) = (self.top.root(), self.bottom.root());
        if top.times(&top) == self.top && bottom.times(&bottom) == self.bottom {
            return Self::new(false, top, bottom, self.exact);
        }
        let more = Whole::from(10).to_the(ROOT_DIGITS);
        // √(top/bottom) = √(top × bottom) / bottom, with more digits before the root is taken.
        let long = self.top.times(&self.bottom).times(&more).times(&more);
        Self::new(false, long.root(), self.bottom.times(&more), false)
    }
}
