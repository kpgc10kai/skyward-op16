//! Android vendor_boot v4 images.
//!
//! A v4 image carries a table of vendor ramdisk fragments after the DTB. The
//! OnePlus 16 keeps recovery in the fragment whose type is 2 and whose name is
//! `recovery`; the other fragments, the DTB, the bootconfig and the header
//! fields must survive a repack unchanged.

use anyhow::{bail, ensure, Context, Result};

const MAGIC: &[u8; 8] = b"VNDRBOOT";
const HEADER_SIZE: usize = 2128;
const PAGE_SIZE: u32 = 4096;
const TABLE_ENTRY_SIZE: usize = 108;
const NAME_SIZE: usize = 32;
const BOARD_ID_WORDS: usize = 16;

#[derive(Clone, Debug)]
pub struct Fragment {
    pub ramdisk_type: u32,
    pub name: [u8; NAME_SIZE],
    pub board_id: [u32; BOARD_ID_WORDS],
    pub data: Vec<u8>,
}

impl Fragment {
    pub fn name_str(&self) -> String {
        let end = self.name.iter().position(|&b| b == 0).unwrap_or(NAME_SIZE);
        String::from_utf8_lossy(&self.name[..end]).into_owned()
    }

    #[allow(dead_code)]
    fn is_recovery(&self) -> bool {
        self.ramdisk_type == 2 && self.name_str() == "recovery"
    }
}

#[derive(Clone, Debug)]
pub struct VendorBoot {
    pub header: [u8; HEADER_SIZE],
    pub dtb: Vec<u8>,
    pub bootconfig: Vec<u8>,
    pub fragments: Vec<Fragment>,
}

fn u32_at(bytes: &[u8], at: usize) -> Result<u32> {
    let slice = bytes.get(at..at + 4).context("vendor_boot header is short")?;
    Ok(u32::from_le_bytes(slice.try_into().expect("four bytes")))
}

