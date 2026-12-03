ENTRY(_start)

SECTIONS
{
    . = 0x80000000;

    .text.entry : {
        KEEP(*(.text.entry))
    }

    .page_table : ALIGN(4096) {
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

    /* This temp stack will be removed soon. */
    . = ALIGN(16);
    . += 32768;  /* 32 KiB stack */
    _stack_top = .;

    _kernel_end = ALIGN(2M);
}
