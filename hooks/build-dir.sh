#!/bin/bash
# Point ./target at a build directory outside the checkout, so build output
# never lands in the project's partition (and its backups).
#
# The directory is $BUILD_ROOT/<package>/<checkout>, BUILD_ROOT defaulting
# to ${TMPDIR:-/tmp}/build: e.g. /tmp/build/kairn/f4. Where it lives is local
# setup (set BUILD_ROOT, or TMPDIR, in your environment); nothing of it is
# in git. A second checkout with the same directory name gets its parent's
# name too (/tmp/build/txv/kairn-txv). The directory is created when it is
# missing (after a reboot empties /tmp), so run this before cargo; make and
# the pre-commit hook do.
#
# Usage: build-dir.sh [PROJECT]: the directory holding Cargo.toml and
# target (default: the checkout this script is in).
# Prints the build directory. A real ./target directory is left alone with a
# warning: delete it to move the build out.
set -euo pipefail

if [ $# -gt 0 ]; then
    root=$(cd "$1" && pwd)
else
    root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
fi
build_root=${BUILD_ROOT:-${TMPDIR:-/tmp}/build}
package=$(awk '/^\[package\]/ { inside = 1; next }
               /^\[/ { inside = 0 }
               inside && /^name *=/ { gsub(/.*= *"|".*/, ""); print; exit }' "$root/Cargo.toml")
package=${package:-$(basename "$root")}

dir="$build_root/$package/$(basename "$root")"
if [ -f "$dir/.checkout" ] && [ "$(cat "$dir/.checkout")" != "$root" ]; then
    dir="$build_root/$package/$(basename "$(dirname "$root")")-$(basename "$root")"
fi
mkdir -p "$dir"
echo "$root" > "$dir/.checkout"

link="$root/target"
if [ -L "$link" ]; then
    [ "$(readlink "$link")" = "$dir" ] || ln -sfn "$dir" "$link"
elif [ -e "$link" ]; then
    echo "build-dir: $link is a real directory; delete it to build in $dir" >&2
else
    ln -s "$dir" "$link"
fi
echo "$dir"
