//! COTA's module half: OPPO OTAs do not carry `my_company` or
//! `my_preload`, and update_engine expects their base partitions in the
//! inactive slot. This adds empty logical partitions with the running
//! slot's sizes.
//!
//! The contents are not copied. At the target slot's boot, OPPO's
//! `cotad` mounts the module image from the current/backup slot
//! (`find target img in backup slot`). The copy helper is kept only for a
//! system that has no COTA service.

use anyhow::{bail, ensure, Context, Result};
use skyward_vab::{Slot, Whole};
use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

const SUPER: &str = "/dev/block/by-name/super";
const MODULES: [&str; 2] = ["my_company", "my_preload"];

/// Remove the target's module entries, for a test that starts from the
/// same missing state the OPPO updater can encounter.
pub fn forget_modules_in(super_dev: &Path, target: Slot) -> Result<()> {
    let before = skyward_lp::read(super_dev, target.number())?;
    let mut after = before.clone();
    for base in MODULES {
        let full = format!("{base}{}", target.suffix());
        after.remove(&full);
        after.remove(&format!("{full}-cow"));
    }
    if after != before {
        skyward_lp::write(super_dev, &after, &[target.number()]).context("forget the target modules")?;
    }
    Ok(())
}

/// Remove one named target module entry.
pub fn forget_module_in(super_dev: &Path, target: Slot, base: &str) -> Result<()> {
    let before = skyward_lp::read(super_dev, target.number())?;
    let mut after = before.clone();
    let full = format!("{base}{}", target.suffix());
    after.remove(&full);
    after.remove(&format!("{full}-cow"));
    if after != before {
        skyward_lp::write(super_dev, &after, &[target.number()]).context("forget the target module")?;
    }
    Ok(())
}

/// Remove every partition in the target slot, leaving its groups. A normal
/// inactive slot is empty; this reproduces that state for a test.
pub fn clear_target_in(super_dev: &Path, target: Slot) -> Result<()> {
    let before = skyward_lp::read(super_dev, target.number())?;
    let mut after = before.clone();
    let suffix = target.suffix();
    for name in before.partitions.iter().filter_map(|p| p.name.strip_suffix(suffix)) {
        after.remove(&format!("{name}{suffix}"));
    }
    for name in before.partitions.iter().filter_map(|p| p.name.strip_suffix(&format!("{suffix}-cow"))) {
        after.remove(&format!("{name}{suffix}-cow"));
    }
    if after != before {
        skyward_lp::write(super_dev, &after, &[target.number()]).context("clear the target metadata")?;
    }
    Ok(())
}

/// Add `my_company` / `my_preload` to `target` when missing, pointing at
/// the running slot's extents. The OPPO updater does the same: the module
/// partitions are read-only and both slots share the same super extents.
/// No data is copied.
pub fn prepare_modules(target: Slot) -> Result<()> {
    let current = skyward_vab::current_slot()?.context("not an A/B phone")?;
    prepare_modules_in(Path::new(SUPER), current, target)
}

/// The same preparation against a super device or a raw image of one.
pub fn prepare_modules_in(super_dev: &Path, current: Slot, target: Slot) -> Result<()> {
    if target == current {
        bail!("the target slot is the running slot");
    }
    let before = skyward_lp::read(super_dev, target.number()).context("read the target super")?;
    let source = skyward_lp::read(super_dev, current.number()).context("read the running super")?;
    let group = before
        .groups
        .iter()
        .position(|g| g.name == format!("qti_dynamic_partitions{}", target.suffix()))
        .with_context(|| format!("the target super has no {}{} group", "qti_dynamic_partitions", target.suffix()))?;
    let mut after = before.clone();
    for base in MODULES {
        let full = format!("{base}{}", target.suffix());
        if after.partition(&full).is_some_and(|p| p.bytes() > 0) {
            continue;
        }
        let source_full = format!("{base}{}", current.suffix());
        let source_partition = source.partition(&source_full).with_context(|| format!("the running super holds no {source_full}"))?;
        bail_if_zero(source_partition, &source_full)?;
        after.remove(&full);
        after.remove(&format!("{full}-cow"));
        after
            .add_shared(&full, group, source_partition.extents.clone(), source_partition.attributes)
            .with_context(|| format!("add {full}"))?;
    }
    if after != before {
        skyward_lp::write(super_dev, &after, &[target.number()]).context("write the target metadata")?;
        let readback = skyward_lp::read(super_dev, target.number()).context("read back the target metadata")?;
        for base in MODULES {
            let full = format!("{base}{}", target.suffix());
            let source_full = format!("{base}{}", current.suffix());
            let source_partition = source.partition(&source_full).with_context(|| format!("the running super holds no {source_full}"))?;
            let written = readback.partition(&full).with_context(|| format!("read back {full}"))?;
            ensure!(
                written.extents == source_partition.extents,
                "{full} does not point at the running slot's extents after the write"
            );
        }
    }
    Ok(())
}

fn bail_if_zero(partition: &skyward_lp::Partition, name: &str) -> Result<()> {
    if partition.bytes() == 0 {
        bail!("{name} holds no data");
    }
    Ok(())
}

/// Copy the module data from the running slot into an already prepared
/// target. Only for systems without COTA.
pub fn copy_modules(current: Slot, target: Slot) -> Result<()> {
    for base in MODULES {
        let source = skyward_vab::map_whole(current, base, &format!("skyward-cota-src-{base}"), true)
            .with_context(|| format!("map the running {base}"))?;
        let destination = skyward_vab::map_whole(target, base, &format!("skyward-cota-dst-{base}"), false)
            .with_context(|| format!("map the target {base}"))?;
        let result = copy_whole(&source, &destination);
        let _ = skyward_vab::unmap_whole(&destination);
        let _ = skyward_vab::unmap_whole(&source);
        result.with_context(|| format!("copy {base}"))?;
    }
    Ok(())
}

fn copy_whole(source: &Whole, destination: &Whole) -> Result<()> {
    if source.size != destination.size {
        bail!("source holds {} bytes and destination {} bytes", source.size, destination.size);
    }
    let mut from = File::open(&source.device).with_context(|| format!("open {}", source.device.display()))?;
    let mut to = OpenOptions::new()
        .write(true)
        .open(&destination.device)
        .with_context(|| format!("open {}", destination.device.display()))?;
    io::copy(&mut from, &mut to).with_context(|| format!("copy {} to {}", source.device.display(), destination.device.display()))?;
    to.sync_all().with_context(|| format!("flush {}", destination.device.display()))?;
    Ok(())
}

/// The base names a target is missing for the module copy.
pub fn missing_modules(target: Slot) -> Result<Vec<&'static str>> {
    missing_modules_in(Path::new(SUPER), target)
}

pub fn missing_modules_in(super_dev: &Path, target: Slot) -> Result<Vec<&'static str>> {
    let md = skyward_lp::read(super_dev, target.number())?;
    Ok(MODULES
        .into_iter()
        .filter(|base| md.partition(&format!("{base}{}", target.suffix())).map_or(true, |p| p.bytes() == 0))
        .collect())
}