fn put_u32(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

fn align(value: usize) -> Result<usize> {
    let page = PAGE_SIZE as usize;
    value.checked_add(page - 1).map(|v| v / page * page).context("vendor_boot size overflows")
}

impl VendorBoot {
    /// Replace the one recovery fragment in `vendor` with `ramdisk`, keeping
    /// the other fragments, the DTB and the bootconfig.
    pub fn splice_recovery(vendor: &[u8], ramdisk: &[u8]) -> Result<Vec<u8>> {
        let mut image = Self::parse(vendor)?;
        let index = image.recovery_index()?;
        image.replace_fragment(index, ramdisk.to_vec())?;
        image.to_bytes()
    }

    pub fn parse(bytes: &[u8]) -> Result<Self> {
        ensure!(bytes.len() >= HEADER_SIZE, "vendor_boot is shorter than its header");
        ensure!(&bytes[..8] == MAGIC, "not a VNDRBOOT image");

        let header_version = u32_at(bytes, 8)?;
        ensure!(header_version == 4, "vendor_boot header version {header_version} is not 4");
        let page_size = u32_at(bytes, 12)?;
        ensure!(page_size == PAGE_SIZE, "vendor_boot page size {page_size} is not 4096");

        let header_size = u32_at(bytes, 0x830)? as usize;
        ensure!(header_size == HEADER_SIZE, "vendor_boot header size {header_size} is not {HEADER_SIZE}");

        let vendor_ramdisk_size = u32_at(bytes, 0x18)? as usize;
        let dtb_size = u32_at(bytes, 0x834)? as usize;
        let table_size = u32_at(bytes, 0x840)? as usize;
        let table_count = u32_at(bytes, 0x844)? as usize;
        let table_entry_size = u32_at(bytes, 0x848)? as usize;
        let bootconfig_size = u32_at(bytes, 0x84c)? as usize;

        ensure!(table_entry_size == TABLE_ENTRY_SIZE, "vendor_boot table entry size {table_entry_size} is not {TABLE_ENTRY_SIZE}");
        ensure!(table_size == table_count.checked_mul(TABLE_ENTRY_SIZE).context("table size overflows")?, "vendor_boot table size does not match its entry count");

        let ramdisk_start = PAGE_SIZE as usize;
        let ramdisk_end = ramdisk_start.checked_add(vendor_ramdisk_size).context("ramdisk size overflows")?;
        ensure!(ramdisk_end <= bytes.len(), "vendor_boot ramdisk is truncated");

        let dtb_start = align(ramdisk_end)?;
        let dtb_end = dtb_start.checked_add(dtb_size).context("dtb size overflows")?;
        ensure!(dtb_end <= bytes.len(), "vendor_boot dtb is truncated");

        let table_start = align(dtb_end)?;
        let table_end = table_start.checked_add(table_size).context("table size overflows")?;
        ensure!(table_end <= bytes.len(), "vendor_boot table is truncated");

        let bootconfig_start = align(table_end)?;
        let bootconfig_end = bootconfig_start.checked_add(bootconfig_size).context("bootconfig size overflows")?;
        ensure!(bootconfig_end <= bytes.len(), "vendor_boot bootconfig is truncated");

        let mut fragments = Vec::with_capacity(table_count);
        for index in 0..table_count {
            let entry = table_start + index * TABLE_ENTRY_SIZE;
            let size = u32_at(bytes, entry)? as usize;
            let offset = u32_at(bytes, entry + 4)? as usize;
            let ramdisk_type = u32_at(bytes, entry + 8)?;
            let name: [u8; NAME_SIZE] = bytes[entry + 12..entry + 12 + NAME_SIZE]
                .try_into()
                .expect("fixed name size");
            let mut board_id = [0u32; BOARD_ID_WORDS];
            for (word, slot) in board_id.iter_mut().enumerate() {
                *slot = u32_at(bytes, entry + 44 + word * 4)?;
            }
            let start = ramdisk_start.checked_add(offset).context("fragment offset overflows")?;
            let end = start.checked_add(size).context("fragment size overflows")?;
            ensure!(end <= ramdisk_end, "vendor_boot fragment {index} is outside the vendor ramdisk");
            fragments.push(Fragment {
                ramdisk_type,
                name,
                board_id,
                data: bytes[start..end].to_vec(),
            });
        }

        let mut header = [0u8; HEADER_SIZE];
        header.copy_from_slice(&bytes[..HEADER_SIZE]);
        Ok(Self {
            header,
            dtb: bytes[dtb_start..dtb_end].to_vec(),
            bootconfig: bytes[bootconfig_start..bootconfig_end].to_vec(),
            fragments,
        })
    }

    #[allow(dead_code)]
    pub fn recovery_index(&self) -> Result<usize> {
        let matches: Vec<usize> = self
            .fragments
            .iter()
            .enumerate()
            .filter_map(|(index, fragment)| fragment.is_recovery().then_some(index))
            .collect();
        match matches.as_slice() {
            [index] => Ok(*index),
            [] => bail!("vendor_boot has no recovery fragment"),
            _ => bail!("vendor_boot has more than one recovery fragment"),
        }
    }

    pub fn replace_fragment(&mut self, index: usize, data: Vec<u8>) -> Result<()> {
        let fragment = self.fragments.get_mut(index).context("fragment index out of range")?;
        fragment.data = data;
        Ok(())
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        ensure!(!self.fragments.is_empty(), "vendor_boot has no fragments");

        let vendor_ramdisk_size = self
            .fragments
            .iter()
            .try_fold(0usize, |sum, fragment| sum.checked_add(fragment.data.len()))
            .context("vendor ramdisk size overflows")?;
        let table_size = self.fragments.len().checked_mul(TABLE_ENTRY_SIZE).context("table size overflows")?;

        let mut header = self.header;
        put_u32(&mut header, 0x18, u32::try_from(vendor_ramdisk_size).context("vendor ramdisk is too large")?);
        put_u32(&mut header, 0x840, u32::try_from(table_size).context("table is too large")?);
        put_u32(&mut header, 0x844, u32::try_from(self.fragments.len()).context("too many fragments")?);
        put_u32(&mut header, 0x848, TABLE_ENTRY_SIZE as u32);

        let mut out = Vec::new();
        out.extend_from_slice(&header);
        out.resize(align(HEADER_SIZE)?, 0);
        let ramdisk_start = out.len();
        let mut offsets = Vec::with_capacity(self.fragments.len());
        for fragment in &self.fragments {
            offsets.push(u32::try_from(out.len() - ramdisk_start).context("fragment offset is too large")?);
            out.extend_from_slice(&fragment.data);
        }
        out.resize(align(out.len())?, 0);
        out.extend_from_slice(&self.dtb);
        out.resize(align(out.len())?, 0);
        let table_start = out.len();
        out.resize(table_start + table_size, 0);
        for (index, fragment) in self.fragments.iter().enumerate() {
            let entry = table_start + index * TABLE_ENTRY_SIZE;
            put_u32(&mut out, entry, u32::try_from(fragment.data.len()).context("fragment is too large")?);
            put_u32(&mut out, entry + 4, offsets[index]);
            put_u32(&mut out, entry + 8, fragment.ramdisk_type);
            out[entry + 12..entry + 12 + NAME_SIZE].copy_from_slice(&fragment.name);
            for (word, value) in fragment.board_id.iter().enumerate() {
                put_u32(&mut out, entry + 44 + word * 4, *value);
            }
        }
        out.resize(align(out.len())?, 0);
        out.extend_from_slice(&self.bootconfig);
        out.resize(align(out.len())?, 0);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<u8> {
        let recovery = vec![0xAA; 7];
        let mut image = VendorBoot {
            header: [0u8; HEADER_SIZE],
            dtb: vec![0xDD; 5],
            bootconfig: vec![0xCC; 3],
            fragments: vec![
                Fragment { ramdisk_type: 1, name: [0; NAME_SIZE], board_id: [0; BOARD_ID_WORDS], data: vec![0x11; 9] },
                Fragment { ramdisk_type: 2, name: {
                    let mut name = [0; NAME_SIZE];
                    name[..8].copy_from_slice(b"recovery");
                    name
                }, board_id: [0; BOARD_ID_WORDS], data: recovery },
                Fragment { ramdisk_type: 0, name: {
                    let mut name = [0; NAME_SIZE];
                    name[..3].copy_from_slice(b"16K");
                    name
                }, board_id: [0; BOARD_ID_WORDS], data: vec![0x22; 4] },
            ],
        };
        image.header[..8].copy_from_slice(MAGIC);
        put_u32(&mut image.header, 8, 4);
        put_u32(&mut image.header, 12, PAGE_SIZE);
        put_u32(&mut image.header, 0x830, HEADER_SIZE as u32);
        put_u32(&mut image.header, 0x834, image.dtb.len() as u32);
        put_u32(&mut image.header, 0x840, (image.fragments.len() * TABLE_ENTRY_SIZE) as u32);
        put_u32(&mut image.header, 0x844, image.fragments.len() as u32);
        put_u32(&mut image.header, 0x848, TABLE_ENTRY_SIZE as u32);
        put_u32(&mut image.header, 0x84c, image.bootconfig.len() as u32);
        image.to_bytes().unwrap()
    }

    #[test]
    fn parses_and_repacks_unchanged() {
        let bytes = fixture();
        let image = VendorBoot::parse(&bytes).unwrap();
        assert_eq!(image.recovery_index().unwrap(), 1);
        assert_eq!(image.to_bytes().unwrap(), bytes);
    }

    #[test]
    fn replaces_only_the_recovery_fragment() {
        let bytes = fixture();
        let mut image = VendorBoot::parse(&bytes).unwrap();
        let index = image.recovery_index().unwrap();
        image.replace_fragment(index, vec![0xBB; 11]).unwrap();
        let rebuilt = image.to_bytes().unwrap();
        let again = VendorBoot::parse(&rebuilt).unwrap();
        assert_eq!(again.fragments[0].data, vec![0x11; 9]);
        assert_eq!(again.fragments[1].data, vec![0xBB; 11]);
        assert_eq!(again.fragments[2].data, vec![0x22; 4]);
        assert_eq!(again.dtb, vec![0xDD; 5]);
        assert_eq!(again.bootconfig, vec![0xCC; 3]);
    }

    #[test]
    fn splices_a_recovery_ramdisk_and_keeps_the_rest() {
        let bytes = fixture();
        let rebuilt = VendorBoot::splice_recovery(&bytes, &[0xEE; 13]).unwrap();
        let image = VendorBoot::parse(&rebuilt).unwrap();
        assert_eq!(image.fragments[0].data, vec![0x11; 9]);
        assert_eq!(image.fragments[1].data, vec![0xEE; 13]);
        assert_eq!(image.fragments[2].data, vec![0x22; 4]);
        assert_eq!(image.dtb, vec![0xDD; 5]);
        assert_eq!(image.bootconfig, vec![0xCC; 3]);
    }

    #[test]
    fn rejects_a_missing_recovery_fragment() {
        let bytes = fixture();
        let mut image = VendorBoot::parse(&bytes).unwrap();
        image.fragments[1].ramdisk_type = 1;
        assert!(image.recovery_index().is_err());
    }
}
