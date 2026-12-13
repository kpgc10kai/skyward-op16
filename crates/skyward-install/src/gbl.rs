//! Applying the gbl-root-hawi module's inactive-slot patch after an OTA.
//!
//! The module owns the bootloader-specific work; Skyward only runs its
//! script with the options the user chose, before splicing its own recovery
//! fragment into vendor_boot.

use anyhow::{bail, Context, Result};
use std::fs;
use std::path::Path;
use std::process::Command;

const MODULE: &str = "/data/adb/modules/gbl_root_hawi";
const SCRIPT: &str = "/data/adb/modules/gbl_root_hawi/bin/bl_flasher.sh";

/// Whether the module directory exists.
pub fn installed() -> bool {
    Path::new(MODULE).exists()
}

/// Whether the module reports itself as applied, from its `status` command.
/// None when the module is not installed.
pub fn applied() -> Result<Option<bool>> {
    if !installed() {
        return Ok(None);
    }
    if !Path::new(SCRIPT).exists() {
        return Ok(Some(false));
    }
    // hawi_is_installed looks at /mnt/vendor/persist/efisp and
    // /mnt/vendor/qmcs/EFI/Boot. The recovery does not mount qmcs by
    // default, so without this the status says INSTALLED=0 even when the
    // module is applied.
    let mounted = mount_qmcs()?;
    let output = Command::new("/system/bin/sh")
        .arg(SCRIPT)
        .arg("status")
        .output()
        .with_context(|| format!("run {SCRIPT} status"))?;
    if mounted {
        let _ = Command::new("/system/bin/umount").arg("/mnt/vendor/qmcs").status();
    }
    if !output.status.success() {
        return Ok(Some(false));
    }
    Ok(Some(parse_installed(&String::from_utf8_lossy(&output.stdout)).unwrap_or(false)))
}

fn mount_qmcs() -> Result<bool> {
    let path = Path::new("/mnt/vendor/qmcs");
    fs::create_dir_all(path).with_context(|| format!("create {}", path.display()))?;
    let mounts = fs::read_to_string("/proc/mounts").context("read /proc/mounts")?;
    if mounts.lines().any(|line| line.split_whitespace().nth(1) == Some("/mnt/vendor/qmcs")) {
        return Ok(false);
    }
    let status = Command::new("/system/bin/mount")
        .args(["-o", "ro", "/dev/block/by-name/qmcs", "/mnt/vendor/qmcs"])
        .status()
        .context("mount qmcs read-only")?;
    Ok(status.success())
}

fn parse_installed(status: &str) -> Option<bool> {
    status
        .split('|')
        .find_map(|field| field.strip_prefix("INSTALLED="))
        .and_then(|value| value.trim().parse::<u8>().ok())
        .map(|value| value == 1)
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
    use super::parse_installed;

    #[test]
    fn status_reports_whether_it_is_applied() {
        assert_eq!(parse_installed("CURRENT_SLOT=_b|STATE=idle|INSTALLED=1\n"), Some(true));
        assert_eq!(parse_installed("CURRENT_SLOT=_b|STATE=idle|INSTALLED=0\n"), Some(false));
        assert_eq!(parse_installed("CURRENT_SLOT=_b|STATE=idle\n"), None);
    }
}

