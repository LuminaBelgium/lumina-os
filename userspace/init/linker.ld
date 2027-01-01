ENTRY(_start)
PHDRS {
    text   PT_LOAD FLAGS(5);
    rodata PT_LOAD FLAGS(4);
    data   PT_LOAD FLAGS(6);
}
SECTIONS {
    /* Above the stack and its guard pages, below the shared memory window. */
    . = 0x8000020000;
    .text   : { *(.text.entry) *(.text .text.*) } :text
    . = ALIGN(4K);
    .rodata : { *(.rodata .rodata.*) } :rodata
    . = ALIGN(4K);
    .data   : { *(.data .data.*) *(.got .got.*) } :data
    .bss    : { *(.bss .bss.*) *(COMMON) } :data
    /DISCARD/ : { *(.eh_frame .eh_frame_hdr .note .note.*) }
}
