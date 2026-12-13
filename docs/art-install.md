# art install notes

## Small image test

`/sdcard/test-boot.img` was a copy of the stock backup `boot.img.000`
(`ef143c10...`). Skyward showed:

```text
Install from internal storage
Flashed
Flashed to boot in slot B.
```

The restored partition still hashes to `ef143c10...`, as expected because the
image was the same stock build.

This verifies the individual-image write path, not a full OTA.

## init_boot test

`/sdcard/init_boot_a_kSU.img` was read from slot A and installed to slot B:

```text
Boot image
8.4MB · Holds a generic ramdisk alone
Partition: init_boot
Slot: Current slot B
Flashed to init_boot in slot B.
```

Both slots then hashed to the KSU image:

```text
init_boot_a  638c3324...
init_boot_b  638c3324...
```

The target was auto-detected as `init_boot`; it was not chosen from a list.


## Guarded targets

```text
recovery image     refused: must be spliced into vendor_boot
vendor_boot image  refused: raw write not supported on this carrier
```

## Still untested

```text
- ADB sideload end to end
- a different boot image (hash change)
- Magisk module ZIP
- full OTA ZIP
```

## Sideload plan

`Install -> Install from a computer` starts the existing sideload service.
The test should send one small, verified package first:

```sh
adb devices                 # the phone should show "sideload"
adb sideload test-package.zip
```

Check that Skyward receives the package, finishes the install or refuses it
cleanly, and returns to the install page. No partition write is needed for
the first pass; a small signed test zip is enough to exercise the path.

