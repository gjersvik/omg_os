# Planed memory system

The top level memory system lays out physical memory into 2 MiB clunks (Mega page). That get one or more role.
Most system in the kernel only need to care about the virtual memory. But the once that do can request physical mega page of memory. There is no return once its allocates it have that role forever. And the page system will fail if there are no more mega pages. 

## Virtual Memory
I plan to use the Sv39 mode giving me 512 GiB virtual memory to play around with. We give out table in GiB chunks for roles. So we have 512 chunks to play with from 1 to 512.

* 1 - 2 Hardware. 0x0 - 0x7FFF FFFF Used for memory mapped devices. Owned by the RISC Hardware.
* 3 Kernel. 0x8000 0000 - 0x8FFF FFFF The kernel code and static memory. Owned by the Linker.
* 255 Stack. 0x3F 0000 0000 - 0x3F FFFF FFFF. The stack on RISC V grow downwards.
* 256 - 512 Heap. 0x40 0000 0000 - 7F FFFF FFFF Heap. 

### The stack section.
The stack is continues aria of virtual memory. Graded by two invalid Mega pages. Stack overflow and underflow. In RISC-V the stack grow downward toward zero.
* 0x3F FD00 0000 is a trap page. Underflow.
* 0x3F FB00 0000 is mapped to memory.
* 0x3F FA00 0000 is a trap page. Overflow.

This mean the stack pointer is always. 0x3F FCFF FFFF

## Physical memory.

