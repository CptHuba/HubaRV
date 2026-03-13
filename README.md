# HubaRV

A RISC-V RV32 emulator written in Rust. Work in progress.

Loads ELF32 binaries and flat binaries, runs them on a simulated RV32 core with a flat DRAM model. Currently passes all 42 official `rv32ui-p` ISA tests.

## Status

| Extension | Description | Status |
|-----------|-------------|--------|
| RV32I | Base integer ISA | complete |
| Zicsr | CSR read/write + MRET | complete |
| RV32M | Multiply / divide | decode done, execute todo |
| RV32A | Atomics (AMO + LR/SC) | decode done, execute todo |
| RV32F | Single-precision float | decode done, execute todo |

## Build

Requires Rust (stable).

```bash
cargo build
```

## Usage

```bash
./target/debug/hubarv <elf-or-flat-binary>
```

ELF files are detected by magic bytes and loaded via the ELF loader. Raw flat binaries are loaded at `0x80000000`.

Syscalls handled: `write` (fd, buf, len) and `exit` (Linux ECALL ABI).

## Testing

```bash
cargo build

for t in tests/rv32ui/*; do ./target/debug/hubarv "$t" 2>&1; echo "$(basename $t)"; done
for t in tests/rv32um/*; do ./target/debug/hubarv "$t" 2>&1; echo "$(basename $t)"; done
for t in tests/rv32ua/*; do ./target/debug/hubarv "$t" 2>&1; echo "$(basename $t)"; done
for t in tests/rv32uf/*; do ./target/debug/hubarv "$t" 2>&1; echo "$(basename $t)"; done
```

`PASS` on stderr = test passed. `FAIL (test case N)` = test N failed.

Test binaries are from the [riscv-tests](https://github.com/riscv-software-src/riscv-tests) suite, built with `XLEN=32` targeting physical memory (`-p-` variants).
