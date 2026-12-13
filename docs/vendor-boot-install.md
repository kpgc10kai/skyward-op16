# vendor_boot install and keep design

Status: the install path now splices a recovery image into `vendor_boot` on
the vendor_boot carrier. The keep/restore-after-package step is still design
only.

## Implemented

```text
skyward-install/src/image.rs
  a recovery image on the vendor_boot carrier targets vendor_boot
skyward-install/src/run.rs
  reads the chosen slot's vendor_boot
  extracts the recovery image's ramdisk
  VendorBoot::splice_recovery(stock, ramdisk)
  writes and verifies the spliced vendor_boot
```

The raw `vendor_boot` image path is still refused; only the recovery-image
splice is accepted. No device test of this path has been run yet.

## Keep across an OTA

On the vendor_boot carrier, `VendorKept` holds the recovery fragment from the
current slot before the update. After update_engine finishes, the installer:

```text
1. runs KernelSU's `boot-patch --partition init_boot --ota`
   - reads the inactive slot's stock init_boot from the OTA
   - writes the patched image to the OTA slot and reads it back
2. runs gbl-root-hawi's inactive-slot patch, if the module is installed
   - UefiSecApp is always patched by the module
   - qmcs is on by default
   - the module options are shown only when the active `uefisecapp`
     reports the module's `bds` entry via `hawi_ta --menu-path`;
     the check is `gbl::applied()`
   - vendor_boot and init_boot are optional
3. reads the new vendor_boot of the OTA slot
4. splices the held Skyward fragment into it
5. writes and reads back the whole vendor_boot
```

KernelSU goes first because the gbl-root-hawi first-stage patch may touch
init_boot; the order was chosen as KernelSU, then gbl. Running gbl-root-hawi
before the vendor_boot splice matters: if it patches vendor_boot, the Skyward
fragment is spliced into the patched image rather than being overwritten by
the module.

If KernelSU is absent, the installer skips step 1. If the gbl module is
absent, it skips step 2. If either present step fails, the installer does
not reflash and does not reboot.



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
- keep/restore for vendor_boot after a package writes the whole image
- package images that write vendor_boot
- device test of the splice install path
```

No device write is part of this design step.


