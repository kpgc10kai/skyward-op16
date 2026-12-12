# vendor_boot install and keep design

Status: design only. The current install path still targets a recovery
partition.

## Where recovery is assumed

```text
skyward-install/src/image.rs
  ImageKind::Boot { ramdisk: Recovery } -> partitions ["recovery", "boot"]

skyward-install/src/keep.rs
  PARTITION = "recovery"
  keep/restore recovery_a and recovery_b

skyward-install/src/lib.rs
  keeps this recovery after a package writes over the recovery partition
```

art has no `recovery` partition. Its recovery is the type-2 `recovery`
fragment inside `vendor_boot`.

## Carrier

Add a carrier to the device configuration or derive it from the partition
table:

```text
carrier = "recovery"     # current phones
carrier = "vendor_boot"  # art
```

## Image target

For `carrier = vendor_boot`:

```text
a recovery image targets vendor_boot_<slot>
  - preserve vendor_ramdisk00 and vendor_ramdisk02
  - replace the type-2 fragment named recovery
  - keep dtb, bootconfig, cmdline and header
```

The packer already does this; install needs the same splice instead of a
plain partition write.

## Keep

Instead of holding `recovery_a` / `recovery_b`:

```text
hold the whole stock vendor_boot of each slot
  - SHA-256 of the stock image
  - write the Skyward fragment back after an install overwrites vendor_boot
```

A package that writes `vendor_boot` may replace the whole image; after it,
Skyward must re-splice its own fragment into the new stock image, not write
a stored recovery image.

## Restore

Restore is the reverse:

```text
stock vendor_boot + Skyward fragment -> Skyward vendor_boot
```

The existing backup already stores the whole `vendor_boot.img.000`.

## Not yet done

```text
- carrier detection
- install target mapping
- keep/restore for vendor_boot
- package images that write vendor_boot
```

No device write is part of this design step.
