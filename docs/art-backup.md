# art backup notes

Internal storage is `/data`, which is encrypted until Skyward decrypts it.
The backup page therefore requires Decrypt before it can write to internal
storage; the checkbox cannot be turned off while it is the only destination.

Do not format data to make it selectable.

## Safe destinations

### USB OTG

```text
Backup → USB Drive
boot_b / vendor_boot_b
```

This does not need data decryption.

### ADB pull

```sh
adb exec-out su -c 'dd if=/dev/block/by-name/boot_b' > boot_b.img
adb exec-out su -c 'dd if=/dev/block/by-name/vendor_boot_b' > vendor_boot_b.img
```

This reads only the named partitions and writes only on the computer.

## Verified backup

After Decrypt, the on-device backup at
`/sdcard/Skyward/backups/20261212-214211` was copied to a PC and checked
against its `backup.toml`:

```text
boot.img.000          100,663,296  ef143c10...
init_boot.img.000       8,388,608  1b0ed7f6...
vendor_boot.img.000   100,663,296  bf541e7b...
dtbo.img.000           25,165,824  d902a281...
vbmeta.img.000             65,536  6f02661d...
vbmeta_system.img.000      65,536  46c55bec...
vbmeta_vendor.img.000      65,536  1912100b...
```

All seven files matched the SHA-256 recorded by Skyward. The vendor_boot
hash is the actual9 test image.

## Later


Data backup needs the decrypt path to be verified with the user's lock
screen credential. Until then, do not treat internal storage as available.
