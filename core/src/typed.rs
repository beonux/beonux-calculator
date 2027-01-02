//! What a person has typed so far, and what each key does to it.

use crate::fraction::Fraction;
use crate::read::{Fault, work_out};
use crate::show::{Signs, show};
use crate::units::{Unit, turn};

/// An answer that ends within so many digits is shown whole.
const DIGITS: usize = 15;
/// One that does not end is rounded to so many, and says so. More of them tell a person nothing.
const ENDLESS: usize = 10;
/// What stands between two numbers, or before one.
const BEFORE: &str = "+-−*×·/÷:(^√";
/// What goes on with the last answer. Anything else begins a new sum.
const GOES_ON: &str = "+-−*×·/÷:%²^";

/// The sum, and the place in it where the next sign goes.
#[derive(Debug, Clone)]
pub struct Typed {
    signs: Signs,
    text: Vec<char>,
    place: usize,
    done: bool,
}

/// An answer as a person reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// The number.
    pub text: String,
    /// Whether it had to be rounded.
    pub rounded: bool,
}

impl Typed {
    /// Nothing yet, in a language with these signs.
    #[must_use]
    pub fn new(signs: Signs) -> Self {
        Self {
            signs,
            text: Vec::new(),
            place: 0,
            done: false,
        }
    }

    /// The sum.
    #[must_use]
    pub fn text(&self) -> String {
        self.text.iter().collect()
    }

    /// Where the next sign goes, in signs from the start.
    #[must_use]
    pub fn place(&self) -> usize {
        self.place
    }

    /// The person has changed the sum by hand, or has gone to another place in it.
    pub fn set(&mut self, text: &str, place: usize) {
        self.done &= self.text.iter().copied().eq(text.chars());
        self.text = text.chars().collect();
        self.place = place.min(self.text.len());
    }

    /// One key, or what was copied elsewhere. After an answer, a number begins a new sum, and `+` goes on with it.
    pub fn add(&mut self, signs: &str) {
        let signs = signs.trim_matches(['\n', '\r', '\t']);
        let Some(first) = signs.chars().next() else { return };
        if self.done {
            let goes_on = GOES_ON.contains(first);
            let text = if goes_on { self.last_answer() } else { String::new() };
            self.set(&text, usize::MAX);
        }
        self.done = false;
        let signs: Vec<char> = signs.chars().map(printed).collect();
        let place = self.place;
        self.place += signs.len();
        self.text.splice(place..place, signs);
    }

    /// The last answer as the start of the next sum. A third goes on as `(1÷3)` and not as 0.333, so three of
    /// them are one.
    fn last_answer(&self) -> String {
        let text = self.text();
        match self.answer(None) {
            Ok(answer) if !answer.rounded && !answer.text.contains(['−', '⁰', '×']) => answer.text,
            _ => {
                // A bracket that stayed open at the end closes first, or ours would close that one instead.
                let count = |sign| text.matches(sign).count();
                let still_open = count('(').saturating_sub(count(')'));
                format!("({text}{})", ")".repeat(still_open))
            }
        }
    }

    /// Take the sign before the place away.
    pub fn take_back(&mut self) {
        self.done = false;
        if self.place > 0 {
            self.place -= 1;
            self.text.remove(self.place);
        }
    }

    /// Begin again.
    pub fn clear(&mut self) {
        self.set("", 0);
    }

    /// Put the number before the place on the other side of zero, or bring it back.
    pub fn other_side(&mut self) {
        self.done = false;
        let start = self.start_of_the_number();
        let is_below = matches!(self.text[..start], [.., '−']);
        let before = self.text[..start].iter().rev().nth(1);
        let is_below = is_below && before.is_none_or(|sign| BEFORE.contains(*sign));
        if is_below {
            self.text.remove(start - 1);
            self.place -= 1;
        } else {
            self.text.insert(start, '−');
            self.place += 1;
        }
    }

    /// Where the number begins that the cursor stands in or behind.
    fn start_of_the_number(&self) -> usize {
        let of_a_number = |sign: &&char| sign.is_ascii_digit() || **sign == self.signs.gap || ".,".contains(**sign);
        let before = self.text[..self.place].iter().rev();
        self.place - before.take_while(of_a_number).count()
    }

    /// The answer, turned from one unit into another when both are given.
    ///
    /// # Errors
    /// A [`Fault`] says why there is none.
    pub fn answer(&self, units: Option<(&Unit, &Unit)>) -> Result<Answer, Fault> {
        let mut number = work_out(&self.text(), self.signs)?;
        if let Some(turned) = units.and_then(|(from, to)| turn(&number, from, to)) {
            number = turned?;
        }
        Ok(self.written(&number))
    }

    fn written(&self, number: &Fraction) -> Answer {
        let (text, rounded) = match show(number, DIGITS, self.signs) {
            (text, false) => (text, false),
            _ => show(number, ENDLESS, self.signs),
        };
        Answer { text, rounded }
    }

    /// The sum is finished: the next number begins a new one.
    pub fn finish(&mut self) {
        self.done = true;
        self.place = self.text.len();
    }
}

/// The sign that a book would print for the one on the keyboard.
fn printed(sign: char) -> char {
    match sign {
        '*' => '×',
        '/' => '÷',
        '-' => '−',
        other => other,
    }
}
