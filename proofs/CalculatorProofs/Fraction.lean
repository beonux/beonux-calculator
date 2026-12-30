-- SPDX-License-Identifier: GPL-3.0-or-later

/-! # Sums that lose nothing

A model of `core/src/fraction.rs`, written by hand from the code. A number is a sign, a top
and a bottom; the sign is kept beside the top, as the whole numbers there have none. -/

namespace Calculator

/-- A top with its sign. -/
def signed : Bool → Nat → Int
  | true, top => -(top : Int)
  | false, top => top

/-- The sign and the top in `Fraction::plus`, once both have the same bottom. -/
def plus : Bool → Bool → Nat → Nat → Bool × Nat
  | true, true, a, b => (true, a + b)
  | false, false, a, b => (false, a + b)
  | true, false, a, b => if b ≤ a then (true, a - b) else (false, b - a)
  | false, true, a, b => if b ≤ a then (false, a - b) else (true, b - a)

/-- It is the sum, whatever the signs are. No subtraction goes below zero on the way. -/
theorem plus_is_the_sum (x y : Bool) (a b : Nat) :
    signed (plus x y a b).1 (plus x y a b).2 = signed x a + signed y b := by
  cases x <;> cases y <;> simp only [plus, signed]
  · omega
  · split <;> omega
  · split <;> omega
  · omega

/-- The sign in `Fraction::times`. -/
theorem times_is_the_product (x y : Bool) (a b : Nat) :
    signed (x != y) (a * b) = signed x a * signed y b := by
  cases x <;> cases y <;> simp [signed, Int.neg_mul, Int.mul_neg]

/-- `Fraction::new` divides top and bottom by what they share. The number stays the same. -/
theorem lowest_terms_keep_the_number {top bottom shared : Nat} (some_share : 0 < shared)
    (in_top : shared ∣ top) (in_bottom : shared ∣ bottom) :
    top / shared * bottom = top * (bottom / shared) := by
  obtain ⟨m, rfl⟩ := in_top
  obtain ⟨n, rfl⟩ := in_bottom
  rw [Nat.mul_div_cancel_left m some_share, Nat.mul_div_cancel_left n some_share]
  ac_rfl

/-- Afterwards they share nothing, so two equal numbers are written the same way. -/
theorem lowest_terms_share_nothing (top bottom : Nat) (h : 0 < bottom) :
    Nat.gcd (top / Nat.gcd top bottom) (bottom / Nat.gcd top bottom) = 1 := by
  rw [Nat.gcd_div (Nat.gcd_dvd_left top bottom) (Nat.gcd_dvd_right top bottom)]
  exact Nat.div_self (Nat.gcd_pos_of_pos_right top h)

end Calculator
