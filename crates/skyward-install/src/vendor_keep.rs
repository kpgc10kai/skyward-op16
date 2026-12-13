//! Keeping Skyward's recovery fragment when an install writes a whole
//! vendor_boot image.

use crate::image;
use crate::keep::Held;
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use skyward_bootimg::vendor_boot::VendorBoot;
use skyward_vab::Slot;
use std::fs::File;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

/// The Skyward recovery fragment held from the current slot, and what each
/// slot's vendor_boot held before an install, slot A first.
pub struct VendorKept {
    dir: PathBuf,
    fragment: Vec<u8>,
    own: [u8; 32],
    before: [Held; 2],
}

impl VendorKept {
    /// Hold the recovery fragment of `current`'s vendor_boot. None when this
    /// phone does not keep recovery in vendor_boot, or the fragment is gone.
    pub fn hold(dir: &Path, current: Slot) -> Result<Option<Self>> {
        if skyward_config::Carrier::detect(dir) != skyward_config::Carrier::VendorBoot {
            return Ok(None);
        }
        let (a, _, _) = read(&image::device(dir, "vendor_boot", Slot::A))?;
        let (b, _, _) = read(&image::device(dir, "vendor_boot", Slot::B))?;
        let (_, _, fragment) = read(&image::device(dir, "vendor_boot", current))?;
        if fragment.is_empty() {
            return Ok(None);
        }
        let own: [u8; 32] = Sha256::digest(&fragment).into();
        Ok(Some(Self { dir: dir.to_path_buf(), fragment, own, before: [a, b] }))
    }

    /// The slots that need the fragment back, by what their vendor_boot holds
    /// now; `next` is the slot that starts next.
    pub fn wanted(&self, next: Slot) -> Result<Vec<Slot>> {
        let mut slots = Vec::new();
        for slot in [Slot::A, Slot::B] {
            let (held, _, fragment) = read(&image::device(&self.dir, "vendor_boot", slot))?;
            let ours: [u8; 32] = Sha256::digest(&fragment).into();
            let ours = ours == self.own;
            let write = if slot == next {
                !ours
            } else {
                held.digest != self.before[slot.number() as usize].digest && !ours
            };
            if write {
                slots.push(slot);
            }
        }
        Ok(slots)
    }

    /// Splice the held fragment into each slot's current vendor_boot, keeping
    /// that image's other fragments, DTB and bootconfig.
    pub fn write(&self, slots: &[Slot], progress: &mut dyn FnMut(u64, u64)) -> Result<()> {
        let total = slots.len() as u64;
        for (i, &slot) in slots.iter().enumerate() {
            let device = image::device(&self.dir, "vendor_boot", slot);
            let current = std::fs::read(&device).with_context(|| format!("read {}", device.display()))?;
            let spliced = VendorBoot::splice_recovery(&current, &self.fragment)
                .with_context(|| format!("splice the recovery into {}", device.display()))?;
            let mut cursor = Cursor::new(&spliced);
            image::write(&mut cursor, &crate::image::Layout::whole(spliced.len() as u64), std::slice::from_ref(&device), false, &mut |_, _| {})?;
            progress((i + 1) as u64, total);
        }
        Ok(())
    }
}

/// What `path` holds, its full digest, and the recovery fragment.
fn read(path: &Path) -> Result<(Held, Vec<u8>, Vec<u8>)> {
    let mut file = File::open(path).with_context(|| format!("open {}", path.display()))?;
    image::drop_cache(&file).with_context(|| format!("drop the cached pages of {}", path.display()))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).with_context(|| format!("read {}", path.display()))?;
    let vendor = VendorBoot::parse(&bytes).with_context(|| format!("parse {}", path.display()))?;
    let index = vendor.recovery_index().with_context(|| format!("find recovery in {}", path.display()))?;
    Ok((Held { digest: Sha256::digest(&bytes).into(), skyward: true }, bytes, vendor.fragments[index].data.clone()))
}
