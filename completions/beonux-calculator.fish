# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: GPL-3.0-or-later
complete -c beonux-calculator -f
complete -c beonux-calculator -n __fish_use_subcommand -a sum -d 'Answer a sum without a window'
complete -c beonux-calculator -l help -s h -d 'Show the options'
complete -c beonux-calculator -l help-all -d 'Show all options'
complete -c beonux-calculator -l help-gapplication -d 'Show the options that GTK adds'
