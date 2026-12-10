/* LPC51U68 memory map (UM11071 ch. 2). */
MEMORY
{
  FLASH : ORIGIN = 0x00000000, LENGTH = 32K
  /* Reserve the last 256 bytes for the DFU request and ROM IAP scratch. */
  RAM   : ORIGIN = 0x20000000, LENGTH = 64K - 256
}

/* Code starts after the code-read-protection word at 0x2FC, so nothing but
   the reserved word below can ever land there (docs/boot-and-flash.md).
   cortex-m-rt honours _stext for exactly this purpose. */
_stext = ORIGIN(FLASH) + 0x300;

SECTIONS
{
  /* CRP word: 0xFFFFFFFF = no protection. NEVER put 0x12345678 (CRP1),
     0x87654321 (CRP2), 0x43218765 (CRP3) or 0x4E697370 (NO_ISP) here. */
  .crp ORIGIN(FLASH) + 0x2FC :
  {
    KEEP(*(.crp));
    LONG(0xFFFFFFFF);
  } > FLASH
} INSERT AFTER .vector_table;

ASSERT(ADDR(.crp) == 0x2FC, "CRP word is not at 0x2FC");
ASSERT(SIZEOF(.crp) == 4, "something was placed in the CRP section");
ASSERT(ADDR(.vector_table) + SIZEOF(.vector_table) <= 0x2FC,
       "vector table overlaps the CRP word");
