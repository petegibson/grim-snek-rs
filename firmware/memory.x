/* LPC51U68 memory map (UM11071 ch. 2); flash layout in grim-boot/src/lib.rs. */
MEMORY
{
  /* The bootloader occupies sector 0 and the app package header the first
     page of sector 1, so the app's vector table is at 0x8100. The app ends
     at 0x3DF00: the sensor init page (0x3DF00) and the settings ring
     (0x3E000..0x40000) follow. */
  FLASH : ORIGIN = 0x00008100, LENGTH = 0x3DF00 - 0x8100
  /* SRAM0. The top 256 bytes are reserved: the DFU request mailbox at
     0x2000FF00 (grim-boot/src/boot_request.rs) and, in the top 32 bytes,
     scratch for the ROM IAP flash commands (UM11071 ch. 4). */
  RAM   : ORIGIN = 0x20000000, LENGTH = 64K - 256
}
