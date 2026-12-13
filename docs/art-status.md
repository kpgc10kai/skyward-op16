# art status — Skyward on OnePlus 16

Branch: `device/art`. Latest image: **actual20**.

```text
vendor_boot SHA-256  275B5F39569B199D79283E237A382FC80A941C01974EC6D05953DDFFEE938E94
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
Install vendor_boot splice        OK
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
- device test of vendor_boot keep across an OTA

- MTP host-side edge cases
```

The install path splices a recovery image into the stock vendor_boot on
this carrier. actual16 flashed the splice into vendor_boot_b and read back the expected hash. VendorKept, the KernelSU init_boot patch, and the gbl-root-hawi hook are implemented. actual20 shows the gbl options after decrypt; a real OTA is still untested.

## Notes

The newest backup is `20261213-074448` (actual15). actual16 is now flashed;
take a fresh backup before a destructive full-OTA test.

The device was flashed to actual16 as part of the install-splice
verification.




