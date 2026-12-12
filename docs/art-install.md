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

## Guarded targets

```text
recovery image     refused: must be spliced into vendor_boot
vendor_boot image  refused: raw write not supported on this carrier
```

## Still untested

```text
- a different boot image (hash change)
- Magisk module ZIP
- full OTA ZIP
```
