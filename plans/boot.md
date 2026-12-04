# Planed boot system / notes.

The boot sequence have some overarching phases.

1. Compile time. See `src/riscv/statics.rs` and `link.ld`
2. Machine mode. See `src/riscv/boot.rs`
3. Kernel start. See `src/riscv/main.rs` (Dont exist yet.)
4. App start. See `src/main.rs` (Nothing there yet)

## Machine to Supervisor mode

Before issuing `mret` to drop from M-mode to S-mode, you need to:

1. **Configure PMP** — Set `pmpcfg0` to `0xF` (NAPOT + RWX) and `pmpaddr0` to cover the full address space. Without this, S-mode gets an access-fault immediately on the first memory access (especially on newer QEMU where PMP is enabled by default).

2. **Set `mepc`** — Point it at the address where S-mode execution should begin (e.g., your Rust `main` symbol).

3. **Set `mstatus.MPP` to `01`** — This tells `mret` which privilege level to return to. Clear the MPP bits, then set bit 11: `mstatus |= (1 << 11)`.

4. **Delegate traps** — Write to `medeleg` (e.g., `0xFFFF` or at minimum bit 8 for U-mode ecall) and `mideleg` (e.g., `1 << 5` for S-timer) so S-mode can handle its own exceptions and interrupts without bouncing back to M-mode.

5. **Zero `satp`** — Ensures the MMU is off (identity mapping) unless you've already set up page tables.

6. **Set `mtvec`** — Point it at your M-mode trap handler for anything S-mode can't handle (e.g., M-mode interrupts you didn't delegate).

Then execute `mret`.

### Proposed ASM:
```asm
# 1. PMP: allow S-mode everything in DRAM
li   t0, 0x3FFFFFFFFFFFFF
csrw pmpaddr0, t0
li   t1, 0x1F
csrw pmpcfg0, t1

# 2. Enable MMU: point satp at your pre-built page table
li   t0, 0x80001000 >> 12      # PPN of root table
ori  t0, t0, 8                 # Sv39 mode
csrw satp, t0

# 3. Delegate traps (at minimum: ecall from S/U, page faults, access faults)
li   t0, 0x0000B500            # bits 0,1,2,3,5,7,8,9,12 (S-mode traps)
csrw medeleg, t0
li   t0, 0x00002222            # S-timer, S-software, S-external
csrw mideleg, t0

# 4. Set mepc to your S-mode entry point
la   t0, s_mode_main
csrw mepc, t0

# 5. Set MPP = S-mode (bits 12:11 of mstatus = 01)
li   t0, 0x1800
csrs mstatus, t0

# 6. Set mtvec to your M-mode trap handler (for non-delegated traps)
la   t0, m_trap_handler
csrw mtvec, t0

# 7. Go
mret
```
