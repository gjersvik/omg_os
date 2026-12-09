ENTRY(_start)

SECTIONS
{
    . = 0x80000000;

    .text.entry : {
        KEEP(*(.text.entry))
        ASSERT(. <=0x80000C00, "There is not enoght room fro a small 1kb m mode stack")

    }

    .page_table : ALIGN(4096) {
        _stack_top = .; # Put the M Mode stack at in the end of the boot reagion.
        ASSERT(. == 0x80001000, ".page_table not at 0x80001000 — .text.entry too long")
        KEEP(*(.page_table))
    }

    .text : {
        *(.text .text.*)
    }

    .rodata : ALIGN(8) {
        *(.rodata .rodata.*)
    }

    .data : ALIGN(8) {
        *(.data .data.*)
    }

    .bss : ALIGN(8){
        *(.bss .bss.*)
    }

    _kernel_end = ALIGN(4096);
}
