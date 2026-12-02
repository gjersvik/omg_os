# One do not simply test kernels

* Kernels are by there nature hard to test. They have no outside to test. They own the entire computer.
* So testing kernels is all about trade offs. Something have to give. 
* I decide to do as much testing as possible on the host computer.
  * Having so that as much code as possible hardware agnostic.
  * And use dependency injection and other tricks to make most code be independent of environment.
  * Have a riscv module for all the code that only works in qemu.
* For the rest I plan to have the kernel be extremely paranoid.
  * Run test like code as part of boot. And bail early if anything is amiss.
* Rust don't really like multi target project so i ended up:
  * Having aliased commands like krun, kcheck and krun for kernel mode.
  * Leaving the unchanged commands for test mode.
  * Rust analyse need to manual settings change. Added a .zed/settings.json. With single uncommented line to set rust analyzer in kernel mode.
