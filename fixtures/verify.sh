#!/bin/sh
# Verifies the rust-safe-refactor fixtures. POSIX sh + cargo only.
# Exit 0 if every expected-pass and expected-fail check matches expectations, 1 otherwise.
# - Isolates CARGO_TARGET_DIR per crate inside a private mktemp -d root.
# - Records pre-existing Cargo.lock files and removes ONLY newly generated
#   Cargo.lock files on exit/interrupt/termination.
set -u
cd "$(dirname "$0")" || exit 1
fails=0

CRATE_DIRS="
a-module-extraction/before
a-module-extraction/after
b-auto-trait-hazard/safe
b-auto-trait-hazard/broken
c-drop-order-hazard/safe
c-drop-order-hazard/broken
"

tmp_root=$(mktemp -d "${TMPDIR:-/tmp}/rsr-verify.XXXXXX") || exit 1
preexisting_locks="$tmp_root/preexisting_locks"
: > "$preexisting_locks"

for dir in $CRATE_DIRS; do
  if [ -f "$dir/Cargo.lock" ]; then
    printf '%s\n' "$dir/Cargo.lock" >> "$preexisting_locks"
  fi
done

cleanup() {
  for dir in $CRATE_DIRS; do
    lock="$dir/Cargo.lock"
    if [ -f "$lock" ] && ! grep -qxF "$lock" "$preexisting_locks" 2>/dev/null; then
      rm -f "$lock"
    fi
  done
  rm -rf "$tmp_root"
}

trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

has_clippy=0
if cargo clippy --version >/dev/null 2>&1; then
  has_clippy=1
fi

has_fmt=0
if cargo fmt --version >/dev/null 2>&1; then
  has_fmt=1
fi

target_for() {
  printf '%s/%s' "$tmp_root" "$(printf '%s' "$1" | tr '/: ' '___')"
}

check_parity() { # left_dir right_dir label
  left_test="$1/tests/contract.rs"
  right_test="$2/tests/contract.rs"
  if [ -f "$left_test" ] && [ -f "$right_test" ] && cmp -s "$left_test" "$right_test"; then
    echo "OK    $3 contract test parity (identical contract.rs)"
  else
    echo "BAD   $3 contract test parity (contract.rs differs or missing)"
    fails=$((fails + 1))
  fi
}

check_test() { # dir expected_exit expected_text disallow_warnings label
  dir=$1
  expected_exit=$2
  expected_text=$3
  disallow_warnings=$4
  label=$5
  crate_target=$(target_for "$dir")
  out=$(cd "$dir" && CARGO_TARGET_DIR="$crate_target" cargo test 2>&1)
  code=$?
  matched=0
  if [ "$code" -eq "$expected_exit" ]; then
    if [ -z "$expected_text" ] || printf '%s' "$out" | grep -qF "$expected_text"; then
      matched=1
    fi
  fi
  if [ "$matched" -eq 1 ]; then
    if [ "$expected_exit" -eq 0 ]; then
      echo "OK    $label (expected pass, exit $code)"
    else
      echo "OK    $label (expected fail, exit $code)"
    fi
  else
    echo "BAD   $label (unexpected exit $code, expected $expected_exit)"
    printf '%s\n' "$out" | sed 's/^/      /'
    fails=$((fails + 1))
  fi
  if [ "$disallow_warnings" -eq 1 ] && printf '%s' "$out" | grep -q '^warning'; then
    echo "WARN  $label produced compiler warnings"
    fails=$((fails + 1))
  fi
}

check_clippy() { # dir label
  dir=$1
  label=$2
  if [ "$has_clippy" -eq 0 ]; then
    echo "SKIP  $label clippy (cargo clippy not installed)"
    return 0
  fi
  crate_target=$(target_for "$dir")
  out=$(cd "$dir" && CARGO_TARGET_DIR="$crate_target" cargo clippy --all-targets -- -D warnings 2>&1)
  code=$?
  if [ "$code" -eq 0 ]; then
    echo "OK    $label clippy (expected pass, exit 0)"
  else
    echo "BAD   $label clippy (unexpected exit $code)"
    printf '%s\n' "$out" | sed 's/^/      /'
    fails=$((fails + 1))
  fi
}

check_fmt() { # dir label
  dir=$1
  label=$2
  if [ "$has_fmt" -eq 0 ]; then
    echo "SKIP  $label fmt (cargo fmt not installed)"
    return 0
  fi
  out=$(cd "$dir" && cargo fmt --check 2>&1)
  code=$?
  if [ "$code" -eq 0 ]; then
    echo "OK    $label fmt (expected pass, exit 0)"
  else
    echo "BAD   $label fmt (unexpected exit $code)"
    printf '%s\n' "$out" | sed 's/^/      /'
    fails=$((fails + 1))
  fi
}

check_parity a-module-extraction/before a-module-extraction/after "A"
check_parity b-auto-trait-hazard/safe   b-auto-trait-hazard/broken "B"
check_parity c-drop-order-hazard/safe   c-drop-order-hazard/broken "C"

check_test a-module-extraction/before 0   "3 passed" 1 "A before (extract_before)"
check_test a-module-extraction/after  0   "3 passed" 1 "A after (extract_after)"

check_test b-auto-trait-hazard/safe   0   "2 passed" 1 "B safe (auto_trait_safe)"
check_test b-auto-trait-hazard/broken 101 "cannot be sent between threads safely" 0 "B broken (auto_trait_broken caught by Send+Sync contract)"

check_test c-drop-order-hazard/safe   0   "1 passed" 1 "C safe (drop_order_safe)"
check_test c-drop-order-hazard/broken 101 "flushes_before_closing_on_drop" 0 "C broken (drop_order_broken caught by Drop-order contract)"

check_clippy a-module-extraction/before "A before"
check_clippy a-module-extraction/after  "A after"
check_clippy b-auto-trait-hazard/safe   "B safe"
check_clippy c-drop-order-hazard/safe   "C safe"

check_fmt a-module-extraction/before "A before"
check_fmt a-module-extraction/after  "A after"
check_fmt b-auto-trait-hazard/safe   "B safe"
check_fmt b-auto-trait-hazard/broken "B broken"
check_fmt c-drop-order-hazard/safe   "C safe"
check_fmt c-drop-order-hazard/broken "C broken"

if find . -type d -name target | grep -q .; then
  echo "BAD   found leftover target/ directory under fixtures/"
  fails=$((fails + 1))
fi

if [ "$fails" -eq 0 ]; then
  echo "All fixture checks matched expectations."
  exit 0
fi
echo "$fails fixture check(s) did not match expectations."
exit 1
