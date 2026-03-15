#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
VENV="$SCRIPT_DIR/.venv"
ARCH_TEST="$SCRIPT_DIR/riscv-arch-test/riscv-test-suite"
CONFIG="$SCRIPT_DIR/config.ini"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BOLD='\033[1m'
RESET='\033[0m'

ALL_SUITES=(I M A F)

if [ $# -gt 0 ]; then
    SUITES=("$@")
else
    SUITES=("${ALL_SUITES[@]}")
fi

if [ ! -d "$VENV" ]; then
    echo -e "${RED}venv not found at $VENV${RESET}"
    exit 1
fi

if [ ! -d "$ARCH_TEST" ]; then
    echo -e "${RED}riscv-arch-test not found${RESET}"
    exit 1
fi

cargo build --release 2>&1 | grep -E "^error" || true

source "$VENV/bin/activate"
export PATH="$HOME/.local/bin:$PATH"

total_pass=0
total_fail=0
total_tests=0
failed_tests=()

for suite in "${SUITES[@]}"; do
    suite_dir="$ARCH_TEST/rv32i_m/$suite"
    if [ ! -d "$suite_dir" ]; then
        echo -e "${YELLOW}suite '$suite' not found, skipping${RESET}"
        continue
    fi

    echo ""
    echo -e "${BOLD}[$suite]${RESET}"

    work_dir="$SCRIPT_DIR/riscof_work"
    rm -rf "$work_dir"

    riscof run \
        --config="$CONFIG" \
        --suite="$suite_dir" \
        --env="$ARCH_TEST/env" \
        --work-dir="$work_dir" > /dev/null 2>&1 || true

    suite_pass=0
    suite_fail=0

    if [ -d "$work_dir/src" ]; then
        for test_dir in "$work_dir"/src/*/; do
            test_name=$(basename "$test_dir" | sed 's/\.S$//')

            dut_sig="$test_dir/dut/DUT-hubarv.signature"
            ref_sig="$test_dir/ref/Reference-spike.signature"

            total_tests=$((total_tests + 1))

            if [ ! -f "$dut_sig" ] || [ ! -f "$ref_sig" ]; then
                echo -e "  ${RED}x ${test_name}${RESET} (no signature)"
                suite_fail=$((suite_fail + 1))
                total_fail=$((total_fail + 1))
                failed_tests+=("$suite/$test_name")
            elif diff -q "$dut_sig" "$ref_sig" > /dev/null 2>&1; then
                echo -e "  ${GREEN}+ ${test_name}${RESET}"
                suite_pass=$((suite_pass + 1))
                total_pass=$((total_pass + 1))
            else
                echo -e "  ${RED}x ${test_name}${RESET}"
                suite_fail=$((suite_fail + 1))
                total_fail=$((total_fail + 1))
                failed_tests+=("$suite/$test_name")
            fi
        done
    else
        echo -e "  ${RED}no results${RESET}"
    fi
done

echo ""
echo -e "${BOLD}${total_pass}/${total_tests} passed${RESET}"

if [ ${#failed_tests[@]} -gt 0 ]; then
    for t in "${failed_tests[@]}"; do
        echo -e "  ${RED}x $t${RESET}"
    done
fi

[ $total_fail -eq 0 ] && [ $total_pass -gt 0 ]
