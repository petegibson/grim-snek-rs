//! Build helper (run on the host): `cargo xtask <command>`; the justfile
//! wraps it.
//!
//! * `dist`: build the bootloader and the firmware (release) and write
//!   `target/dist/grim-snek-bootloader.bin` (ROM ISP image) and
//!   `target/dist/grim-snek-app.dfu.bin` (DFU app package).
//! * `bin <elf> <out>`: bootloader ELF → flat image at flash 0, with the
//!   ROM vector checksum patched and the CRP word checked.
//! * `pack <elf> <out>`: firmware ELF → app package for DFU at 0x8000
//!   (`grim_boot::image` header + the app linked at 0x8100).
//! * `check <bin>`: verify a flash-0 image (checksum + CRP word).
//!
//! Any flash-0 image whose word at 0x2FC is a CRP/NO_ISP pattern (or not the
//! reserved 0xFFFFFFFF) is rejected and no .bin is written.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};

use da2_logic::image;
use grim_boot::image::{header, HEADER_LEN, HEADER_PAGE};
use grim_boot::{APP_END, APP_START, VECTOR_START};

const TARGET: &str = "thumbv6m-none-eabi";
const FLASH_SIZE: u32 = 256 * 1024;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let r = match args.as_slice() {
        ["dist"] => dist(),
        ["bin", elf, out] => elf_to_flashable(Path::new(elf), Path::new(out)),
        ["pack", elf, out] => pack(Path::new(elf), Path::new(out)),
        ["check", bin] => check(Path::new(bin)),
        _ => Err(
            "usage: cargo xtask dist | bin <elf> <out.bin> | pack <elf> <out.dfu.bin> | check <file.bin>"
                .into(),
        ),
    };
    if let Err(e) = r {
        eprintln!("error: {e}");
        exit(1);
    }
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn dist() -> Result<(), String> {
    let root = workspace_root();
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    for package in ["grim-snek-bootloader", "da2-firmware"] {
        let status = Command::new(&cargo)
            .current_dir(&root)
            .args(["build", "--locked", "--release", "--target", TARGET, "-p", package])
            .status()
            .map_err(|e| format!("running cargo: {e}"))?;
        if !status.success() {
            return Err(format!("{package} build failed"));
        }
    }
    let elves = root.join("target").join(TARGET).join("release");
    let dist = root.join("target").join("dist");
    fs::create_dir_all(&dist).map_err(|e| format!("{}: {e}", dist.display()))?;
    elf_to_flashable(
        &elves.join("grim-snek-bootloader"),
        &dist.join("grim-snek-bootloader.bin"),
    )?;
    pack(
        &elves.join("da2-firmware"),
        &dist.join("grim-snek-app.dfu.bin"),
    )
}

fn elf_to_flashable(elf: &Path, out: &Path) -> Result<(), String> {
    let data = fs::read(elf).map_err(|e| format!("{}: {e}", elf.display()))?;
    let mut bin = elf_to_bin(&data, 0, APP_START)?;
    let w7 = image::patch_vector_checksum(&mut bin).map_err(|e| e.to_string())?;
    image::verify(&bin).map_err(|e| e.to_string())?;
    fs::write(out, &bin).map_err(|e| format!("{}: {e}", out.display()))?;
    println!(
        "{}: {} bytes, vector checksum word 7 = {w7:#010x}, CRP word 0x2FC = {:#010x} (no protection)",
        out.display(),
        bin.len(),
        image::CRP_RESERVED_VALUE
    );
    Ok(())
}

/// App package: header page, then the app linked at [`VECTOR_START`].
fn package(app: &[u8]) -> Result<Vec<u8>, String> {
    let h = header(app).map_err(|e| e.to_string())?;
    let mut out = vec![0xFFu8; HEADER_PAGE];
    out[..HEADER_LEN].copy_from_slice(&h);
    out.extend_from_slice(app);
    Ok(out)
}

