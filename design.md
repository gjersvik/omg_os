# Omg OS the colorless rust Unikernel

The main goal is to learn and have fun. But the vision is to have system that is both async and blocking. With most of standard library and tokio ecosystem is running. 

This OS is only designed to run on QEMU RISC-V 64 virt hardware.

## Layer 1: RISC V

### Harts 
Harts will run in M mode with S mode memory semantics. And will boot up in parallel.

If any hart traps in an unrecoverable way it should take the console and write the issue to console and quit QEMU.

### Hardware HART
This the HART 0. This main job is too handle hardware interrupts. And wake the tasks as necessary. As in the role of a reactor in tokio.

Will also manage the workers. Waking them up if they decide to sleep. Or force them to task switch.

Its this HART job to bring hardware online and enqueue the main task when its ready. 

### Worker HART
Worker Harts main job is as async task executor. It might use timers may for forced task switching as in block the running task. 

### Memory
The memory system is relatively simple. Code, static variables, hart stacks then at the end a heap that grows.
At the very end there is a task stack space allocation downwards. When the heap and stack meet we are out of memory.

### Drivers
All driver need for this level are static variables. And need to be tread safe. 

## Layer 2: Smol style executor.
This is were color erasure magic happens.

The executor run every runnable task in order in container with there own stack. A Task can stop in three ways: 

1. Future returns pending the normal way. The container is reused. 
2. `block_on()` is called the task is switched out. The registers are added to the stack. And the constiner/stack is saved to the task meta data. A new container is used on the next task. 
3. An interrupt trigger timer/ user and the executor says its time to switch. Else do the same as block().

Whenever a task with a stack is tried to start the current container is freed.

I hope that interrupt handler can be smart and only task switch if there is good reason to. Let good tasks run. 

## Layer 3: Async hardware.
Dont have that much opinion here yet. Here i will implement the low level driver in the most Omg OS way possible. Async.

Most likely they will register callbacks that will run on the hardware HART when the relevant interrupt is trigger.

The hardware HART interrupts will write to a buffer of some kind. 
And the core itself will drain that buffer and go to sleep waiting for interrupts.
Might use user interrupts for when async task need some code to run on the hardware core. (Setup interrupts) 

Most of the processing will happen on the worker harts. The hardware HART only do the absolutely necessary.

## Layer 4: Lib C shim and Rust Std.
Will impletion lib c functions as need by failed compilers. When linker fails on missing symbols. 

Will use the drivers from Layer 3. And call `block_on` as needed to wait for results. 

Treads are just task nothing special. They are just tasks that never call Pending only Ready. Something that just works. The executor just to the right thing. 

## Layer 5: Tokio and async-compat.
Add it in but use it as little as possible as tokio is async runtime on a blocking emulation layer of async kernel. 

Therefor i will mostly use the async-compat crate so that most futures are run as Omg tasks not Tokio tasks.
