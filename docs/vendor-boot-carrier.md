# vendor_boot v4 carrier for OnePlus 16 (art)

Status: design draft. No packer code is enabled by this document.

## Why

Skyward's current packer builds a recovery image from a stock **recovery
partition**. The OnePlus 16 has no recovery partition; its recovery lives in
the **vendor_boot** image as a vendor ramdisk fragment.

Stock art vendor_boot (ColorOS 17.0.2.301):

```text
magic                 VNDRBOOT
header version        4
page size             4096
dtb                   4,244,962 bytes
vendor ramdisk table  3 fragments, 108 bytes per entry
  fragment 0          17,152,519 bytes, type 1
  fragment 1          38,312,683 bytes, type 2, name "recovery"
  fragment 2          19,040,138 bytes, type 0, name "16K"
header                bootconfig 208 bytes
```

The recovery fragment is fragment 1. Fragments 0 and 2, the DTB, the command
line, the bootconfig and every header field except the ramdisk sizes must be
preserved.

## Header v4 layout

All fields little-endian.

```text
0x000  magic[8]                    "VNDRBOOT"
0x008  header_version u32          4
0x00c  page_size u32
0x010  kernel_addr u32
0x014  ramdisk_addr u32
0x018  vendor_ramdisk_size u32
0x01c  cmdline[2048]
0x81c  tags_addr u32
0x820  name[16]
0x830  header_size u32            2128
0x834  dtb_size u32
0x838  dtb_addr u64
0x840  vendor_ramdisk_table_size u32
0x844  vendor_ramdisk_table_entry_num u32
0x848  vendor_ramdisk_table_entry_size u32
0x84c  bootconfig_size u32
```

Each vendor ramdisk table entry:

```text
0x00  ramdisk_size u32
0x04  ramdisk_offset u32
0x08  ramdisk_type u32            0 = none, 1 = platform, 2 = recovery
0x0c  ramdisk_name[32]
0x2c  board_id[16] u32
```

## Pack algorithm

```text
input
  stock vendor_boot.img
  Skyward recovery binary
  skyward-system-init
  devices/art.toml
  font / mono font / license

1. Read and validate the VNDRBOOT v4 header.
2. Read the vendor ramdisk table and each fragment.
3. Select exactly one fragment with type == 2 and name == "recovery".
   Refuse if there is zero or more than one.
4. Decode only that fragment as a newc/LZ4 ramdisk.
5. Apply the same modifications Skyward's Recovery command applies:
   - replace the recovery program
   - link the stock command names to it
   - add system-init, config, fonts, MTP rc, task profiles
   - patch prop.default (ro.secure=0, ro.adb.secure=0, ro.debuggable=1,
     ro.ota.allow_downgrade=true)
6. Encode the modified recovery fragment.
7. Rebuild the table:
   - fragment 0 bytes unchanged
   - recovery fragment replaced
   - fragment 2 bytes unchanged
   - offsets recomputed in order
8. Rebuild the image:
   - header fields copied
   - vendor_ramdisk_size = sum of fragment sizes
   - table size / entry count / entry size copied
   - dtb and bootconfig copied unchanged
   - page padding preserved
9. Write the output at the stock vendor_boot partition size.
```

## Invariants

```text
- fragment 0 byte-for-byte unchanged
- fragment 2 byte-for-byte unchanged
- dtb byte-for-byte unchanged
- bootconfig byte-for-byte unchanged
- page size, kernel/ramdisk/tags addresses unchanged
- cmdline and name unchanged
- table entry board_id values unchanged
- only fragment 1 and the table offsets/sizes change
```

These become packer tests, like the existing vendor boot preservation checks.

## AVB

Stock vendor_boot carries the vendor_boot AVB footer/hash. A repacked image
cannot be re-signed with the OEM key.

```text
unlocked bootloader only
do not append the recovery AVB footer
do not reuse the stock footer after changing the fragments
```

The test image must be flashed to `vendor_boot_<slot>` on an unlocked test
device. No locked-device or EDL assumption.

## CLI

Proposed command:

```sh
skyward-pack vendor-boot \
  --stock vendor_boot.img \
  --binary target/aarch64-linux-android/release/skyward \
  --system-init target/system-init/aarch64-linux-android/release/skyward-system-init \
  --config devices/art.toml \
  --font resources/fonts/MiSansVF.ttf \
  --mono resources/fonts/KirkMono-Regular.ttf \
  --mono-license resources/fonts/KirkMono-OFL.txt \
  --out skyward-art-vendor_boot.img
```

## Runtime follow-up

The packer only produces the image. Skyward itself still assumes:

```text
- a recovery partition for backup / update / reinstall
- a recovery ramdisk mounted as /
```

A carrier abstraction is needed before the image is usable:

```text
carrier = recovery_partition | vendor_boot
```

and the update/backup paths must select the correct partition names.

## Test plan

