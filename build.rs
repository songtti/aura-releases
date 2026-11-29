use std::{env, fs, path::PathBuf};

fn word(output: &mut Vec<u8>, value: u16) {
    output.extend(value.to_le_bytes());
}

fn dword(output: &mut Vec<u8>, value: usize) {
    output.extend(u32::try_from(value).unwrap().to_le_bytes());
}

fn directory(output: &mut Vec<u8>, count: usize) {
    output.extend([0; 14]);
    word(output, count as u16);
}

fn entry(output: &mut Vec<u8>, id: usize, offset: usize, is_directory: bool) {
    dword(output, id);
    dword(output, offset | if is_directory { 0x8000_0000 } else { 0 });
}

fn section_header(output: &mut Vec<u8>, name: &[u8; 8], length: usize, offset: usize, reloc: usize, count: usize) {
    output.extend(name);
    for value in [0, 0, length, offset, reloc, 0] { dword(output, value); }
    word(output, count as u16);
    word(output, 0);
    dword(output, 0x4030_0040); // Read-only initialized data, aligned to four bytes.
}

fn icon_object(ico: &[u8]) -> Vec<u8> {
    assert_eq!(&ico[..4], &[0, 0, 1, 0], "invalid ICO header");
    let count = u16::from_le_bytes(ico[4..6].try_into().unwrap()) as usize;
    let mut images = Vec::with_capacity(count + 1);
    let mut group = ico[..6].to_vec();
    for i in 0..count {
        let start = 6 + i * 16;
        let info = &ico[start..start + 16];
        let length = u32::from_le_bytes(info[8..12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(info[12..16].try_into().unwrap()) as usize;
        images.push(&ico[offset..offset + length]);
        group.extend(&info[..12]);
        word(&mut group, (i + 1) as u16);
    }
    images.push(&group);

    // PE resource tree: type -> resource ID -> language -> image data.
    let root_size = 16 + 8 * 2;
    let icon_type = root_size;
    let group_type = icon_type + 16 + 8 * count;
    let languages = group_type + 16 + 8;
    let data_entries = languages + 24 * images.len();
    let mut index = Vec::new();
    directory(&mut index, 2);
    entry(&mut index, 3, icon_type, true); // RT_ICON
    entry(&mut index, 14, group_type, true); // RT_GROUP_ICON
    directory(&mut index, count);
    for i in 0..count { entry(&mut index, i + 1, languages + 24 * i, true); }
    directory(&mut index, 1);
    entry(&mut index, 101, languages + 24 * count, true);
    for i in 0..images.len() {
        directory(&mut index, 1);
        entry(&mut index, 0, data_entries + 16 * i, false);
    }

    let mut payload = Vec::new();
    let mut relocations = Vec::new();
    for image in &images {
        dword(&mut relocations, index.len());
        dword(&mut relocations, 0); // Symbol at the start of .rsrc$02.
        word(&mut relocations, 3); // IMAGE_REL_AMD64_ADDR32NB, the linked RVA.
        dword(&mut index, payload.len());
        dword(&mut index, image.len());
        dword(&mut index, 0);
        dword(&mut index, 0);
        payload.extend_from_slice(image);
        payload.resize(payload.len().div_ceil(4) * 4, 0);
    }

    let index_offset = 20 + 40 * 2;
    let reloc_offset = index_offset + index.len();
    let payload_offset = (reloc_offset + relocations.len()).div_ceil(4) * 4;
    let mut output = Vec::new();
    word(&mut output, 0x8664); // COFF AMD64
    word(&mut output, 2);
    dword(&mut output, 0);
    dword(&mut output, payload_offset + payload.len());
    dword(&mut output, 1);
    word(&mut output, 0);
    word(&mut output, 0);
    section_header(&mut output, b".rsrc$01", index.len(), index_offset, reloc_offset, images.len());
    section_header(&mut output, b".rsrc$02", payload.len(), payload_offset, 0, 0);
    output.extend(index);
    output.extend(relocations);
    output.resize(payload_offset, 0);
    output.extend(payload);
    output.extend(b".rsrc$02");
    dword(&mut output, 0);
    word(&mut output, 2); // Symbol's section number.
    word(&mut output, 0);
    output.extend([3, 0]); // Static storage class, no auxiliary record.
    dword(&mut output, 4); // Empty string table.
    output
}

fn main() {
    let source = "src/web/aura.ico";
    println!("cargo:rerun-if-changed={source}");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") ||
        env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("x86_64") { return; }

    let ico = fs::read(source).expect("read Windows application icon");
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("aura-icon.obj");
    fs::write(&path, icon_object(&ico)).expect("write Windows application icon resource");
    println!("cargo:rustc-link-arg-bin=nara-records={}", path.display());
    println!("cargo:rustc-link-arg-bin=nara-recorder={}", path.display());
}

