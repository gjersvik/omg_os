# OmgOS
As toy rust Unikernel for RISC-V 64.

Warning this project will have some heavy works on my computer vibe. I dont know what i am doing. Learning is the point.

## Project goals
1. Have fun. 
2. Learn about the boot process. What happen between power on and main.
3. Unikernel that can run the tokio ecosystem.

## Setup developed environment.
The normal `cargo run` uses the local target for the kernel add a k. So commands are:
* `cargo check`: check code using the local environment.
* `cargo test`: test code using the local environment.
* `cargo kcheck` check the code as kernel environment.
* `cargo kbuild` build the kernel binary.
* `cargo krun` run the kernel in qemu. 

I am using zed. So change `.zed/settings.json`if you want to put rust analyzer from testing mode to kernel mode. 

### Setup rust
1. Have rust installed and working.
2. Add target: `rustup target add riscv64gc-unknown-none-elf`
3. (Optional) Install cargo-binutil for objdump: `cargo install cargo-binutils`
   * Llvm tools was already installed if not: `rustup component add llvm-tools`
4. `cargo kbuild` should just work. `cargo krun` require Qemu.

### Install QEMU 

I am running Mint Cinnamon linux.

1. Install Qemu `sudo apt install qemu-system-misc`
2. `cargo krun` should work now. 
3. To quit pres ctrl+a then x in rapid succession.

### Setup debugging.
I am using the zed editor. See <.zed/debug.json> for details.

1. Install gdb-multiarch: `sudo apt install gdb-multiarch`
2. You need to start the OS. If you use `cargo krun -- -S` it will pause at start. 
3. Use the **QEMU RISC-V: Debug** config
4. You can terminate from debugger.

## Testing 
Unit test run on the local target environment. Code in the riscv module is ignored. We use the best practices in dependency injection so as much code as possible testable this way.

Testing a kernel is weird. As there is outside environment for the test runner. So the plan is to self test as we boot. Make very sure that the system is as we expect and the code works. Even if that makes the boot slower. 

We might add a verification feature if it grows out of hand. 

There are tools that let you do this. Using the debugger as the embedded runner. But none of them spoke to me.

## The Journey 

For now its only notes. There if I want to create a blog or talk in the future.

1. [Hello world is not that easy](./journey/hello_world.md)
2. [Console and the mother of all bugs](./journey/the_bug.md)
3. [One do not simply test kernels](./journey/testing.md)
