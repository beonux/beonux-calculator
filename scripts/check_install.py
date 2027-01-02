# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Check an installation: the files that belong there and no others. `--gone` checks that none is left."""

import sys
from pathlib import Path

WANTED = {
    "usr/bin/beonux-calculator",
    "usr/share/applications/org.beonux.Calculator.desktop",
    "usr/share/bash-completion/completions/beonux-calculator",
    "usr/share/doc/beonux-calculator/USER-MANUAL.md",
    "usr/share/fish/vendor_completions.d/beonux-calculator.fish",
    "usr/share/licenses/beonux-calculator/Apache-2.0.txt",
    "usr/share/licenses/beonux-calculator/GPL-3.0-or-later.txt",
    "usr/share/licenses/beonux-calculator/MIT.txt",
    "usr/share/man/man1/beonux-calculator.1",
    "usr/share/zsh/site-functions/_beonux-calculator",
}

stage = Path(sys.argv[1])
wanted = set() if "--gone" in sys.argv else WANTED
found = {str(path.relative_to(stage)) for path in stage.rglob("*") if path.is_file()}
if found != wanted:
    raise SystemExit(f"installation: missing {sorted(wanted - found)}, not expected {sorted(found - wanted)}")
print(f"installation: {len(found)} files, as there should be")
