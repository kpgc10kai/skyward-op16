# Skyward for OnePlus 16 — v0.1.1

Experimental **pre-release** for the OnePlus 16 (PYB110 / `art`), carried in
the `vendor_boot` recovery fragment.

```text
asset      op16-skyward-vendor_boot-actual38.img
size       100,663,296 bytes
SHA-256    75DEF83CD2E1616AFD0FF55792C313B489D91B9D00C2D4B409AC176C3F843168
```

## Changes since v0.1.0

```text
- SoC read from the phone (soc_id / ro.soc.model)
- OS version from persist.sys.oplus.ota_ver_display
- screen size from ro.oplus.display.screenSizeInches.primary
- resolution from the DSI DRM mode
- Wi-Fi driver preloaded at recovery startup
```

## Verified

```text
UI, touch, scroll
ADB
Decrypt with an empty credential (3/3)
Backup and restore of boot partitions
MTP read/write
Install boot / init_boot / vendor_boot splice
gbl-root-hawi detection and options
ADB sideload, including return to ADB
Wi-Fi scan, password entry, join and IP
```

## Known limitations

```text
- Skyward's own full OTA is disabled in this build.
- Normal full OTA is delegated to the OPPO local updater.
- A failed OTA is treated as a possible brick; a fastboot restore set
  is required before enabling Skyward OTA.
```

## Install

```text
fastboot flash vendor_boot_a op16-skyward-vendor_boot-actual38.img
```

For a B-active phone, use `vendor_boot_b`. This does not change the active
slot. Do not mark this release as stable or Latest.
