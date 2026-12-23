/*
 * Linker script for the riscvrogue kernel on the QEMU `virt` machine.
 *
 * The kernel is linked in the higher half at 0xffffffff80200000 and loaded
 * at 0x80200000. A tiny boot stub installs an Sv39 page table that maps both
 * the low identity region (for boot and DMA/MMIO) and the high kernel image
 * before jumping to the high virtual entry point.
 */

OUTPUT_ARCH("riscv")
ENTRY(_start)

KERNEL_VMA = 0xffffffff80200000;
KERNEL_LMA = 0x80200000;
KERNEL_OFFSET = KERNEL_VMA - KERNEL_LMA;

PHDRS
{
    text PT_LOAD FLAGS(5);
    rodata PT_LOAD FLAGS(4);
    data PT_LOAD FLAGS(6);
}

SECTIONS
{
    . = KERNEL_VMA;

    .text : AT(ADDR(.text) - KERNEL_OFFSET) {
        __text_start = .;
        KEEP(*(.text.init))
        *(.text .text.*)
        . = ALIGN(4K);
        __text_end = .;
    } :text

    .rodata : AT(ADDR(.rodata) - KERNEL_OFFSET) {
        __rodata_start = .;
        *(.rodata .rodata.*)
        *(.srodata .srodata.*)
        . = ALIGN(4K);
        __rodata_end = .;
    } :rodata

    .data : AT(ADDR(.data) - KERNEL_OFFSET) {
        __data_start = .;
        *(.data.boot)
        *(.data .data.*)
        *(.sdata .sdata.*)
        . = ALIGN(4K);
    } :data

    .bss : ALIGN(4K) {
        __bss_start = .;
        *(.bss .bss.*)
        *(.sbss .sbss.*)
        . = ALIGN(8);
        __bss_end = .;
        . = ALIGN(4K);
    } :data

    /* Stack with an unmapped guard page on either side. */
    . = ALIGN(4K);
    __stack_guard_bottom = .;
    . += 4K;
    __stack_bottom = .;
    . += 64K;
    __stack_top = .;
    __stack_guard_top = .;
    . += 4K;

    /* Kernel heap, mapped read/write and non-executable. */
    . = ALIGN(4K);
    __heap_start = .;
    . += 4M;
    __heap_end = .;

    /DISCARD/ : {
        *(.eh_frame)
        *(.eh_frame_hdr)
        *(.comment)
        *(.note .note.*)
    }
}
