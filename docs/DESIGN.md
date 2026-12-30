<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Design of beonux-calculator

A person types a whole sum and reads the answer while they type. The keys look as on every calculator, so nobody has to learn them.

## What must hold

1. No answer is wrong, and none is rounded in silence.
2. The answer is there while the sum is typed. The equals sign only ends the sum.
3. A number is read as the region of the person writes it. What could mean two things is not guessed.
4. A sum without an answer says why, in one sentence.
5. Everything works by mouse, by touch and by keyboard. Each control is at least 44 by 44 pixels.
6. Nothing is written to the disk or sent to the internet.

## The window

It is 377 by 610 points at first, the golden ratio, and every distance is a golden step. The sum stands above its answer. The answer is the largest text of the window, and a longer one breaks into two lines rather than losing digits.

Four rows of digits and signs are always there, below a row to clear and delete. Brackets, root and power are behind one button, the units behind another, and the earlier sums take the place of the keys while they are looked at.

After the equals sign, the next key decides: a number begins a new sum, and a sign goes on with the answer. A rounded answer goes on as the sum that it came from, in brackets. So a third times three is one.

## What it leaves out in 0.0.1

- Exchange rates, which need the internet.
- Sines, logarithms, graphs and the numbers of programmers.
- Sums that are kept after the window closes.
