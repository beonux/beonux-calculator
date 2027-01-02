<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Architecture (beonux-calculator)

The arithmetic knows no window, and the window does no arithmetic.

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 48, "rankSpacing": 76}}}%%
flowchart TB
    KEYS["<b>Keys</b><br/>Keyboard, mouse, finger"]:::ingress
    WINDOW["<b>Window</b><br/>app/, drawn with GTK"]:::control
    TYPED["<b>Sum</b><br/>core/, what each key does"]:::security
    ANSWER["<b>Answer</b><br/>core/, exact fractions"]:::security
    KEYS -->|"one sign, or a pasted text"| WINDOW
    WINDOW -->|"the sign and its place"| TYPED
    TYPED -->|"the whole sum"| ANSWER
    ANSWER -->|"digits, or why there are none"| WINDOW
    classDef ingress fill:#E8F0FE,stroke:#1D4ED8,stroke-width:2px,color:#0F172A
    classDef control fill:#FEF3E2,stroke:#9A4A00,stroke-width:2px,color:#0F172A
    classDef security fill:#E7F6EC,stroke:#166534,stroke-width:2px,color:#0F172A
```

Figure 1. The way of a key. The window hands it to the arithmetic, and shows what comes back.

**Legend:** blue is what a person does, amber is the window, green is the arithmetic, which is tested without a window. An arrow shows what goes where.

**Terms & units:** GTK: the toolkit that draws the window. Fraction: two whole numbers, one above the other.

## The data

- **Whole** ([whole.rs](../core/src/whole.rs)): a whole number of any length, in pieces of 32 bits.
- **Fraction** ([fraction.rs](../core/src/fraction.rs)): two of them in lowest terms, the side of zero, and whether it is exact. A number longer than about 40,000 bits is refused.
- **Typed** ([typed.rs](../core/src/typed.rs)): the signs of the sum, the place of the next one, and whether the sum is finished.
- **Unit** ([units.rs](../core/src/units.rs)): its kind, its size as an exact sum, and where its zero lies.

## The way of a sum

1. The window gives each key to `Typed`, also a text that is pasted.
2. [read.rs](../core/src/read.rs) reads the sum once from left to right and works it out on the way. It goes at most 100 brackets deep and reads at most 4,000 bytes.
3. [show.rs](../core/src/show.rs) writes up to 15 digits, or 10 of a number that does not end, with the signs of the region.

## What checks it

| Check | What it covers | Where |
| :--- | :--- | :--- |
| Tests of the arithmetic | Sums with answers from school, every unit into every other and back | [core/tests](../core/tests) |
| Tests of the window | What a person does, by keys on the screen and by typing | [app/tests](../app/tests) |
| Lean | A sum and a product are exact whatever the signs are, and lowest terms keep the number | [proofs](../proofs/CalculatorProofs) |
| Fuzzing | Random sums in three languages: an answer that is typed again has the same value | [fuzz](../fuzz) |
| Benchmarks | A limit of time for each step | [core/benches](../core/benches) |
| cargo-deny | Licences and advisories of the packages | [deny.toml](../deny.toml) |

A Lean proof is about the rule as written in Lean, by hand from the code. Tests show that the Rust code does the same.
