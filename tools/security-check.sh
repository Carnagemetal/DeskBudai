#!/usr/bin/env bash
# Rule-based scanners: leaked secrets, risky code, known-vulnerable crates.
# Needs: gitleaks, semgrep, cargo-audit. Runs all three, fails if any finds something.
cd "$(dirname "$0")/.." || exit 2
fail=0
echo "== Gitleaks (whole history)"
gitleaks git --redact --no-banner . || fail=1
echo "== Semgrep"
# Left out: rules that flag every use of unsafe, temp_dir, current_exe and args. A Windows
# program needs all of them, so they only bury real findings.
skip=()
for rule in unsafe-usage temp-dir current-exe args args-os; do
  skip+=(--exclude-rule "rust.lang.security.$rule.$rule")
done
semgrep scan --metrics=off --error --quiet "${skip[@]}" \
  --config p/rust --config p/javascript --config p/python --config p/github-actions . || fail=1
echo "== cargo audit"
for lock in Cargo.lock desktop/Cargo.lock deskbot-fw/Cargo.lock tools/screen-sim/Cargo.lock; do
  echo "-- $lock"
  cargo audit --quiet --file "$lock" || fail=1
done
exit $fail
