# kairn project config — .kairn/init.tcl
# Tcl, run after ~/.config/kairn/init.tcl and ~/.kairn/config.tcl. Procs,
# hooks, key bindings and status bar entries made here are live. Settings
# (`set editor.tabstop 4`, `set kiro.cmd ...`) are read from
# ~/.config/kairn/init.tcl only; setting them here has no effect.

# ─── Build Commands ──────────────────────────────────────────────────────────
# Auto-detected from Cargo.toml / Makefile / package.json. To override for
# this project, define a proc (return "" to keep the detected command):
# proc build-command {} { return "cargo build --workspace" }
# proc test-command {} { return "cargo test --workspace" }
# proc run-command {} { return "cargo run" }

# ─── Hooks ───────────────────────────────────────────────────────────────────
# hook add file-save { build run }

# ─── Key Bindings ────────────────────────────────────────────────────────────
# keymap bind global C-b {build run}

# ─── LSP ─────────────────────────────────────────────────────────────────────
# Environment for this project's language server, set as it starts:
# hook add lsp-start -filter rust {
#     lsp env rust CARGO_TARGET_DIR "/tmp/kairn-target"
# }
