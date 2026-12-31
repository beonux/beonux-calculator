// SPDX-License-Identifier: GPL-3.0-or-later
//! What other parts of the desktop may ask, such as the top bar: the answer to a sum.

use beonux_calculator_core::{Answer, Typed};

use crate::words::{reason, signs};

/// The answer to `sum TEXT`, or why there is none. Nothing when nobody asked, so a window opens.
#[must_use]
pub fn told(words: &[String]) -> Option<Result<String, String>> {
    let [first, sum] = words else {
        return None;
    };
    if first != "sum" {
        return None;
    }
    let mut typed = Typed::new(signs());
    typed.add(sum);
    Some(typed.answer(None).map(|answer| shown(&answer)).map_err(reason))
}

/// An answer as a person reads it. One that was rounded begins with `≈`.
pub fn shown(answer: &Answer) -> String {
    let about = if answer.rounded { "≈ " } else { "" };
    format!("{about}{}", answer.text)
}

#[cfg(test)]
mod tests {
    use super::told;

    fn ask(words: &[&str]) -> Option<Result<String, String>> {
        told(&words.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>())
    }

    #[test]
    fn the_top_bar_hears_the_answer_or_why_there_is_none() {
        assert_eq!(ask(&["sum", "120-7*2"]), Some(Ok("106".to_owned())));
        assert!(ask(&["sum", "1/0"]).is_some_and(|answer| answer.is_err()));
    }

    #[test]
    fn a_rounded_answer_says_so() {
        assert_eq!(ask(&["sum", "2/3"]), Some(Ok("≈ 0.666666666666667".to_owned())));
        assert_eq!(ask(&["sum", "2/3*3"]), Some(Ok("2".to_owned())));
    }

    #[test]
    fn only_a_question_about_a_sum_is_answered() {
        assert_eq!(ask(&[]), None);
        assert_eq!(ask(&["sum"]), None);
        assert_eq!(ask(&["1+1", "2"]), None);
    }
}
