//! Applying the gbl-root-hawi module's inactive-slot patch after an OTA.
//!
//! The module owns the bootloader-specific work; Skyward only runs its
//! script with the options the user chose, before splicing its own recovery
//! fragment into vendor_boot.

use anyhow::{bail, Context, Result};
use std::path::Path;
use std::process::Command;

const MODULE: &str = "/data/adb/modules/gbl_root_hawi";
const SCRIPT: &str = "/data/adb/modules/gbl_root_hawi/bin/bl_flasher.sh";

/// Patch the inactive slot with gbl-root-hawi, if the module is installed.
///
/// `qmcs` keeps the qmcs menu in step; `vendor_boot` and `init_boot` ask the
/// module for its optional fragment patches. UefiSecApp is patched by the
/// module in every case.
pub fn patch_inactive(qmcs: bool, vendor_boot: bool, init_boot: bool) -> Result<()> {
    if !Path::new(MODULE).exists() {
        return Ok(());
    }
    if !Path::new(SCRIPT).exists() {
        bail!("{SCRIPT} is missing");
    }
    let mut mode = vec!["update-qmcs".to_string(), format!("qmcs={}", u8::from(qmcs))];
    if vendor_boot {
        mode.push("vendor_boot=1".to_string());
    }
    if init_boot {
        mode.push("first_stage=1".to_string());
    }
    let mode = mode.join(",");
    let output = Command::new("/system/bin/sh")
        .arg(SCRIPT)
        .arg("flash")
        .arg(&mode)
        .arg("other")
        .output()
        .with_context(|| format!("run {SCRIPT}"))?;
    let text = format!(
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if !output.status.success() {
        bail!("gbl-root-hawi patch failed ({:?})\n{text}", output.status.code());
    }
    let _ = skyward_sys::kmsg(&format!("install: gbl-root-hawi {mode}: {text}"));
    Ok(())
}

