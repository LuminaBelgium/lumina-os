ENTRY(_start)

/* The __ symbols drive the page permissions in src/paging.rs. */

PHDRS {
    text   PT_LOAD FLAGS(5);
    rodata PT_LOAD FLAGS(4);
    data   PT_LOAD FLAGS(6);
}

SECTIONS {
    . = 0x200000;
    __text_start = .;
    .text   : { *(.text.entry) *(.text .text.*) } :text
    . = ALIGN(4K);
    __rodata_start = .;
    .rodata : { *(.rodata .rodata.*) } :rodata
    . = ALIGN(4K);
    __data_start = .;
    .data   : { *(.data .data.*) *(.got .got.*) } :data
    .bss    : { *(.bss .bss.*) *(COMMON) } :data
    /* Boot stack above an unmapped guard page: an overflow faults instead of corrupting. */
    .stack (NOLOAD) : ALIGN(4K) {
        __stack_guard = .;
        . += 4K;
        . += 64K;
        __stack_top = .;
    } :data
    __kernel_end = .;
    /DISCARD/ : { *(.eh_frame .eh_frame_hdr .note .note.*) }
}
