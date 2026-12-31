//! Reads what a person typed and works it out on the way.

use crate::fraction::Fraction;
use crate::show::Signs;

/// Deeper brackets than this are a mistake or an attack.
const DEEPEST: u32 = 100;
/// Longer inputs too.
const LONGEST: usize = 4_000;

/// Why there is no answer. The app has a sentence for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// Nothing was typed, or a number is still missing.
    Unfinished,
    /// A sign that has no meaning here.
    Strange(char),
    /// Something was divided by zero.
    ByZero,
    /// The square root of a number below zero.
    RootBelowZero,
    /// A power that is not a whole number.
    PartPower,
    /// The answer, or something on the way to it, is too long.
    TooLong,
}

struct Reader<'a> {
    rest: std::iter::Peekable<std::str::Chars<'a>>,
    deep: u32,
    signs: Signs,
}

/// Work out `typed`, with numbers as this language writes them.
///
/// The gap may stand between each three digits, so `1,000` is a thousand in English. Where the gap is no
/// point and no comma, both of them begin the part behind the point: many keyboards have only one.
/// Other spaces mean nothing.
///
/// # Errors
/// A [`Fault`] says why there is no answer.
pub fn work_out(typed: &str, signs: Signs) -> Result<Fraction, Fault> {
    if typed.len() > LONGEST {
        return Err(Fault::TooLong);
    }
    let mut reader = Reader {
        rest: typed.chars().peekable(),
        deep: 0,
        signs,
    };
    let answer = reader.sum()?;
    match reader.next() {
        None => Ok(answer),
        Some(sign) => Err(Fault::Strange(sign)),
    }
}

/// The digits of a number, as far as they were read.
#[derive(Default)]
struct Digits {
    all: Vec<u32>,
    point: bool,
    /// How many of them stand behind the point.
    behind: u32,
    /// How many stand together: at a gap no more than three, and then exactly three.
    together: u32,
    gaps: bool,
}

impl Digits {
    fn may_have_a_gap(&self) -> bool {
        let fits = self.together == 3 || (!self.gaps && (1..3).contains(&self.together));
        fits && !self.point
    }

    /// Take a digit or the point. False when the sign is neither, and a fault when it is a second point.
    fn take(&mut self, sign: char) -> Result<bool, Fault> {
        let digit = sign.to_digit(10);
        if digit.is_none() {
            if !".,".contains(sign) {
                return Ok(false);
            }
            if self.point {
                return Err(Fault::Strange(sign));
            }
            self.point = true;
        } else {
            self.behind += u32::from(self.point);
        }
        self.together += 1;
        self.all.extend(digit);
        Ok(true)
    }
}

