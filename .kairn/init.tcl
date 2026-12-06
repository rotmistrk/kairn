# kairn project config — .kairn/init.tcl
# Tcl, run after ~/.config/kairn/init.tcl and ~/.kairn/config.tcl; what is
# set here (settings, procs, hooks, key bindings) overrides those, for
# this project. doc/example-init.tcl lists every setting.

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
