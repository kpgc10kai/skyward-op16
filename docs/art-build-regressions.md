# art build regression log

## Builds

| image | result | notes |
|---|---|---|
| actual9 | good | Phoenix timer still present; rebooted every ~5 min |
| actual10 | booted | MTP debug logging; not fully tested |
| actual11 | good | Phoenix stopped; UI, touch, ADB, decrypt, backup, restore |
| actual12 | failed | no ADB, no fastboot, touch dead after boot |
| actual13 | failed | same as actual12 with the MTP switch change reverted |

## What actual13 rules out

actual13 keeps the original MTP port switch, so the MTP change is not what
broke USB. The difference from actual11 is the carrier / install / bootimg
changes:

```text
0f9a447  carrier in DeviceConfig
a8894a2  install guard
a4fdbe9  Carrier::detect
1ce1620  move vendor_boot parser into skyward-bootimg
afe61cd  splice_recovery helper
```

## Suspects

```text
- DeviceConfig::load now sees carrier and art.toml sets vendor_boot
- packer now uses skyward_bootimg::vendor_boot after the module move
- the new carrier guard changes image target selection
```

The USB setup in recovery() runs before DeviceConfig::load, so a config
failure alone should not remove ADB. The packer output should be checked
against actual11 at the fragment/table level.

## Next

```text
1. recover actual11 on slot B
2. rebuild with only the carrier config change
3. rebuild with only the packer module move
4. bisect which one makes the image unbootable
```

No device write is part of this log.