fn pack(elf: &Path, out: &Path) -> Result<(), String> {
    let data = fs::read(elf).map_err(|e| format!("{}: {e}", elf.display()))?;
    let app = elf_to_bin(&data, VECTOR_START, APP_END)?;
    let pkg = package(&app)?;
    fs::write(out, &pkg).map_err(|e| format!("{}: {e}", out.display()))?;
    println!(
        "{}: {} bytes ({} of {} app bytes used), DFU address {APP_START:#06x}",
        out.display(),
        pkg.len(),
        app.len(),
        APP_END - VECTOR_START
    );
    Ok(())
}

fn check(path: &Path) -> Result<(), String> {
    let bin = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    image::verify(&bin).map_err(|e| e.to_string())?;
    println!(
        "{}: OK (checksum valid, CRP word unprotected)",
        path.display()
    );
    Ok(())
}

/// Minimal ELF32 little-endian reader: copies every PT_LOAD segment with file
/// data whose *load* (physical) address lies in flash into a flat image
/// starting at `start`, gaps filled with 0xFF (erased flash). Segments must
/// lie within `start..end`.
fn elf_to_bin(elf: &[u8], start: u32, end: u32) -> Result<Vec<u8>, String> {
    let u16_at = |o: usize| -> Result<u16, String> {
        elf.get(o..o + 2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .ok_or_else(|| "truncated ELF".to_string())
    };
    let u32_at = |o: usize| -> Result<u32, String> {
        elf.get(o..o + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .ok_or_else(|| "truncated ELF".to_string())
    };
    if elf.get(0..4) != Some(b"\x7fELF".as_slice()) {
        return Err("not an ELF file".into());
    }
    if elf[4] != 1 || elf[5] != 1 {
        return Err("expected a 32-bit little-endian ELF".into());
    }
    let phoff = u32_at(0x1C)? as usize;
    let phentsize = u16_at(0x2A)? as usize;
    let phnum = u16_at(0x2C)? as usize;

    let mut chunks = Vec::new();
    for i in 0..phnum {
        let ph = phoff + i * phentsize;
        let p_type = u32_at(ph)?;
        let offset = u32_at(ph + 4)? as usize;
        let paddr = u32_at(ph + 12)?;
        let filesz = u32_at(ph + 16)? as usize;
        if p_type != 1 || filesz == 0 || paddr >= FLASH_SIZE {
            continue; // not a flash segment (e.g. RAM-only .bss)
        }
        if paddr < start || paddr as u64 + filesz as u64 > end as u64 {
            return Err(format!(
                "segment at {paddr:#x} ({filesz} bytes) is outside {start:#x}..{end:#x}"
            ));
        }
        let bytes = elf
            .get(offset..offset + filesz)
            .ok_or("segment outside file")?;
        chunks.push(((paddr - start) as usize, bytes));
    }
    if chunks.is_empty() {
        return Err("no loadable flash segments".into());
    }
    let len = chunks.iter().map(|(a, b)| a + b.len()).max().unwrap();
    let mut out = vec![0xFFu8; len];
    for (addr, bytes) in chunks {
        out[addr..addr + bytes.len()].copy_from_slice(bytes);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a tiny ELF32 with the given (paddr, data) PT_LOAD segments.
    fn make_elf(segs: &[(u32, &[u8])]) -> Vec<u8> {
        let phoff = 52usize;
        let phentsize = 32usize;
        let mut data_off = phoff + phentsize * segs.len();
        let mut e = vec![0u8; data_off];
        e[0..4].copy_from_slice(b"\x7fELF");
        e[4] = 1; // 32-bit
        e[5] = 1; // little endian
        e[0x1C..0x20].copy_from_slice(&(phoff as u32).to_le_bytes());
        e[0x2A..0x2C].copy_from_slice(&(phentsize as u16).to_le_bytes());
        e[0x2C..0x2E].copy_from_slice(&(segs.len() as u16).to_le_bytes());
        for (i, (paddr, d)) in segs.iter().enumerate() {
            let ph = phoff + i * phentsize;
            e[ph..ph + 4].copy_from_slice(&1u32.to_le_bytes());
            e[ph + 4..ph + 8].copy_from_slice(&(data_off as u32).to_le_bytes());
            e[ph + 8..ph + 12].copy_from_slice(&paddr.to_le_bytes());
            e[ph + 12..ph + 16].copy_from_slice(&paddr.to_le_bytes());
            e[ph + 16..ph + 20].copy_from_slice(&(d.len() as u32).to_le_bytes());
            e[ph + 20..ph + 24].copy_from_slice(&(d.len() as u32).to_le_bytes());
            data_off += d.len();
        }
        for (_, d) in segs {
            e.extend_from_slice(d);
        }
        e
    }

    fn tmp(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("grim-xtask-{name}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn flattens_with_ff_gaps_and_skips_ram() {
        let elf = make_elf(&[(0, &[1, 2, 3, 4]), (8, &[9]), (0x2000_0000, &[7, 7])]);
        assert_eq!(
            elf_to_bin(&elf, 0, APP_START).unwrap(),
            [1, 2, 3, 4, 0xFF, 0xFF, 0xFF, 0xFF, 9]
        );
    }

    #[test]
    fn rejects_non_elf() {
        assert!(elf_to_bin(b"hello world, not an elf at all", 0, APP_START).is_err());
    }

    #[test]
    fn rejects_segments_outside_the_region() {
        let big = [0u8; 16];
        // Bootloader spilling into the app slot.
        let elf = make_elf(&[(APP_START - 8, &big)]);
        assert!(elf_to_bin(&elf, 0, APP_START).is_err());
        // App reaching the sensor init page, or linked at 0.
        let elf = make_elf(&[(APP_END - 8, &big)]);
        assert!(elf_to_bin(&elf, VECTOR_START, APP_END).is_err());
        let elf = make_elf(&[(0, &big)]);
        assert!(elf_to_bin(&elf, VECTOR_START, APP_END).is_err());
    }

    #[test]
    fn packs_an_app_the_bootloader_accepts() {
        let mut app = vec![0u8; 0x200];
        app[0..4].copy_from_slice(&0x2000_ff00u32.to_le_bytes());
        app[4..8].copy_from_slice(&(VECTOR_START + 0x101).to_le_bytes());
        let elf = make_elf(&[(VECTOR_START, &app)]);
        let dir = tmp("pack");
        let (e, o) = (dir.join("app.elf"), dir.join("app.dfu.bin"));
        fs::write(&e, elf).unwrap();
        pack(&e, &o).unwrap();
        let pkg = fs::read(&o).unwrap();
        assert_eq!(pkg.len(), HEADER_PAGE + app.len());
        assert!(grim_boot::image::valid(&pkg));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn crp_pattern_fails_the_pipeline() {
        let mut img = vec![0xFFu8; 0x300];
        img[0x2FC..0x300].copy_from_slice(&0x4E69_7370u32.to_le_bytes());
        let elf = make_elf(&[(0, &img)]);
        let dir = tmp("crp");
        let (e, o) = (dir.join("fw.elf"), dir.join("fw.bin"));
        fs::write(&e, elf).unwrap();
        let err = elf_to_flashable(&e, &o).unwrap_err();
        assert!(err.contains("NO_ISP"), "{err}");
        assert!(!o.exists(), "no .bin may be written for a locked image");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn good_image_passes_pipeline() {
        let mut img = vec![0u8; 0x300];
        img[0..4].copy_from_slice(&0x2001_0000u32.to_le_bytes());
        img[4..8].copy_from_slice(&0x0000_0301u32.to_le_bytes());
        img[0x2FC..0x300].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        let elf = make_elf(&[(0, &img)]);
        let dir = tmp("ok");
        let (e, o) = (dir.join("fw.elf"), dir.join("fw.bin"));
        fs::write(&e, elf).unwrap();
        elf_to_flashable(&e, &o).unwrap();
        let bin = fs::read(&o).unwrap();
        assert_eq!(image::vector_sum(&bin).unwrap(), 0);
        assert!(check(&o).is_ok());
        fs::remove_dir_all(&dir).unwrap();
    }
}
