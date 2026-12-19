# Skyward full OTA — design

Status: **parked (2026-12-19)**.  The OPPO local updater owns normal full
OTA; Skyward keeps its own full OTA disabled.  The owner formally parked
this work after the actual51 test; do not retry until the metadata-builder
preservation problem below is solved and the work is explicitly resumed.
The gbl-root-hawi post-OTA option UI was removed from the install page for
now; the internal patch path is kept for a future resumption.

## Goals

```text
- Apply an A/B full OTA from Skyward.
- Keep KernelSU, gbl-root-hawi and Skyward's recovery fragment.
- Refuse before writing when the target slot cannot take the update.
- Never turn a half-written target into an automatic reboot.
```

## Non-goals

```text
- Creating or cloning OPPO logical partitions.
- Replacing the OPPO local updater's first-time slot setup.
- Writing partition images the payload does not carry.
```

## Facts from the OPPO updater

```text
- target payload partitions are written through COW snapshots
  (*-base, *-src, *-cow, *-cow-img)
- my_company / my_preload are not in the payload
- the source slot's bases are mapped as my_company_b_ota /
  my_preload_b_ota and verified as untouched
- if the target slot has no base for those, generic update_engine
  cannot create it; OPPO's own postinstall does
- the update ends with "Switch to target slot success."
```

## Policy

```text
1. Skyward does not create logical partitions.
2. The target slot must already have the OPPO extras
   (my_company, my_preload) as base partitions.
3. If they are missing, refuse and tell the user to run the OPPO
   local updater or a fastbootd delete/create/flash first.
4. COW on the target is update_engine's business: Skyward does not
   delete or copy COW partitions itself.
5. A pending or merging snapshot blocks the update.
```

## Preflight

Before `update_engine` starts:

```text
- active slot and target slot
- target super metadata: required partition names
- target base partitions: my_company, my_preload
- /metadata/ota snapshot state: None only
- COW inventory: report it, do not block on COW alone
- free space for the payload and its COW
- battery / charger
- data partition open (the package is on internal storage)
- package: A/B, device aliases, not older, security patch
```

The first version is **read-only**: it prints what it found and refuses
when a rule fails. No partition is written.

## Execution order

```text
1. preflight
2. keep the current recovery fragment
3. update_engine_sideload (payload only)
4. KernelSU patches the target init_boot
5. gbl-root-hawi patches the target uefisecapp / qmcs
6. Skyward splices its recovery fragment into the target vendor_boot
7. report success; the user chooses when to reboot
```

## Failure model

A failed OTA is treated as a possible brick, not as a slot-switch problem.
`fastboot --set-active=<old slot>` is **not** assumed to recover the phone:
the update may already have changed shared super metadata, snapshots or
boot state, and the old slot may refuse to boot.

```text
update_engine fails
  - do not reboot
  - mark the target as damaged
  - do not promise a return to the old slot
  - require an external restore path

post-patch fails
  - the target system may still boot
  - report which step failed (KernelSU / gbl / vendor splice)

COW target cannot be handled
  - refuse at preflight and point at the OPPO updater
```

## Restore prerequisite

Full OTA is not enabled until a complete restore path is proven for the
phone:

```text
- stock fastboot images for both slots, or
- the OPPO local updater with a known-good package, or
- an MSM/factory restore that does not depend on either slot booting.
```

Skyward's own boot-partition backup is **not** a system restore. It cannot
repair a half-written target system.

## Phases

```text
Phase 0  prove a full restore path (stock fastboot / OPPO updater / MSM)
Phase 1  preflight + COW inventory + refusal messages
Phase 2  test OTA to a known-good target, behind a test property
Phase 3  enable OTA by default after the matrix passes
Phase 4  optional "Prepare inactive slot" tool, separate from OTA
```

## Test matrix

```text
- target base complete, target COW present
- target base complete, no COW
- target missing my_company / my_preload
- pending snapshot
- update_engine fails midway
- KernelSU / gbl / vendor splice fails after a successful payload
- reboot back to the active slot after a failure
```

## Role split (decided)

``text
OPPO local updater
  full OTA, system + COW + COTA module images
  first-time target-slot initialization

Skyward
  recovery UI, decrypt, backup / restore
  image install, vendor_boot splice
  KernelSU and gbl-root-hawi patching
  ADB sideload (package install, not full OTA)

Skyward full OTA
  disabled by default; experimental only, after a restore set exists
``


## Measured OPPO flow (2026-12-13)

The local updater to slot A left these facts:

```text
my_preload_a  extents 0..4665431 linear super 24256512
my_preload_b  extents 0..4665431 linear super 24256512
              both 2,388,701,184 bytes, hash d742f6f7...
```

The A and B module partitions share the same super extents. They are not
copied, and they are not empty placeholders.

```text
payload dynamic partitions
  target COW created: system_a-cow, vendor_a-cow, ...
  base target partition kept

payload-external modules
  my_company / my_preload
  target metadata entry points at the source extents

physical A/B partitions
  boot, init_boot, vendor_boot, dtbo, vbmeta, modem, ...
  written directly to the target slot
```

