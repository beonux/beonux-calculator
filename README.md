<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<p align="center">
  <img src="https://cloudcdn.pro/beonux-icons/v1/logos/beonux-icons.svg" alt="Beonux b logo" width="128" />
</p>

<h1 align="center">beonux-calculator</h1>

<p align="center">
  A calculator that takes a whole sum and does not round on the way. In preparation.
</p>

<p align="center">
  <a href="https://github.com/beonux/beonux-calculator/actions"><img src="https://img.shields.io/github/actions/workflow/status/beonux/beonux-calculator/ci.yml?style=for-the-badge&amp;logo=github" alt="Build" height="28" /></a>
  <a href="https://github.com/beonux/beonux-calculator/tree/main"><img src="https://img.shields.io/badge/source-v0.0.1-fc8d62?style=for-the-badge&amp;logo=github" alt="Source v0.0.1" height="28" /></a>
  <a href="DEVELOPMENT.md"><img src="https://img.shields.io/badge/docs-guide-4349C8?style=for-the-badge&amp;labelColor=555555&amp;logo=readthedocs" alt="Docs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/beonux/beonux-calculator"><img src="https://img.shields.io/ossf-scorecard/github.com/beonux/beonux-calculator?style=for-the-badge&amp;label=OpenSSF%20Scorecard&amp;logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg?style=for-the-badge" alt="License: GPL-3.0-or-later" height="28" /></a>
  <a href="#requirements"><img src="https://img.shields.io/badge/Rust-1.92-93450a.svg?style=for-the-badge&amp;logo=rust" alt="Rust 1.92 or later" height="28" /></a>
</p>

<p align="center">
  There is no demo yet: the app is in preparation, and its pictures come with the first release.
</p>

---

## Contents

**Getting started**

