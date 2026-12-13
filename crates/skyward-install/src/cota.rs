//! COTA's module half: OPPO OTAs do not carry `my_company` or
//! `my_preload`, and update_engine expects their base partitions in the
//! inactive slot. This adds empty logical partitions with the running
//! slot's sizes.
//!
//! The contents are not copied. At the target slot's boot, OPPO's
//! `cotad` mounts the module image from the current/backup slot
//! (`find target img in backup slot`). The copy helper is kept only for a
//! system that has no COTA service.

use anyhow::{bail, Context, Result};
use skyward_vab::{Slot, Whole};
use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

const SUPER: &str = "/dev/block/by-name/super";
const MODULES: [&str; 2] = ["my_company", "my_preload"];

/// Add `my_company` / `my_preload` to `target` when missing, using the
/// running slot's sizes, then copy the running slot's data into them. The
/// measurements from the OPPO updater show the target's my_preload is
/// byte-for-byte the running slot's, not an empty placeholder.
pub fn prepare_modules(target: Slot) -> Result<()> {
    let current = skyward_vab::current_slot()?.context("not an A/B phone")?;
    if target == current {
        bail!("the target slot is the running slot");
    }
    let before = skyward_lp::read(Path::new(SUPER), target.number()).context("read the target super")?;
    let source = skyward_lp::read(Path::new(SUPER), current.number()).context("read the running super")?;
    let group = before
        .groups
        .iter()
        .position(|g| g.name.starts_with("qti_dynamic_partitions"))
        .context("the target super has no dynamic partition group")?;
    let mut after = before.clone();
    for base in MODULES {
        let full = format!("{base}{}", target.suffix());
        if after.partition(&full).is_some() {
            continue;
        }
        let source_full = format!("{base}{}", current.suffix());
        let source_partition = source.partition(&source_full).with_context(|| format!("the running super holds no {source_full}"))?;
        after.remove(&format!("{full}-cow"));
        after.add(&full, group, source_partition.bytes(), 0).with_context(|| format!("add {full}"))?;
    }
    if after != before {
        skyward_lp::write(Path::new(SUPER), &after, &[target.number()]).context("write the target metadata")?;
    }
    if let Err(e) = copy_modules(current, target) {
        let _ = skyward_lp::write(Path::new(SUPER), &before, &[target.number()]);
        return Err(e);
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
    let md = skyward_lp::read(Path::new(SUPER), target.number())?;
    Ok(MODULES
        .into_iter()
        .filter(|base| md.partition(&format!("{base}{}", target.suffix())).is_none())
        .collect())
}
