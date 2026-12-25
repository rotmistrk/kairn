# kairn-prelude.tcl — Stub declarations for kairn bridge commands.
# Loaded by rusticle-lsp via --prelude to enable validation and completion.
# Every command kairn adds to Tcl has a stub here (tests/doc_completeness.rs
# checks it); doc/tcl-reference.md has their arguments.

# Editor operations
proc editor {subcmd args} {}
# Subcommands: open save save-all close goto insert undo redo search
#   clear-highlight mark jump-mark set get-selection replace-selection
#   get-line delete-line replace-word diff-revert current-file
#   current-line current-col modified? filetype

# View/UI operations
proc view {subcmd args} {}
# Subcommands: focus message status theme zoom toggle-tree toggle-tools
#   layout

# Build/test operations
proc build {subcmd args} {}
# Subcommands: run test test-file test-at-cursor next-error prev-error

# Project-wide search: grep ?-i? ?-w? ?-F? ?-a? <pattern>
proc grep {args} {}

# LSP operations
proc lsp {subcmd args} {}
# Subcommands: hover definition references rename format start restart
#   stop timeout args env
# lsp-server <lang> <cmd ...> and lsp-disable <lang>: in a config file.
proc lsp-server {lang cmd args} {}
proc lsp-disable {lang} {}

# Git operations
proc git {subcmd args} {}
# Subcommands: stage unstage untrack commit blame noblame log diff base

# Todo operations
proc todo {subcmd args} {}
# Subcommands: add remove complete toggle-important edit swap promote
#   demote list

# Split/pane operations
proc split {subcmd args} {}
# Subcommands: vsplit hsplit close focus open direction linked
#   vertical horizontal only

# Key bindings
proc keymap {subcmd args} {}
# Subcommands: bind unbind prefix list actions classes

# What the status bar shows of the key bindings
proc statusbar {subcmd args} {}
# Subcommands: show hide list clear paging verbosity

# Event hooks
proc hook {subcmd args} {}
# Subcommands: add remove list

# MCP tool permissions: mcp-permission <tool>|*read|*write allow|confirm|deny
proc mcp-permission {tool permission} {}

# Scan limits per root pattern (:help scan)
proc scan {subcmd args} {}
# Subcommands: set add del reset show groups

# System/environment
proc system {subcmd args} {}
# Subcommands: exec env set-env root-dir roots add-root remove-root
#   home-dir platform user hostname short-pwd busy clipboard-get
#   clipboard-set
