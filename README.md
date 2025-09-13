# Overview

This tool flashes the francor Frankly-Bootloader to blank microcontrollers, to be able to receive updates via the firmware update tool.

The tool takes an elf file, which contains the bootloader, updates the device identification data and flashes it to the device.

## Usage

frankly-bootflash flash --elf-file $ELF_FILENAME --vendor-id $VENDOR_ID --product-id $PRODUCT_ID --device-ident-variable $DEVICE_IDENT_VAR_NAME

Arguments:

- chip $CHIP_NAME
- vendor-id: 32-bit unsigned int number
- product-id: 32-bit unsigned int number
- elf-file: Name of the elf-file containing the bootloader
- device-ident: Device ident variable name (optional; default: __DEVICE_IDENT__)

The bootflash application reads the elf file and stores a temporary elf file containing the device identification data. The variable is initialized with 0xFFFFFFFF within the bootloader. 
It has to be filled with the:
- Vendor-ID: 32-bit unsigned int number (acquired via argument)
- Product-ID: 32-bit unsigned int number (acquired via argument)
- Production-Date: Calculated seconds since 01.01.2020 

*Note: The bootflash application first reads the device-ident address from the chip and checks if identification data is already present. If data is found it is asked if it shall be overwritten or kept.*

Requirement for the bootloader-application, how the device identification has to look like:

```C
/**
 * Device identification index
 */
enum DeviceIdentIdx {
  DEV_IDENT_VENDOR_ID = 0U,
  DEV_IDENT_PRODUCT_ID = 1U,
  DEV_IDENT_PRODUCTION_DATE = 2U,
};

/*
 * This array contains the device identification information, which is stored in a extra section in the flash
 * memory. The default value is 0xFFFFFFFFU for uninitialized flash.
 * The data is written during the flash process.
 */
#pragma pack(push, 1)
volatile uint32_t __DEVICE_IDENT__[4U]
    __attribute__((section("._dev_ident"))) = {0xFFFFFFFFU, 0xFFFFFFFFU, 0xFFFFFFFFU, 0xFFFFFFFFU};
#pragma pack(pop)
```

## Further Information

The bootflash application is tested with STM32-Chips.

It uses probe-rs with cargo flash to program the chips.

## Related repositories

- [Frankly-Bootloader](https://github.com/franc0r/frankly_bootloader)
- [Frankly-FW-Update-CLI](https://github.com/franc0r/frankly_fw_update_cli)
- [Frankly-Bootloader Examples](https://github.com/franc0r/frankly_bootloader_examples)