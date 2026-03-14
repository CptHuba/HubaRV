# HubaRV

A RISC-V RV32 emulator written in Rust. Work in progress.

Loads ELF32 binaries and flat binaries, runs them on a simulated RV32 core with a flat DRAM model.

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

Uses [RISCOF](https://github.com/riscv-software-src/riscof) with [Spike](https://github.com/riscv-software-src/riscv-isa-sim) as reference model.

### Setup

```bash
python3 -m venv .venv
source .venv/bin/activate
pip install riscof
riscof arch-test --clone
```

Spike must be installed and on `PATH` (see `config.ini` for the configured path).

### Run tests

```bash
./run_tests.sh        # run all enabled suites
./run_tests.sh I      # run a specific suite
./run_tests.sh I M    # run multiple suites
```
