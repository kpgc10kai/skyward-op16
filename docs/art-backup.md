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

## Later

Data backup needs the decrypt path to be verified with the user's lock
screen credential. Until then, do not treat internal storage as available.
