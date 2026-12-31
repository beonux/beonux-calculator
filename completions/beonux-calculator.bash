# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: GPL-3.0-or-later
_beonux_calculator() {
    COMPREPLY=()
    local word=${COMP_WORDS[COMP_CWORD]}
    mapfile -t COMPREPLY < <(compgen -W 'sum -h --help --help-all --help-gapplication' -- "$word")
}
complete -F _beonux_calculator beonux-calculator
