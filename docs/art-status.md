# art status — Skyward on OnePlus 16

Branch: `device/art`. Latest image: **actual15**.

```text
vendor_boot SHA-256  BBAF47F51B3755C6504B6D31FC43829689554F0E826DB8E89CA75D0C3CC3AEB8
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
Install boot image                OK
Install init_boot (auto target)   OK
init_boot A and B KSU             OK
```

## Fixes in this branch

```text
- vendor_boot v4 parser/writer and recovery-fragment splice
- recovery / vendor_boot carriers in the device config
- art device profile
- OPPO // comments in init scripts
- NXP weaver (.nxp)
- bootstrap linker for fsck.f2fs
- OPPO Phoenix 300-second reboot timer stopped
- MTP binds mtp,adb directly from adb and removes the old f1/f2 links
```

## Known regressions

```text
actual12, actual13  no USB / touch after boot
  - caused by the MTP setting being on while the MTP rule was broken
  - actual14 fixed the rule; actual15 also binds directly from adb
```

## Not done

```text
- full OTA ZIP install
- keep/restore for installs that write vendor_boot
- device test of the vendor_boot install splice
- MTP host-side edge cases
```

The install path now splices a recovery image into the stock vendor_boot on
this carrier; it has unit tests and compiles, but has not been flashed on art.

## Notes

The backup at `20261212-224228` was made from actual11. A restore of it
returns actual11, not actual15; take a fresh backup before testing a
destructive install.

No device write is part of this status file.
