# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: GPL-3.0-or-later
# Cargo strips the programs, so there is nothing for a package of symbols.
%global debug_package %{nil}

Name:           beonux-calculator
Version:        0.0.1
Release:        1%{?dist}
Summary:        A calculator that takes a whole sum and does not round on the way
License:        GPL-3.0-or-later AND (MIT OR Apache-2.0)
URL:            https://github.com/beonux/beonux-calculator
Source0:        %{url}/releases/download/v%{version}/%{name}-%{version}.tar.gz
Source1:        %{url}/releases/download/v%{version}/%{name}-%{version}-crates.tar.gz
ExclusiveArch:  x86_64 aarch64

BuildRequires:  cargo >= 1.92
BuildRequires:  gcc
BuildRequires:  make
BuildRequires:  python3
BuildRequires:  pkgconfig(gtk4) >= 4.16

%description
Calculator works out a whole sum while it is typed, with exact fractions, and
turns 75 units into each other. A command gives the same answer to other
programs.

%prep
%setup -q
# The crates come after the source, because both bring a .cargo/config.toml.
tar -C .. -xf %{SOURCE1}

%build
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make app PREFIX=%{_prefix}

%check
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
cargo test --frozen

%install
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make install PREFIX=%{_prefix} DESTDIR=%{buildroot}
# Most crates ask that their licence goes along with the program.
python3 -I scripts/crate_licences.py > %{buildroot}%{_datadir}/licenses/%{name}/crates.txt

%files
%license %{_datadir}/licenses/%{name}
%{_bindir}/beonux-calculator
%{_datadir}/applications/org.beonux.Calculator.desktop
%{_datadir}/bash-completion/completions/beonux-calculator
%dir %{_docdir}/%{name}
%{_docdir}/%{name}/USER-MANUAL.md
%{_datadir}/fish/vendor_completions.d/beonux-calculator.fish
%{_mandir}/man1/beonux-calculator.1*
%{_datadir}/zsh/site-functions/_beonux-calculator

%changelog
* Thu Dec 31 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com> - 0.0.1-1
- First package. It is not released yet.
