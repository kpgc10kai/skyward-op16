//! COTA's job for the module partitions: OPPO OTAs do not carry
//! `my_company` or `my_preload`, and update_engine expects them in the
//! inactive slot. This copies the running slot's modules into the inactive
//! slot as plain logical partitions, before an OTA.
//!
//! This is only the module half of COTA. It does not create or merge the
//! system partitions' COW snapshots; update_engine owns those.

use anyhow::{bail, Context, Result};
use skyward_vab::{Slot, Whole};
use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

const SUPER: &str = "/dev/block/by-name/super";
const MODULES: [&str; 2] = ["my_company", "my_preload"];

/// Copy the running slot's module partitions into `target`, adding them to
/// the target's metadata when they are not there yet.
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
        let source_full = format!("{base}{}", current.suffix());
        let source_partition = source
            .partition(&source_full)
            .with_context(|| format!("the running super holds no {source_full}"))?;
        after.remove(&full);
        after.remove(&format!("{full}-cow"));
        after.add(&full, group, source_partition.bytes(), 0).with_context(|| format!("add {full}"))?;
    }
    if let Err(e) = skyward_lp::write(Path::new(SUPER), &after, &[target.number()]) {
        return Err(e).context("write the target metadata");
    }
    let copied = copy_modules(current, target);
    if let Err(e) = copied {
        let _ = skyward_lp::write(Path::new(SUPER), &before, &[target.number()]);
        return Err(e);
    }
    Ok(())
}

fn copy_modules(current: Slot, target: Slot) -> Result<()> {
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