Order:

```text
1. verify payload
2. reset old update state/snapshots
3. PreparePartitionsForUpdate
4. create target COW for payload partitions
5. add shared-extent entries for my_company / my_preload
6. write payload to COW; write physical partitions
7. verify COW and untouched modules
8. postinstall (otapreopt_script / checkpoint_gc)
9. unmap, switch target slot
10. reboot; merge COW; COTA mounts modules
```

Skyward's `Metadata::add_shared` and `cota::prepare_modules_in` implement
step 5 without copying 2.4GB.

### Correction after the five-pass log review

The OPPO update_engine does not create my_company / my_preload.

```text
14:24:09.564  Skip deleting partitions for partial update
14:24:09.773  my_company_a isn't included in the payload, skipping the cow creation
14:24:09.774  my_preload_a isn't included in the payload, skipping the cow creation
14:24:11.309  Successfully unmapped snapshot my_company_a
14:24:11.316  Successfully unmapped snapshot my_preload_a
14:24:11.466  Updated logical partition table at slot 0
```

The target A metadata already held the module entries before the update.
There is no add, resize, or copy of either module in the log. The shared
A/B extents were therefore established before this OTA, by the factory
image or by COTA, not by update_engine.

Skyward's `cota::prepare_modules_in` is an addition for a target that
really is missing the entries; it is not a step the OPPO updater performs.

### Shared-extent recovery test (2026-12-13)

```text
1. cota b --forget
   target B metadata lost my_company_b / my_preload_b
2. cota b
   missing ["my_company", "my_preload"]
3. cota b --apply
   source A extents copied into target B metadata
4. B extents equal A:
   my_company  0..655     linear super 24254464
   my_preload  0..4665431 linear super 24256512
5. fastboot --set-active=b; reboot
   ro.boot.slot_suffix=_b, sys.boot_completed=1
   /my_company  dm-32 my_company-verity
   /my_preload  dm-37 my_preload-verity
6. fastboot --set-active=a; reboot
   ro.boot.slot_suffix=_a, sys.boot_completed=1
```

No super image was flashed. The full OTA path is still behind
`skyward.ota.allow=1`.

### File-backed super rehearsal (2026-12-13)

```text
sparse super -> raw image
skyward cota --super raw --from a --forget b
skyward cota --super raw --from a --apply b
skyward lp --super raw --slot 1
```

The rehearsal caught a real bug: the target module entries were first put in
the A group, so the fix now selects
`qti_dynamic_partitions<target suffix>` explicitly. After the fix:

```text
my_company_b  qti_dynamic_partitions_b  335872
my_preload_b  qti_dynamic_partitions_b  2488041472
extents equal to my_company_a / my_preload_a
```

No device block device was written during this rehearsal.

### Five file-backed rehearsal passes (2026-12-13)

```text
1. zero-size B placeholders
   missing ["my_company","my_preload"] -> apply -> missing []
   correct B group and A extents

2. apply twice
   metadata hash unchanged

3. forget all -> apply
   both modules restored in B group

4. forget my_company only -> apply
   missing ["my_company"]; my_preload untouched

5. source A missing, target B missing
   apply fails "the running super holds no my_company_a"
   target metadata hash unchanged
```

The first pass caught the zero-size placeholder bug; pass 1 also
confirmed the target group fix.

## 2026-12-13 full-OTA attempts (actual47–actual50)

All attempts stopped before writing the payload.

```text
1. B modules missing after booting B
   update_engine: my_company_b is not in super partition metadata

2. AOSP update_engine rebuilds the target metadata with payload
   partitions only; the module entries disappear
   => LD_PRELOAD shim built for RemovePartition / RemoveGroupAndPartitions

3. shim too broad: "Group already exists: cow"
   => selective shim keeps my_company/my_preload, lets cow go

4. shim selective, B populated: ErrorCode::kNotEnoughSpace (60)
5. B cleared to empty: still kNotEnoughSpace (60)
   snapshot path attempts, then "Not using snapshot ... because sideloading"
```

No payload partition was written. B metadata was restored from
`op16-updater/super-metadata-before.bin` and A remained active.

Next: compare `CheckSuperPartitionAllocatableSpace` and the snapshot
required-size calculation with the OPPO updater before another attempt.

## COW free-space finding (2026-12-14)

The failed full-OTA runs stopped at:

```text
Cannot create update snapshots: No space left on device
Not using snapshot on VAB device because sideloading
ErrorCode::kNotEnoughSpace (60)
```

The OPPO local-update log gives:

```text
sum cow partition size   5.38 GiB
initial COW free space   5,778,640,896 bytes
```

Skyward's `cota --clear` removed the target `_b` payload partitions
but left the target `*_b-cow` partitions in the cow group. Those
partitions occupy the same free space the snapshot needs. actual51
removes them too.

Next test:

```text
flash actual51
cota b --clear
lp --slot 1   (no *_b-cow)
cota b --apply   (shared modules, after clearing)
OTA
```

The module entries are still added after a successful payload write in
the current WIP; this ordering is intentionally unverified.