impl Reader<'_> {
    /// The next sign that is not a space, without taking it.
    fn next(&mut self) -> Option<char> {
        while self.rest.next_if(|sign| sign.is_whitespace()).is_some() {}
        self.rest.peek().copied()
    }

    /// Take the next sign if it is one of these.
    fn take(&mut self, signs: &str) -> Option<char> {
        self.next().filter(|sign| signs.contains(*sign)).inspect(|_| {
            self.rest.next();
        })
    }

    fn sum(&mut self) -> Result<Fraction, Fault> {
        let mut so_far = self.product()?.0;
        while let Some(sign) = self.take("+-−") {
            let (mut next, alone) = self.product()?;
            // 200 + 10 % is 220: the percentage is one of what stands before it.
            if alone {
                next = next.times(&so_far).ok_or(Fault::TooLong)?;
            }
            if sign != '+' {
                next = next.turned();
            }
            so_far = so_far.plus(&next).ok_or(Fault::TooLong)?;
        }
        Ok(so_far)
    }

    /// A product, and whether it is nothing but a percentage.
    fn product(&mut self) -> Result<(Fraction, bool), Fault> {
        let (mut so_far, mut alone) = self.signed()?;
        while let Some(sign) = self.next() {
            // 2(3 + 4) and 2√9 leave the sign out.
            let left_out = "(√".contains(sign);
            if !left_out && self.take("*×·/÷:").is_none() {
                break;
            }
            let mut next = self.signed()?.0;
            if "/÷:".contains(sign) {
                if next.is_zero() {
                    return Err(Fault::ByZero);
                }
                next = next.upside_down();
            }
            so_far = so_far.times(&next).ok_or(Fault::TooLong)?;
            alone = false;
        }
        Ok((so_far, alone))
    }

    fn signed(&mut self) -> Result<(Fraction, bool), Fault> {
        let mut below = false;
        while let Some(sign) = self.take("+-−") {
            below ^= sign != '+';
        }
        let (number, percent) = self.power()?;
        Ok((if below { number.turned() } else { number }, percent))
    }

    fn power(&mut self) -> Result<(Fraction, bool), Fault> {
        let mut number = self.number()?;
        let mut percent = false;
        while let Some(sign) = self.take("%²^") {
            percent = sign == '%';
            number = match sign {
                '%' => number.percent(),
                '²' => number.to_the(2),
                _ => return Ok((self.raised(&number)?, false)),
            }
            .ok_or(Fault::TooLong)?;
        }
        Ok((number, percent))
    }

    /// 2^3^2 is 2^9, as in every book of mathematics.
    fn raised(&mut self, number: &Fraction) -> Result<Fraction, Fault> {
        self.deeper()?;
        let power = self.signed()?.0;
        self.deep -= 1;
        let whole = power.clone().small().ok_or(Fault::PartPower)?;
        let raised = number.to_the(whole).ok_or(Fault::TooLong)?;
        match power.below_zero {
            false => Ok(raised),
            true if raised.is_zero() => Err(Fault::ByZero),
            true => Ok(raised.upside_down()),
        }
    }

    fn deeper(&mut self) -> Result<(), Fault> {
        self.deep += 1;
        if self.deep > DEEPEST {
            Err(Fault::TooLong)
        } else {
            Ok(())
        }
    }

    fn number(&mut self) -> Result<Fraction, Fault> {
        match self.next().ok_or(Fault::Unfinished)? {
            '(' => self.bracket(),
            '√' => self.root(),
            sign if sign.is_ascii_digit() || ".,".contains(sign) => self.digits(),
            sign if "+*×·/÷:%²^)".contains(sign) => Err(Fault::Unfinished),
            sign => Err(Fault::Strange(sign)),
        }
    }

    fn bracket(&mut self) -> Result<Fraction, Fault> {
        self.rest.next();
        self.deeper()?;
        let inside = self.sum()?;
        self.deep -= 1;
        // A bracket at the very end may stay open: everybody knows where it closes.
        match self.take(")") {
            None if self.next().is_some() => Err(Fault::Unfinished),
            _ => Ok(inside),
        }
    }

    fn root(&mut self) -> Result<Fraction, Fault> {
        self.rest.next();
        self.deeper()?;
        let under = self.signed_number()?;
        self.deep -= 1;
        if under.below_zero {
            return Err(Fault::RootBelowZero);
        }
        under.root().ok_or(Fault::TooLong)
    }

    fn signed_number(&mut self) -> Result<Fraction, Fault> {
        match self.take("-−") {
            Some(_) => Ok(self.number()?.turned()),
            None => self.number(),
        }
    }

    fn digits(&mut self) -> Result<Fraction, Fault> {
        let mut number = Digits::default();
        while let Some(&sign) = self.rest.peek() {
            if self.is_gap(sign) {
                if !(number.may_have_a_gap() && self.three_follow()) {
                    // A space ends the number. A point or a comma in a wrong place could mean two things.
                    if sign.is_whitespace() {
                        break;
                    }
                    return Err(Fault::Strange(sign));
                }
                (number.together, number.gaps) = (0, true);
            } else if !number.take(sign)? {
                break;
            }
            self.rest.next();
        }
        if number.all.is_empty() {
            return Err(Fault::Unfinished);
        }
        Fraction::read(number.all.into_iter(), number.behind).ok_or(Fault::TooLong)
    }

    /// Any space does for a narrow one, which no keyboard has.
    fn is_gap(&self, sign: char) -> bool {
        sign == self.signs.gap || (self.signs.gap.is_whitespace() && sign.is_whitespace())
    }

    /// Whether three digits and no fourth one stand behind the next sign.
    fn three_follow(&self) -> bool {
        let digits = |sign: &char| sign.is_ascii_digit();
        self.rest.clone().skip(1).take(4).take_while(digits).count() == 3
    }
}