- [Install](#install)
- [Requirements](#requirements)
- [Quick Start](#quick-start)

**The beonux-calculator ecosystem**

- [The beonux-calculator ecosystem](#the-beonux-calculator-ecosystem)

**Reference**

- [Capabilities at a glance](#capabilities-at-a-glance)
- [Ecosystem comparison](#ecosystem-comparison)
- [Benchmarks](#benchmarks)
- [Features](#features)
- [Configuration](#configuration)
- [Examples](#examples)

**Operational**

- [When not to use beonux-calculator](#when-not-to-use-beonux-calculator)
- [Development](#development)
- [Security](#security)
- [Documentation](#documentation)
- [Stability guarantees](#stability-guarantees)
- [License](#license)

---

## Install

**In preparation.** The app is part of the Beonux image, which has no release yet, and there is no package for other systems. You can build it on Linux:

```sh
git clone https://github.com/beonux/beonux-calculator.git
cd beonux-calculator
make app
sudo make install
```

`sudo make install` puts the app and its entry for the launcher under `/usr`. `sudo make uninstall` takes them away again. [Packaging](docs/packaging.md) is for those who bring it to another distribution.

---

## Requirements

- Linux with GTK 4.16 or later (`libgtk-4-dev`).
- Rust 1.92 or later to build the window. The arithmetic in `core` needs Rust 1.85, and runs on any system.

---

## Quick Start

```sh
beonux-calculator
```

Type `(1250 × 1.2 + 7) ÷ 3`, or press the keys on the screen. The answer is there while you type. After the equals sign, a number begins a new sum, and `+` goes on with the answer.

---

## The beonux-calculator ecosystem

Start with the [Beonux website](https://beonux.com/) for a tour of the desktop, or read the [USB guide](https://github.com/beonux/beonux-core/blob/main/docs/LIVE-ISO.md) to try it on your computer.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [beonux.github.io](https://github.com/beonux/beonux.github.io) | The website, beonux.com. | Discover |
| [beonux-wiki](https://github.com/beonux/beonux-wiki) | The handbook, from the first start to troubleshooting. | Discover |
| [beonux-typography](https://github.com/beonux/beonux-typography) | How Beonux uses type, as a website in English and French. | Discover |
| [beonux-core](https://github.com/beonux/beonux-core) | The system image, its installer and its image tests. | Install |
| [beonux-mac](https://github.com/beonux/beonux-mac) | A Mac app that puts Beonux beside macOS. In preparation. | Install |
| [beonux-iso](https://github.com/beonux/beonux-iso) | The earlier builder of a live USB key. Archived: beonux-core does this now. | Install |
| [beonux-calamares](https://github.com/beonux/beonux-calamares) | The earlier graphical installer. Archived: beonux-core does this now. | Install |
| [beonux-shell](https://github.com/beonux/beonux-shell) | The top bar, dock, launcher, control centre and lock screen. | Desktop |
| [beonux-makiniri](https://github.com/beonux/beonux-makiniri) | The window manager of Beonux, and a Mac app with the same layout. | Desktop |
| [beonux-settings](https://github.com/beonux/beonux-settings) | System Settings, one app for every setting. | Desktop |
| [beonux-ai](https://github.com/beonux/beonux-ai) | The offline assistant, off until you turn it on. | Desktop |
| [beonux-fonts](https://github.com/beonux/beonux-fonts) | Beonux Sans, its terminal cut, and fonts for other languages. | Desktop |
| [beonux-icons](https://github.com/beonux/beonux-icons) | The icons, for light and dark. | Desktop |
| [beonux-wallpapers](https://github.com/beonux/beonux-wallpapers) | The wallpapers, each for light and dark. | Desktop |
| [beonux-plymouth](https://github.com/beonux/beonux-plymouth) | The picture while the computer starts. | Desktop |
| [beonux-common](https://github.com/beonux/beonux-common) | The code that the Beonux apps share. In preparation. | Apps |
| [beonux-preview](https://github.com/beonux/beonux-preview) | Pictures and PDF files. In preparation. | Apps |
| [beonux-video](https://github.com/beonux/beonux-video) | Video Player. In preparation. | Apps |
| [beonux-music](https://github.com/beonux/beonux-music) | Audio Player. In preparation. | Apps |
| [beonux-terminal](https://github.com/beonux/beonux-terminal) | Terminal, for people who type commands. In preparation. | Apps |
| [beonux-calculator](https://github.com/beonux/beonux-calculator) | Calculator, with exact fractions, units and a list of sums. In preparation. | Apps |
| [beonux-app-store](https://github.com/beonux/beonux-app-store) | Apps: find and get what does a task. In preparation. | Apps |
| [beonux-calendar](https://github.com/beonux/beonux-calendar) | Calendar, kept in one file on the computer. In preparation. | Apps |
| [beonux-clock](https://github.com/beonux/beonux-clock) | Clock: world times, alarms, a stopwatch and timers. In preparation. | Apps |
| [beonux-qr](https://github.com/beonux/beonux-qr) | QR codes, as a Rust library. | System |
| [beonux-passkey](https://github.com/beonux/beonux-passkey) | Passkeys kept on the computer. In preparation. | System |
| [beonux-decisions](https://github.com/beonux/beonux-decisions) | The rules for updates and for going back, with their proofs. | System |
| [beonux-upgrade](https://github.com/beonux/beonux-upgrade) | Updates: look for one, try it, keep it or go back. | Maintenance |
| [beonux-recovery](https://github.com/beonux/beonux-recovery) | Tools that repair a computer that does not start. | Maintenance |
| [beonux-press](https://github.com/beonux/beonux-press) | Pictures, artwork and facts for reviewers. | Project |
| [beonux-inventory](https://github.com/beonux/beonux-inventory) | Search everything that Beonux is made of. | System |
| [beonux-i18n](https://github.com/beonux/beonux-i18n) | The words of every translation, their style rules and one check. | Project |
| [.github](https://github.com/beonux/.github) | The page of the organisation and the rules of the community. | Project |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| Sums | Brackets, powers, square roots and percentages, in the order that school teaches | Works in the tests |
| Exact | `0.1 + 0.2` is `0.3`, and `1 ÷ 3 × 3` is `1`. A rounded answer begins with `≈` | Works in the tests |
| Units | 75 units of 12 kinds, from inches to kilowatt hours | Works in the tests |
| Earlier sums | Shown until the window closes, and one press brings a sum back | Works in the tests |
| Numbers | Points, commas and gaps as your region writes them | Works in the tests |
| Hands | Mouse, touch and keyboard, each key at least 44 by 44 pixels | Works in the tests |
| Languages | English and French | Works in the tests |
| In Beonux | From the launcher and the top bar | Works in the test images |

---

## Ecosystem comparison

Calculator is for everyday sums that are exact. For functions, graphs and money take [GNOME Calculator](https://apps.gnome.org/Calculator/) or [Qalculate!](https://qalculate.github.io/). [Coming from another calculator](docs/COMPARISON.md) says what is different. Nobody has measured it against another app.

---

## Benchmarks

| Scenario | Result | Limit | Environment |
| :--- | ---: | ---: | :--- |
| An everyday sum | 3.4 microseconds | 35 microseconds | Apple computer, 30 December 2026 |
| A key and its answer | 1.6 microseconds | 20 microseconds | Apple computer, 30 December 2026 |
| Inches in metres | 4.7 microseconds | 50 microseconds | Apple computer, 30 December 2026 |
| The square root of 2 with 40 digits | 14.3 microseconds | 150 microseconds | Apple computer, 30 December 2026 |
| 2⁹⁹⁹⁹ ÷ 3⁹⁹⁹⁹ | 4.8 milliseconds | 50 milliseconds | Apple computer, 30 December 2026 |

`make bench` fails when a limit is passed. Nobody has measured the memory of the window yet.

---

## Features

### It does not round on the way

A number is a fraction of two whole numbers of any length. Only a root that never ends is rounded, after 40 digits. When an answer had to be rounded for the window, it says so with `≈`, and the next sum still goes on with the exact number.

### It reads numbers as you write them

`1,000` is a thousand in English and one in French. A comma or point at a place where it could mean two things is not guessed: the window says that it does not fit.

### It says what is wrong

A sum without an answer says why in one sentence, such as "Nothing can be divided by zero." While a sum is not finished, the last answer waits.

---

## Configuration

There are no settings. The app follows the desktop between light and dark, and the language and region of the person.

| Keys | What they do |
| :--- | :--- |
| Enter or = | End the sum |
| Escape | Begin again |
| Ctrl, Shift and C | Copy the answer |
| Ctrl and K | Show the keys for brackets, root and power |
| Ctrl and U | Turn the answer into another unit |
| Ctrl and H | Show the earlier sums |
| Ctrl, Shift and Delete | Forget the earlier sums |
| F1 | Open the user guide |
| Ctrl and W | Close the window |
| Ctrl and Q | Close every window |

---

## Examples

The arithmetic is a library of its own:

```rust
use beonux_calculator_core::{Signs, show, work_out};

let english = Signs { point: '.', gap: ',' };
let number = work_out("1,000 ÷ 3 × 3", english).unwrap();
assert_eq!(show(&number, 15, english), ("1,000".to_owned(), false));
```

[core/tests/typed.rs](core/tests/typed.rs) has a hundred more sums with their answers.

---

## When not to use beonux-calculator

- **For money of other countries.** It never asks the internet, so it knows no exchange rates.
- **For sines, logarithms or graphs.** It has none in 0.0.1.
- **To keep sums.** They are gone when the window closes.
- **For work that cannot wait.** It is in preparation.

---

## Development

[DEVELOPMENT.md](DEVELOPMENT.md) lists each command and what it needs.

`make check` runs the lint and the tests of the arithmetic on any system. `make window` uses the app as a person would, on a screen that nobody sees; it needs Linux, GTK 4.16 or later and xvfb. `make coverage` names each piece of the arithmetic that no test reaches. `make fuzz` sends random sums and units; what it found once is tried again with every `make check`. `make lean` checks [proofs](proofs/CalculatorProofs) about a model of the fractions, written by hand from the code.

---

## Security

The app reads no file and never uses the internet. What it takes from outside is a text that a person types or pastes. The [threat model](docs/THREAT_MODEL.md) says what such a text could do, and what stops it.

Report vulnerabilities according to [`SECURITY.md`](SECURITY.md).

---

## Documentation

- [The design](docs/DESIGN.md): what must hold, and what it leaves out
- [Architecture](docs/ARCHITECTURE.md): the two parts and the way of a sum
- [Threat model](docs/THREAT_MODEL.md): what it protects against, and what not
- [Dependencies](docs/DEPENDENCIES.md): what comes from elsewhere, and why
- [Check who signed it](docs/VERIFYING.md): commits, tags and files
- [User manual](docs/USER-MANUAL.md): everything that the app does, and its keys. Also [in the Beonux handbook](https://docs.beonux.com/manuals/calculator/) from release 0.0.1 on
- [Coming from another app](docs/COMPARISON.md): how to change, and what is different
- [Decisions](docs/adr/README.md): what was decided, and why
- [Packaging](docs/packaging.md): for the maintainers of a distribution
- [Development](DEVELOPMENT.md): the commands
- [Contributing](CONTRIBUTING.md) and [support](SUPPORT.md)
- [Changelog](CHANGELOG.md)

---

## Stability guarantees

This is `0.0.1`, before its first release. What the app does may change before `1.0.0`, and the [changelog](CHANGELOG.md) says how.

---

## License

The window is under [GPL 3.0 or later](LICENSE). The arithmetic in `core` is under [MIT](LICENSES/MIT.txt) or [Apache 2.0](LICENSES/Apache-2.0.txt), as you prefer.
