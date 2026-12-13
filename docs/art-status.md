# art status — Skyward on OnePlus 16

Branch: `device/art`. Latest image: **actual23**.

```text
vendor_boot SHA-256  3FCAA219647458F7FE03B2C0265DD0F4CFBD7CB28962417E4AD1D112D4F0B027
size                 100,663,296 bytes
```

## Verified on device

```text
Skyward UI / touch / scroll       OK
ADB                               OK
Decrypt, empty credential 3/3     OK
Backup                            OK
Restore (boot partitions)         OK
Reboot -> System                  OK
MTP read / write                  OK
MTP on at boot keeps ADB          OK (actual18+)
Install boot image                OK
Install init_boot (auto target)   OK
init_boot A and B KSU             OK
Install vendor_boot splice        OK
gbl-root-hawi detection           OK (uefisecapp bds)
gbl options after decrypt         OK (fold/expand, actual23)
ADB sideload                      OK (Installed, actual24)
Sideload returns to ADB             OK (actual25)
Wi-Fi scan / password / join       OK (actual31)
Wi-Fi first enable latency         ~8-9 s (driver, firmware, supplicant)
```

## Fixes in this branch

```text
- vendor_boot v4 parser/writer and recovery-fragment splice
- recovery / vendor_boot carriers in the device config
- art device profile
- OPPO // init comments
- NXP weaver (.nxp)
- bootstrap linker for fsck.f2fs
- OPPO Phoenix 300-second reboot timer stopped
- MTP binds mtp,adb directly from adb; the startup path does too
- VendorKept re-splices the recovery fragment after an OTA
- KernelSU patches the inactive init_boot after an OTA
- gbl-root-hawi is called before the vendor_boot splice
- gbl UI appears only when uefisecapp carries its bds entry
```

## Remaining validation

```text
1. ADB sideload end to end
2. full OTA end to end
3. keep/restore across a real OTA
4. gbl vendor_boot / init_boot optional patches across a real OTA
5. fresh backup of actual23 before destructive tests
6. startup improvement: try data with an empty credential automatically;
   fall back to the Decrypt/PIN page
```

`sideload` uses the existing installer path but has not been run end to end
on actual23.

## Notes

The newest backup is `20261213-074448` (actual15). actual23 is flashed now;
take a fresh backup before a destructive full-OTA test.

No release is being prepared from this status.





## Full OTA attempt

The OP16 full OTA reached update_engine but failed before writing the payload:

``text
Error 20: kDownloadStateInitializationError
my_company_a is not in super partition metadata
Device file /dev/block/bootdevice/by-name/my_company_a does not exist
``

slot B still boots (C.545fbdf..., _b); slot A's metadata is the mismatch.



## OTA through the OPPO updater

The local updater applied the OTA to slot A and its postinstall created
my_company_a and my_preload_a (335872 and 2388701184 bytes), which
mounted at boot. KernelSU 3.3.2 patched init_boot_a, and gbl-root-hawi
1.1.16 patched UefiSecApp/qmcs/efisp for target _a. Slot A boots with
sys.boot_completed=1. Skyward's own sideload path was not used.


