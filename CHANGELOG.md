# Changelog

## [0.0.1] - Unreleased

- A [user manual](docs/USER-MANUAL.md), a manual page, the [decisions](docs/adr/README.md), and recipes for Arch, Debian and Ubuntu.
- `beonux-calculator sum` writes `≈` before an answer that was rounded, as the window does. It was missing there, and in the top bar.
- `docs/DEPENDENCIES.md` gives the reason for each package from elsewhere, and `make dependencies` fails when one has none. A security
  report gets an answer within 14 days.
- `make uninstall`, and a [page](docs/packaging.md) for those who package the app for a distribution.
- Going on with an answer closes the brackets that were still open: `1-(5` and then `× 3` is −12.
- Buttons, fields, choices and switches are the ones that all apps of Beonux share, as `docs/CONTROLS.md` of beonux-common says.
- `beonux-calculator sum "12.5 * 4"` prints the answer without a window. The top bar of Beonux asks this way.
- A calculator for whole sums, with exact answers, 75 units, the earlier sums of the window, and keys for mouse, touch and
  keyboard. In light and dark, in English and French.
