<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# beonux-calculator · coming from another calculator

There is nothing to bring along: a calculator keeps no files. These are the differences that you notice first.

| You are used to | Here |
| :--- | :--- |
| Pressing one number after another, with an answer after each sign | Type the whole sum. The answer is there while you type, and times goes before plus |
| `0.1 + 0.2` that ends in a row of zeros and a 4 | 0.3. Nothing is rounded on the way |
| A percent key that divides by 100 | `200 + 10%` is 220, as in a shop. Alone, `10%` is 0.1 |
| `.` for the point in every language | The sign of your region. `1,000` is a thousand in English and one in French |
| `x^0.5` for a root | `√x`. A power has to be a whole number |
| Sines, logarithms, graphs, binary numbers | Not here. Keep the other one for them |
| Money of other countries | Not here: Calculator never asks the internet |

## In a terminal, coming from bc

| bc | beonux-calculator |
| :--- | :--- |
| `echo '12.5 * 4' \| bc` | `beonux-calculator sum '12.5 * 4'` |
| `echo 'scale=10; 1/3' \| bc` | `beonux-calculator sum '1/3'`. There is no scale: `≈` stands before an answer that was rounded |
| `echo 'sqrt(9)' \| bc` | `beonux-calculator sum '√9'` |
| `2^100` | The same |
| Variables, loops and functions | Not here |

A script reads the end of the program: 0 with an answer, 1 without one.

## Other calculators

| Project | Choose it for |
| :--- | :--- |
| beonux-calculator | Everyday sums that are exact, with units |
| [GNOME Calculator](https://apps.gnome.org/Calculator/) | More functions, and money |
| [Qalculate!](https://qalculate.github.io/) | Equations, constants and nearly every unit |
| [bc](https://www.gnu.org/software/bc/) | Scripts that need variables and loops |

Nothing here was measured against this app. The other apps were not tried for this page, except where it says so.
