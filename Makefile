.PHONY: licences app install uninstall check window test bench fuzz coverage lean complexity dependencies quick verify-install

DESTDIR ?=
PREFIX ?= /usr

app:
	@cargo build --release --locked -p beonux-calculator

install: app
	@install -Dm0755 target/release/beonux-calculator "$(DESTDIR)$(PREFIX)/bin/beonux-calculator"
	@install -Dm0644 share/org.beonux.Calculator.desktop "$(DESTDIR)$(PREFIX)/share/applications/org.beonux.Calculator.desktop"
	@install -Dm0644 man/beonux-calculator.1 "$(DESTDIR)$(PREFIX)/share/man/man1/beonux-calculator.1"
	@install -Dm0644 docs/USER-MANUAL.md "$(DESTDIR)$(PREFIX)/share/doc/beonux-calculator/USER-MANUAL.md"
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/licenses/beonux-calculator" LICENSES/GPL-3.0-or-later.txt LICENSES/MIT.txt LICENSES/Apache-2.0.txt
	@install -Dm0644 completions/beonux-calculator.bash "$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-calculator"
	@install -Dm0644 completions/beonux-calculator.fish "$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-calculator.fish"
	@install -Dm0644 completions/_beonux-calculator "$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-calculator"

uninstall:
	@rm -f "$(DESTDIR)$(PREFIX)/bin/beonux-calculator" \
		"$(DESTDIR)$(PREFIX)/share/applications/org.beonux.Calculator.desktop" \
		"$(DESTDIR)$(PREFIX)/share/man/man1/beonux-calculator.1" \
		"$(DESTDIR)$(PREFIX)/share/doc/beonux-calculator/USER-MANUAL.md" \
		"$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-calculator" \
		"$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-calculator.fish" \
		"$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-calculator"
	@rm -f "$(DESTDIR)$(PREFIX)/share/licenses/beonux-calculator/GPL-3.0-or-later.txt" \
		"$(DESTDIR)$(PREFIX)/share/licenses/beonux-calculator/MIT.txt" \
		"$(DESTDIR)$(PREFIX)/share/licenses/beonux-calculator/Apache-2.0.txt"
	@# A folder goes only when it is empty: what somebody else put there stays.
	@rmdir "$(DESTDIR)$(PREFIX)/share/licenses/beonux-calculator" 2>/dev/null || true
	@rmdir "$(DESTDIR)$(PREFIX)/share/doc/beonux-calculator" 2>/dev/null || true

# What is installed, the manual page against the help of the program, and that nothing is left behind.
verify-install:
	@rm -rf target/stage
	@$(MAKE) --no-print-directory install DESTDIR="$(CURDIR)/target/stage" PREFIX=/usr
	@python3 -I scripts/check_install.py target/stage
	@python3 -I scripts/check_manual.py man/beonux-calculator.1 target/stage/usr/bin/beonux-calculator --help-all
	@python3 -I scripts/check_completions.py target/stage/usr/bin/beonux-calculator
	@home=$$(mktemp -d); trap 'rm -rf "$$home"' EXIT; \
		out=$$(HOME="$$home" XDG_DATA_HOME="$$home/data" XDG_CONFIG_HOME="$$home/config" XDG_STATE_HOME="$$home/state" XDG_CACHE_HOME="$$home/cache" LC_ALL=C.UTF-8 target/stage/usr/bin/beonux-calculator sum "12.5 * 4"); \
		test "$$out" = "50" && \
		test -z "$$(find "$$home" -mindepth 1)"
	@touch target/stage/usr/share/licenses/beonux-calculator/of-somebody-else
	@$(MAKE) --no-print-directory uninstall DESTDIR="$(CURDIR)/target/stage" PREFIX=/usr
	@rm target/stage/usr/share/licenses/beonux-calculator/of-somebody-else # it stayed, or this fails
	@$(MAKE) --no-print-directory uninstall DESTDIR="$(CURDIR)/target/stage" PREFIX=/usr
	@python3 -I scripts/check_install.py target/stage --gone
	@test ! -e target/stage/usr/share/licenses/beonux-calculator

# What takes a second, before each commit.
quick:
	@cargo fmt --all --check
	@python3 scripts/check_names.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_form.py
	@python3 -I scripts/check_versions.py
	@python3 -I scripts/dependency_check.py

check: dependencies
	@python3 scripts/check_names.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_versions.py
	@python3 scripts/check_unsafe.py
	@python3 -B -m unittest discover -q -s tests
	@cargo fmt --all --check
	@cargo fmt --manifest-path fuzz/Cargo.toml -- --check
	@cargo clippy --locked --all-targets -- -D warnings
	@cargo clippy --manifest-path fuzz/Cargo.toml --locked -- -D warnings
	@cargo test --locked

# The window. Needs Linux, GTK 4.16 or later and xvfb, for a screen that nobody sees.
window:
	@cargo clippy --locked -p beonux-calculator --all-targets -- -D warnings
	@GDK_BACKEND=x11 GSK_RENDERER=cairo GSETTINGS_BACKEND=memory GTK_A11Y=none LC_ALL=C.UTF-8 \
		xvfb-run -a cargo test --locked -p beonux-calculator

test: check

# Each benchmark has a limit and fails above it.
bench:
	@cargo bench --locked --bench sums

# Fails when a region of the code never runs in a test. Needs the llvm-tools of Rust (rustup component add llvm-tools).
coverage:
	@python3 scripts/coverage_rust.py beonux-calculator-core

# Random sums and units. Needs cargo-fuzz and nightly Rust. `make check` replays what was found.
fuzz:
	@for target in typed units; do \
		cargo +nightly fuzz run -a $$target -- -max_total_time=20 -max_len=1500 -timeout=5 || exit 1; \
	done

lean:
	@! grep -rnwE "sorry|admit|axiom|native_decide" proofs --include="*.lean" --exclude-dir=.lake
	@PATH="$$HOME/.elan/bin:$$PATH" bash -c "cd proofs && lake build"

# It needs rust-code-analysis-cli 0.0.25.
complexity:
	@python3 -I scripts/complexity_check.py

# Each package from elsewhere has a reason in docs/DEPENDENCIES.md, and the lock files name no more than before.
dependencies:
	@python3 -I scripts/dependency_check.py

# Every file names its licence. It needs reuse 6.3.0.
licences:
	@reuse lint --quiet
