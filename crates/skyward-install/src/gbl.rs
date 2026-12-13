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
const TA: &str = "/data/adb/modules/gbl_root_hawi/bin/hawi_ta";

/// Whether the module directory exists.
pub fn installed() -> bool {
    Path::new(MODULE).exists()
}

/// Whether the active slot's UefiSecApp carries the module's `bds` entry.
/// This is stronger than the module's own INSTALLED flag, which also
/// requires the qmcs menu and therefore reports false when qmcs is stock.
/// None when the module is not installed.
pub fn applied() -> Result<Option<bool>> {
    if !installed() {
        return Ok(None);
    }
    if !Path::new(TA).exists() {
        return Ok(Some(false));
    }
    for slot in ["a", "b"] {
        let device = format!("/dev/block/by-name/uefisecapp_{slot}");
        let output = Command::new(TA).args(["--menu-path", &device]).output();
        let Ok(output) = output else {
            continue;
        };
        if output.status.success() && is_applied_menu(&String::from_utf8_lossy(&output.stdout)) {
            return Ok(Some(true));
        }
    }
    Ok(Some(false))
}

fn is_applied_menu(menu: &str) -> bool {
    matches!(menu.trim(), "bds")
}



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

#[cfg(test)]
mod tests {
    use super::is_applied_menu;

    #[test]
    fn the_uefisecapp_menu_tells_whether_the_patch_is_applied() {
        assert!(is_applied_menu("bds\n"));
        assert!(!is_applied_menu("none\n"));
        assert!(!is_applied_menu("legacy\n"));
        assert!(!is_applied_menu(""));
    }
}


