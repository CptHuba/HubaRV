mod bus;
mod cpu;
mod elf;

use bus::{Bus, DRAM_BASE};
use cpu::{Cpu, Exception};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <elf-or-binary>", args[0]);
        std::process::exit(1);
    }

    let data = std::fs::read(&args[1]).unwrap_or_else(|e| {
        eprintln!("Failed to read {}: {}", args[1], e);
        std::process::exit(1);
    });

    let mut bus = Bus::new(vec![]);
    let is_elf = data.len() >= 4 && &data[0..4] == b"\x7fELF";

    let (entry, tohost_addr) = if is_elf {
        let info = elf::load(&data, &mut bus).unwrap_or_else(|e| {
            eprintln!("ELF error: {}", e);
            std::process::exit(1);
        });
        (info.entry, info.tohost_addr)
    } else {
        // Raw binary, load at DRAM_BASE, no HTIF
        bus.load_segment(DRAM_BASE, &data).unwrap_or_else(|e| {
            eprintln!("Load error: {}", e);
            std::process::exit(1);
        });
        (DRAM_BASE, None)
    };

    let mut cpu = Cpu::new(entry);

    loop {
        // HTIF check if the test wrote a result to tohost
        if let Some(tohost) = tohost_addr {
            if let Ok(val) = bus.load32(tohost) {
                if val != 0 {
                    if val == 1 {
                        eprintln!("PASS");
                        std::process::exit(0);
                    } else {
                        eprintln!("FAIL (test case {})", val >> 1);
                        std::process::exit(1);
                    }
                }
            }
        }

        match cpu.step(&mut bus) {
            Ok(()) => {}

            Err(Exception::Ecall) => {
                let syscall = cpu.reg(17); // a7
                match syscall {
                    93 => {
                        // exit(code)
                        let code = cpu.reg(10) as i32; // a0
                        std::process::exit(code);
                    }
                    64 => {
                        // write(fd, buf, len)
                        let buf = cpu.reg(11); // a1
                        let len = cpu.reg(12); // a2
                        for i in 0..len {
                            match bus.load8(buf + i) {
                                Ok(b) => print!("{}", b as char),
                                Err(_) => break,
                            }
                        }
                        cpu.set_reg(10, len); // return bytes written
                        cpu.pc = cpu.pc.wrapping_add(4); // advance past ecall
                    }
                    n => {
                        eprintln!("Unhandled ECALL a7={}", n);
                        std::process::exit(1);
                    }
                }
            }

            Err(Exception::Ebreak) => {
                eprintln!("EBREAK at pc=0x{:08x}", cpu.pc);
                break;
            }

            Err(Exception::IllegalInstruction(raw)) => {
                eprintln!("Illegal instruction 0x{:08x} at pc=0x{:08x}", raw, cpu.pc);
                std::process::exit(1);
            }

            Err(Exception::LoadAccessFault(addr)) => {
                eprintln!(
                    "Load access fault at addr=0x{:08x} pc=0x{:08x}",
                    addr, cpu.pc
                );
                std::process::exit(1);
            }

            Err(Exception::StoreAccessFault(addr)) => {
                eprintln!(
                    "Store access fault at addr=0x{:08x} pc=0x{:08x}",
                    addr, cpu.pc
                );
                std::process::exit(1);
            }
        }
    }
}
