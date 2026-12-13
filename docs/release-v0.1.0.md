# Skyward for OnePlus 16 — v0.1.0

Experimental **pre-release** for the OnePlus 16 (PYB110 / `art`), carried in
the `vendor_boot` recovery fragment.

```text
asset      op16-skyward-vendor_boot-actual33.img
size       100,663,296 bytes
SHA-256    DCA45378CA17BFCD7743E369F375B4600D9D96CFE4E254A2715411B7E06172FC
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
- The first OTA to a slot that lacks my_company / my_preload must go
  through the OPPO local updater. Skyward refuses that case.
- Cloning those partitions to the inactive slot is not implemented yet.
- After flashing, the recovery lives in vendor_boot_<slot>; keep a boot
  partition backup before replacing it.
```

## Install

```text
fastboot flash vendor_boot_a op16-skyward-vendor_boot-actual33.img
```

For a B-active phone, use `vendor_boot_b`. This does not change the active
slot. Do not mark this release as stable or Latest.
