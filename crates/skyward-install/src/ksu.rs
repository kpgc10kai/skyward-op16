//! Patching the inactive slot's init_boot with the installed KernelSU.

use anyhow::{bail, Context, Result};
use skyward_vab::Slot;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Command;

const KSUD: [&str; 2] = ["/data/adb/ksud", "/data/adb/ksu/bin/ksud"];
const WORK: &str = "/data/local/tmp/skyward-ksu";

/// Patch the inactive slot's init_boot with KernelSU's own tool, then write
/// the patched image to `target` and read it back. None when KernelSU is
/// not installed.
pub fn patch_inactive_init_boot(target: Slot) -> Result<()> {
    let ksud = KSUD.iter().find(|path| Path::new(path).exists());
    let Some(ksud) = ksud else {
        let _ = skyward_sys::kmsg("install: no KernelSU ksud, leaving init_boot stock");
        return Ok(());
    };
    fs::create_dir_all(WORK).with_context(|| format!("create {WORK}"))?;
    for entry in fs::read_dir(WORK).context("list the KernelSU work directory")? {
        let path = entry?.path();
        if path.is_file() {
            let _ = fs::remove_file(path);
        }
    }
    // --ota makes ksud read the inactive slot. -o only writes the output;
    // Skyward writes the chosen target itself so the slot is explicit.
    let output = Command::new(ksud)
        .args(["boot-patch", "--partition", "init_boot", "--ota", "-o", WORK])
        .output()
        .with_context(|| format!("run {ksud} boot-patch"))?;
    let text = format!(
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if !output.status.success() {
        bail!("KernelSU init_boot patch failed ({:?})\n{text}", output.status.code());
    }
    let patched = fs::read_dir(WORK)
        .context("list the KernelSU output")?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "img"))
        .max_by_key(|path| fs::metadata(path).and_then(|meta| meta.modified()).ok())
        .with_context(|| format!("no patched image in {WORK}\n{text}"))?;
    let bytes = fs::read(&patched).with_context(|| format!("read {}", patched.display()))?;
    let device: PathBuf = Path::new(skyward_block::BY_NAME).join(format!("init_boot_{}", target.suffix()));
    let mut image = Cursor::new(&bytes);
    crate::image::flash(&mut image, bytes.len() as u64, std::slice::from_ref(&device), &mut |_, _| {})
        .with_context(|| format!("write {}", device.display()))?;
    let _ = skyward_sys::kmsg(&format!("install: KernelSU patched {} ({} bytes)", device.display(), bytes.len()));
    Ok(())
}

