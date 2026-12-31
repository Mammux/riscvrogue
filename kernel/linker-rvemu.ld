/*
 * Linker script for the riscvrogue kernel image loaded by rvemu.
 *
 * rvemu starts in M-mode at 0x80000000 without OpenSBI. This script adds a
 * small M-mode SBI shim there, leaving the kernel itself at its usual
 * QEMU address: linked high at 0xffffffff80200000 and loaded at 0x80200000.
 * The resulting flat binary starts at 0x80000000.
 */

OUTPUT_ARCH("riscv")
ENTRY(_rvemu_start)

KERNEL_VMA = 0xffffffff80200000;
KERNEL_LMA = 0x80200000;
KERNEL_OFFSET = KERNEL_VMA - KERNEL_LMA;

PHDRS
{
    boot PT_LOAD FLAGS(5);
    text PT_LOAD FLAGS(5);
    rodata PT_LOAD FLAGS(4);
    data PT_LOAD FLAGS(6);
}

SECTIONS
{
    /* M-mode SBI shim, loaded at the start of DRAM by rvemu. */
    . = 0x80000000;
    .rvemu_boot : AT(0x80000000) {
        KEEP(*(.text.rvemu_boot))
        *(.rodata.rvemu_boot)
        *(.data.rvemu_boot)
        *(.bss.rvemu_boot)
        . = ALIGN(4K);
    } :boot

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
