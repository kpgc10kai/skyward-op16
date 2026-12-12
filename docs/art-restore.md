# art restore notes

The first verified backup is:

```text
/sdcard/Skyward/backups/20261212-214211
```

Copied to the PC at:

```text
op16-skyward-backup-20261212-214211/
```

All files match `backup.toml`:

```text
boot.img.000          ef143c10...
init_boot.img.000     1b0ed7f6...
vendor_boot.img.000   bf541e7b...  (actual9)
dtbo.img.000          d902a281...
vbmeta.img.000        6f02661d...
vbmeta_system.img.000 46c55bec...
vbmeta_vendor.img.000 1912100b...
```

## Before restoring

```text
- confirm the active slot: _b
- keep the PC copy untouched
- do not restore a vbmeta image unless the matching partition is also restored
- never flash recovery (art has no recovery partition)
```

## Skyward restore

```text
Restore
  → Internal storage
  → Skyward/backups/20261212-214211
  → select boot, init_boot, vendor_boot, dtbo
```

Do not include `vbmeta*` in the first restore attempt. They are only needed
to undo a vbmeta change.

## Fastboot fallback

```sh
fastboot flash boot_b       boot.img.000
fastboot flash init_boot_b  init_boot.img.000
fastboot flash vendor_boot_b vendor_boot.img.000
fastboot flash dtbo_b       dtbo.img.000
fastboot reboot
```

Use `_b` only while the active slot is `_b`.

## Not yet verified

The restore path itself has not been run on the device. The backup contents
and hashes are verified; restore remains a test.

## Verified restore

A fresh backup of actual11 was made at `20261212-224228`, containing the
Phoenix-fixed vendor_boot `65f1d354...`. Skyward restored all Boot partitions
from it and showed `Restore complete`:

```text
boot          Restored
init_boot     Restored
vendor_boot   Restored
dtbo          Restored
vbmeta        Restored
vbmeta_system Restored
vbmeta_vendor Restored
```

The restored partitions still hash to:

```text
boot_b          ef143c10...
vendor_boot_b   65f1d354...
```

No reboot occurred during the restore.