```text
1. list stock header and table
2. pack with unchanged recovery fragment, compare fragments 0/2/dtb/bootconfig
3. pack with modified recovery fragment, verify only fragment 1 changes
4. verify output size equals stock vendor_boot partition size
5. unlock test device, flash vendor_boot, boot recovery
6. verify ADB, display, touch
```

No device write is part of this design step.

## Host test results

Stock image:

```text
op16-ota-301/extracted/vendor_boot.img
SHA-256 AB2537CB2F97F2E6D33713DF472CE152156AECBD776930D2817423AEC81044FB
```

Unchanged repack:

```text
input  100,663,296 bytes
output 100,663,296 bytes
prefix through the logical image end: byte-for-byte equal
first difference: 78,770,176 = start of the stock AVB footer
```

Modified recovery fragment (same size, first and last byte changed):

```text
first difference: 17,156,615 = 4096 + fragment 0 size
fragment 0 and everything before it: unchanged
diff cluster is inside the recovery fragment
trailing AVB footer is zeroed, not copied
```

This verifies the fragment splice and table rebuild. It does not yet verify
a booted recovery or a Skyward-built ramdisk.

## Vendor recovery test

A dummy Skyward binary, system-init, font and mono font were packed into the
art recovery fragment:

```text
input        op16-ota-301/extracted/vendor_boot.img
output       100,663,296 bytes
fragment 0   17,152,519 bytes, unchanged
fragment 1   38,317,332 -> 53,240,779 bytes
fragment 2   19,040,138 bytes, unchanged
dtb          4,244,962 bytes, unchanged
bootconfig   208 bytes, unchanged
```

The output fits the stock 96 MiB vendor_boot partition. The dummy files only
prove the carrier; they are not a bootable Skyward recovery.

## Actual Skyward build

```text
Skyward binary      11 MiB, aarch64-linux-android, NDK r28c
skyward-system-init  1.0 MiB, static
output               100,663,296 bytes
fragment 0           17,152,519 bytes, unchanged
fragment 1           59,961,999 bytes
fragment 2           19,040,138 bytes, unchanged
dtb                  4,244,962 bytes, unchanged
bootconfig           208 bytes, unchanged
```

The image has not been booted. The runtime still assumes a recovery partition
for backup, update and reinstall paths; the carrier abstraction is the next
step.

## On-device result

The actual image booted on a OnePlus 16 (PYB110, slot B):

```text
Skyward UI       visible
volume keys      working
touch            working after the HBP5 touch HAL service was added
ADB              working; file transfer must be off to expose ADB alone
```

The HBP5 service needs the installed system's `libapexsupport.so` from
`/mnt/system/system/lib64`, and that folder must come after the vendor and
odm folders so the vendor `libbinder.so` is not mixed with the system one.

## Decrypt

With `/system/bin/bootstrap` linked and the NXP weaver recognized, Decrypt
succeeded on the art device with no lock-screen credential:

```text
The data partition is decrypted
/dev/block/dm-17 on /data   f2fs rw
/dev/block/dm-17 on /sdcard f2fs rw
```

KeyMint, Gatekeeper, Weaver and the secure element service were all running
before the attempt.

Three recovery reboots were each followed by a successful empty-credential
Decrypt, with `/data` and `/sdcard` mounted from `dm-17` every time.

## Phoenix reboot timer

OPPO's `/system/bin/phoenix_recovery` starts a 300-second reboot timer from
`vendor.oplus.phoenix.recovery.cmd=reboot_300_0`. A recovery that leaves it
running is restarted roughly every five minutes. Skyward stops the service
at startup:

```text
init.svc.phoenix_recovery = stopped
```

The fix is in the same commit as the MTP startup logging.

## MTP

When adb is already on configfs `f1`, the old MTP rule tried to symlink
`ffs.mtp` over it and the port went to `none`. The rule now unbinds the UDC
and removes `f1`/`f2` first, and Skyward binds `mtp,adb` directly from adb
instead of stopping adbd:

```text
sys.usb.state          mtp,adb
sys.usb.ffs.mtp.ready  1
f1 -> ffs.mtp
f2 -> ffs.adb
```

Windows sees `OnePlus 16 (PYB110)` under Portable Devices while ADB stays
up. This is actual15.




## Key services

The OnePlus `/odm/etc/init` files comment disabled lines with `//`, and its
NXP weaver is named `.nxp` without the `-qti` suffix. With those handled,
Skyward starts:

```text
android.hardware.security.onekeymint-service-qti
android.hardware.gatekeeper-rust-service-qti
android.hardware.secure_element-service.qti
android.hardware.weaver-service.nxp
```

Recovery's `fsck.f2fs` names `/system/bin/bootstrap/linker64` as its ELF
interpreter, but the recovery ramdisk has no bootstrap folder. Skyward links
`/system/bin/bootstrap` to the installed system's folder before using it.





