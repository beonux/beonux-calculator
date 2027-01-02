# Changelog

## [0.0.1] - Unreleased

### Highlights

* **Exact**: numbers are fractions, so 0.1 + 0.2 is 0.3, and an answer that was rounded says so.
* **Whole sums**: type or click a sum with brackets, and see the answer while you write.
* **75 units**: lengths, weights, temperatures and more, without a network.

### Changes

- An answer that never ends shows 10 digits instead of 15. One that ends within 15 digits is still shown whole.
- Custom golden-ratio symbolic icons (`π / √`, graduated ruler, counter-clockwise history clock) replace generic toolbar icons on the right, and a soft accent-tinted operator column sets `=` apart as the primary accent key while keeping WCAG AAA contrast.
- The menu behind the b ends like that of every Beonux app: the user guide, which F1 opens too, "About Calculator" with the version, the licence and the website, and "Quit Calculator".
- The keys stand in the order that people know from a phone: delete, AC, % and ÷ in the first row. The signs between two numbers have
  the colour of =. In a high window the keys keep their shape, and the sum has the room.
- The window comes also when you open the app at the moment in which it ends. Nothing came then.
- A release needs the day of its version in this file, and its tag a commit of the main branch.
- Letters follow the text size that a person chose for the desktop. Nothing is cut with the largest ones:
  the window grows a little higher.
- Symbols that the icons of another desktop do not have are shown by a similar one.
- The window comes after a second where the portal of the desktop does not answer. It did not come at all there.
- Quiet text by night and the accent by day are a shade clearer, so words reach 7 to 1 under the pointer too.
- The sign that deletes the last figure is as large as the figures, and grows with them.
- `make uninstall` takes away each file by its name, and a folder only when it is empty.
- A release has its list of parts as CycloneDX too, beside SPDX. Tests hold the text of a release, both lists and the form of the pages.
- [COMPARISON.md](docs/COMPARISON.md) has the steps for people who come from another calculator, and from bc.
- Every function is within the limits of the standards: 10 known places over one are gone. The division of long numbers
  is in smaller steps.
- CI checks the form of every page.
- A release is described in the layout of the organisation: highlights, changes, checksums. Each package is built, installed,
  used and taken away on Debian, Ubuntu, Fedora and Arch Linux before a release.
- `KEYS.asc` has the owner's keys, and `docs/VERIFYING.md` says how to check a commit, a tag and a file with them.
- bash, fish and zsh offer the options on Tab.
- A [user manual](docs/USER-MANUAL.md), a manual page, the [decisions](docs/adr/README.md), and recipes for Arch, Debian and Ubuntu.
- `beonux-calculator sum` writes `≈` before an answer that was rounded, as the window does. It was missing there, and in the top bar.
- `docs/DEPENDENCIES.md` gives the reason for each package from elsewhere, and `make dependencies` fails when one has none. A security
  report gets an answer within 14 days.
- A [page](docs/packaging.md) for those who package the app for a distribution.
- Going on with an answer closes the brackets that were still open: `1-(5` and then `× 3` is −12.
- Buttons, fields, choices and switches are the ones that all apps of Beonux share, as `docs/CONTROLS.md` of beonux-common says.
- `beonux-calculator sum "12.5 * 4"` prints the answer without a window. The top bar of Beonux asks this way.
- A calculator for whole sums, with exact answers, 75 units, the earlier sums of the window, and keys for mouse, touch and
  keyboard. In light and dark, in English and French.
