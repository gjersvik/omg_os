# Planed memory system

The top level memory system lays out physical memory into 2 MiB clunks (Mega page). That get one or more role.

Most system in the kernel only need to care about the virtual memory. But the once that do can request physical mega page of memory. There is no return once its allocates it have that role forever. And the page system will fail if there are no more mega pages. 

As this is Unikernel there will be one heap. And every core gets there own stack. At lest for what the core system cares about. 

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
I am running on QEMU virt hardware. They have a simplistic device layout. This mean pycial memory is very simple. It control the first 2 GiB of address. Ram starts at 0x8000 0000 for however much i have asked for. 

So here the layout is simple. The actual ram is split into mega pages. And the linker define how much of that it have taken. The rest are just pages ready to get a role as needed. 

The memory system maintain at byte map over all the pages of its current role.
* Unknown: The page nature is not known at this time. Used while booting.
* Invalid: There is no memory behind the page. The byte map is based on max memory not current.
* Code: The kernel code and static memory.
* Free: The page is available to be assigned.
* Stack: Its used as stack for one of the cores.
* Heap: Its used as part of the heep. 
* Mapped: Its page given to another kernel module to manage.
