//! Pure-Rust Win32 COFF `.rsrc` builder.
//! Embeds RT_ICON, RT_GROUP_ICON, RT_VERSION (VS_VERSIONINFO), and RT_MANIFEST
//! directly into starCmd.exe with zero external tools (no windres / rc.exe required).

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;

const RT_ICON: u32 = 3;
const RT_GROUP_ICON: u32 = 14;
const RT_VERSION: u32 = 16;
const RT_MANIFEST: u32 = 24;
const LANG_EN_US: u32 = 0x0409;

fn main() {
    println!("cargo:rerun-if-changed=assets/starCmd.ico");
    println!("cargo:rerun-if-changed=starCmd.exe.manifest");
    println!("cargo:rerun-if-changed=build.rs");

    let mut resources: BTreeMap<u32, BTreeMap<u32, BTreeMap<u32, Vec<u8>>>> = BTreeMap::new();

    // 1. Parse assets/starCmd.ico -> RT_ICON (1..=N) + RT_GROUP_ICON (1)
    if let Ok(ico_bytes) = fs::read("assets/starCmd.ico") {
        let (group_dir, icon_images) = parse_ico(&ico_bytes);
        for (idx, img) in icon_images.into_iter().enumerate() {
            resources
                .entry(RT_ICON)
                .or_default()
                .entry((idx + 1) as u32)
                .or_default()
                .insert(LANG_EN_US, img);
        }
        resources
            .entry(RT_GROUP_ICON)
            .or_default()
            .entry(1)
            .or_default()
            .insert(LANG_EN_US, group_dir);
    }

    // 2. Build VS_VERSION_INFO -> RT_VERSION (1)
    let version_info = build_version_info();
    resources
        .entry(RT_VERSION)
        .or_default()
        .entry(1)
        .or_default()
        .insert(LANG_EN_US, version_info);

    // 3. Embed UAC asInvoker + Win10/11 + ComCtl32 v6 + PerMonitorV2 Manifest -> RT_MANIFEST (1)
    if let Ok(manifest_bytes) = fs::read("starCmd.exe.manifest") {
        resources
            .entry(RT_MANIFEST)
            .or_default()
            .entry(1)
            .or_default()
            .insert(LANG_EN_US, manifest_bytes);
    }

    let coff = build_rsrc_coff(&resources);
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let obj_path = out_dir.join("starcmd_res.o");
    fs::write(&obj_path, coff).expect("failed to write resource object");
    println!("cargo:rustc-link-arg={}", obj_path.display());
}

fn parse_ico(data: &[u8]) -> (Vec<u8>, Vec<Vec<u8>>) {
    assert!(data.len() >= 6, "invalid ICO header");
    let count = u16::from_le_bytes([data[4], data[5]]) as usize;
    let mut group = Vec::with_capacity(6 + count * 14);
    // GRPICONDIR header: reserved=0, type=1 (icon), count
    group.extend_from_slice(&0u16.to_le_bytes());
    group.extend_from_slice(&1u16.to_le_bytes());
    group.extend_from_slice(&(count as u16).to_le_bytes());

    let mut images = Vec::with_capacity(count);
    for i in 0..count {
        let base = 6 + i * 16;
        let width = data[base];
        let height = data[base + 1];
        let color_count = data[base + 2];
        let reserved = data[base + 3];
        let planes = u16::from_le_bytes([data[base + 4], data[base + 5]]);
        let bit_count = u16::from_le_bytes([data[base + 6], data[base + 7]]);
        let bytes_in_res = u32::from_le_bytes([
            data[base + 8],
            data[base + 9],
            data[base + 10],
            data[base + 11],
        ]);
        let img_offset = u32::from_le_bytes([
            data[base + 12],
            data[base + 13],
            data[base + 14],
            data[base + 15],
        ]) as usize;

        let img_end = img_offset + bytes_in_res as usize;
        images.push(data[img_offset..img_end].to_vec());

        // GRPICONDIRENTRY (14 bytes)
        group.push(width);
        group.push(height);
        group.push(color_count);
        group.push(reserved);
        group.extend_from_slice(&planes.to_le_bytes());
        group.extend_from_slice(&bit_count.to_le_bytes());
        group.extend_from_slice(&bytes_in_res.to_le_bytes());
        group.extend_from_slice(&((i + 1) as u16).to_le_bytes()); // nID
    }
    (group, images)
}

fn pad4(v: &mut Vec<u8>) {
    while v.len() % 4 != 0 {
        v.push(0);
    }
}

fn push_utf16_z(v: &mut Vec<u8>, s: &str) {
    for u in s.encode_utf16() {
        v.extend_from_slice(&u.to_le_bytes());
    }
    v.extend_from_slice(&0u16.to_le_bytes());
}

fn build_ver_block(key: &str, value_type: u16, value: &[u8], value_len_field: u16, children: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes()); // wLength placeholder
    out.extend_from_slice(&value_len_field.to_le_bytes()); // wValueLength
    out.extend_from_slice(&value_type.to_le_bytes()); // wType (0=binary, 1=text)
    push_utf16_z(&mut out, key);
    pad4(&mut out);
    if !value.is_empty() {
        out.extend_from_slice(value);
        pad4(&mut out);
    }
    for ch in children {
        pad4(&mut out);
        out.extend_from_slice(ch);
    }
    let len = out.len() as u16;
    out[0..2].copy_from_slice(&len.to_le_bytes());
    out
}

fn build_string_entry(key: &str, val: &str) -> Vec<u8> {
    let mut val_bytes = Vec::new();
    push_utf16_z(&mut val_bytes, val);
    let val_words = (val_bytes.len() / 2) as u16;
    build_ver_block(key, 1, &val_bytes, val_words, &[])
}

fn build_version_info() -> Vec<u8> {
    // VS_FIXEDFILEINFO (52 bytes)
    let mut fixed = Vec::with_capacity(52);
    let major: u32 = 1;
    let minor: u32 = 0;
    let patch: u32 = 0;
    let build: u32 = 0;
    let ver_ms = (major << 16) | minor;
    let ver_ls = (patch << 16) | build;

    fixed.extend_from_slice(&0xFEEF_04BDu32.to_le_bytes()); // dwSignature
    fixed.extend_from_slice(&0x0001_0000u32.to_le_bytes()); // dwStrucVersion
    fixed.extend_from_slice(&ver_ms.to_le_bytes()); // dwFileVersionMS
    fixed.extend_from_slice(&ver_ls.to_le_bytes()); // dwFileVersionLS
    fixed.extend_from_slice(&ver_ms.to_le_bytes()); // dwProductVersionMS
    fixed.extend_from_slice(&ver_ls.to_le_bytes()); // dwProductVersionLS
    fixed.extend_from_slice(&0x0000_003Fu32.to_le_bytes()); // dwFileFlagsMask
    fixed.extend_from_slice(&0x0000_0000u32.to_le_bytes()); // dwFileFlags
    fixed.extend_from_slice(&0x0004_0004u32.to_le_bytes()); // dwFileOS (VOS_NT_WINDOWS32)
    fixed.extend_from_slice(&0x0000_0001u32.to_le_bytes()); // dwFileType (VFT_APP)
    fixed.extend_from_slice(&0x0000_0000u32.to_le_bytes()); // dwFileSubtype
    fixed.extend_from_slice(&0u32.to_le_bytes()); // dwFileDateMS
    fixed.extend_from_slice(&0u32.to_le_bytes()); // dwFileDateLS

    let strings = vec![
        build_string_entry("CompanyName", "starCmd"),
        build_string_entry("FileDescription", "starCmd Dual-Pane File Manager"),
        build_string_entry("FileVersion", "1.0.0.0"),
        build_string_entry("InternalName", "starCmd"),
        build_string_entry("LegalCopyright", "Copyright (C) 2026 starCmd"),
        build_string_entry("OriginalFilename", "starCmd.exe"),
        build_string_entry("ProductName", "starCmd"),
        build_string_entry("ProductVersion", "1.0.0.0"),
    ];

    let string_table = build_ver_block("040904B0", 1, &[], 0, &strings);
    let string_file_info = build_ver_block("StringFileInfo", 1, &[], 0, &[string_table]);

    // Translation: US English (0x0409), Unicode (0x04B0)
    let mut trans = Vec::new();
    trans.extend_from_slice(&0x0409u16.to_le_bytes());
    trans.extend_from_slice(&0x04B0u16.to_le_bytes());
    let var_entry = build_ver_block("Translation", 0, &trans, 4, &[]);
    let var_file_info = build_ver_block("VarFileInfo", 1, &[], 0, &[var_entry]);

    build_ver_block(
        "VS_VERSION_INFO",
        0,
        &fixed,
        fixed.len() as u16,
        &[string_file_info, var_file_info],
    )
}

/// Build an AMD64 COFF object file containing a `.rsrc` section with full relocations.
fn build_rsrc_coff(res: &BTreeMap<u32, BTreeMap<u32, BTreeMap<u32, Vec<u8>>>>) -> Vec<u8> {
    // 1. Compute directory & data layout inside `.rsrc`
    let mut rsrc = Vec::<u8>::new();
    let mut reloc_offsets = Vec::<u32>::new();

    // Helper: write IMAGE_RESOURCE_DIRECTORY (16 bytes) + placeholder entries (8 bytes each)
    let write_dir_header = |buf: &mut Vec<u8>, id_count: u16| -> usize {
        let start = buf.len();
        buf.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
        buf.extend_from_slice(&0u32.to_le_bytes()); // TimeDateStamp
        buf.extend_from_slice(&0u16.to_le_bytes()); // MajorVersion
        buf.extend_from_slice(&0u16.to_le_bytes()); // MinorVersion
        buf.extend_from_slice(&0u16.to_le_bytes()); // NumberOfNamedEntries
        buf.extend_from_slice(&id_count.to_le_bytes()); // NumberOfIdEntries
        let entries_start = buf.len();
        buf.resize(entries_start + (id_count as usize) * 8, 0);
        let _ = start;
        entries_start
    };

    // Level 1: Types
    let l1_entries = write_dir_header(&mut rsrc, res.len() as u16);
    let mut l2_fixups = Vec::new();
    for (ti, (&type_id, ids_map)) in res.iter().enumerate() {
        let l2_off = rsrc.len() as u32;
        let e_pos = l1_entries + ti * 8;
        rsrc[e_pos..e_pos + 4].copy_from_slice(&type_id.to_le_bytes());
        rsrc[e_pos + 4..e_pos + 8].copy_from_slice(&(l2_off | 0x8000_0000).to_le_bytes());

        let l2_entries = write_dir_header(&mut rsrc, ids_map.len() as u16);
        l2_fixups.push((l2_entries, ids_map));
    }

    // Level 2: Resource IDs
    let mut l3_fixups = Vec::new();
    for (l2_entries, ids_map) in l2_fixups {
        for (ii, (&res_id, langs_map)) in ids_map.iter().enumerate() {
            let l3_off = rsrc.len() as u32;
            let e_pos = l2_entries + ii * 8;
            rsrc[e_pos..e_pos + 4].copy_from_slice(&res_id.to_le_bytes());
            rsrc[e_pos + 4..e_pos + 8].copy_from_slice(&(l3_off | 0x8000_0000).to_le_bytes());

            let l3_entries = write_dir_header(&mut rsrc, langs_map.len() as u16);
            l3_fixups.push((l3_entries, langs_map));
        }
    }

    // Level 3: Languages -> IMAGE_RESOURCE_DATA_ENTRY (16 bytes each)
    let mut data_fixups = Vec::new();
    for (l3_entries, langs_map) in l3_fixups {
        for (li, (&lang_id, payload)) in langs_map.iter().enumerate() {
            let data_entry_off = rsrc.len() as u32;
            let e_pos = l3_entries + li * 8;
            rsrc[e_pos..e_pos + 4].copy_from_slice(&lang_id.to_le_bytes());
            rsrc[e_pos + 4..e_pos + 8].copy_from_slice(&data_entry_off.to_le_bytes());

            // IMAGE_RESOURCE_DATA_ENTRY
            let rva_field_off = rsrc.len() as u32;
            reloc_offsets.push(rva_field_off);
            rsrc.extend_from_slice(&0u32.to_le_bytes()); // OffsetToData (patched below + relocated)
            rsrc.extend_from_slice(&(payload.len() as u32).to_le_bytes()); // Size
            rsrc.extend_from_slice(&0u32.to_le_bytes()); // CodePage
            rsrc.extend_from_slice(&0u32.to_le_bytes()); // Reserved
            data_fixups.push((rva_field_off as usize, payload));
        }
    }

    // Append actual payloads aligned to 4 bytes
    for (rva_field_off, payload) in data_fixups {
        pad4(&mut rsrc);
        let payload_off = rsrc.len() as u32;
        rsrc[rva_field_off..rva_field_off + 4].copy_from_slice(&payload_off.to_le_bytes());
        rsrc.extend_from_slice(payload);
    }
    pad4(&mut rsrc);

    // 2. Wrap `.rsrc` into a minimal valid AMD64 COFF object file
    // Layout: COFF Header (20) + Section Header (40) + RawData + Relocations (10*N) + SymbolTable (18*1) + StringTable (4)
    let raw_data_ptr = 20 + 40;
    let reloc_ptr = raw_data_ptr + rsrc.len();
    let symtab_ptr = reloc_ptr + reloc_offsets.len() * 10;

    let mut coff = Vec::with_capacity(symtab_ptr + 18 + 4);

    // IMAGE_FILE_HEADER (20 bytes)
    coff.extend_from_slice(&0x8664u16.to_le_bytes()); // Machine: IMAGE_FILE_MACHINE_AMD64
    coff.extend_from_slice(&1u16.to_le_bytes()); // NumberOfSections
    coff.extend_from_slice(&0u32.to_le_bytes()); // TimeDateStamp
    coff.extend_from_slice(&(symtab_ptr as u32).to_le_bytes()); // PointerToSymbolTable
    coff.extend_from_slice(&1u32.to_le_bytes()); // NumberOfSymbols
    coff.extend_from_slice(&0u16.to_le_bytes()); // SizeOfOptionalHeader
    coff.extend_from_slice(&0x0000u16.to_le_bytes()); // Characteristics

    // IMAGE_SECTION_HEADER (40 bytes)
    coff.extend_from_slice(b".rsrc\0\0\0"); // Name
    coff.extend_from_slice(&0u32.to_le_bytes()); // VirtualSize
    coff.extend_from_slice(&0u32.to_le_bytes()); // VirtualAddress
    coff.extend_from_slice(&(rsrc.len() as u32).to_le_bytes()); // SizeOfRawData
    coff.extend_from_slice(&(raw_data_ptr as u32).to_le_bytes()); // PointerToRawData
    coff.extend_from_slice(&(reloc_ptr as u32).to_le_bytes()); // PointerToRelocations
    coff.extend_from_slice(&0u32.to_le_bytes()); // PointerToLinenumbers
    coff.extend_from_slice(&(reloc_offsets.len() as u16).to_le_bytes()); // NumberOfRelocations
    coff.extend_from_slice(&0u16.to_le_bytes()); // NumberOfLinenumbers
    coff.extend_from_slice(&0x4000_0040u32.to_le_bytes()); // IMAGE_SCN_CNT_INITIALIZED_DATA | IMAGE_SCN_MEM_READ

    // Section raw data
    coff.extend_from_slice(&rsrc);

    // IMAGE_RELOCATION entries (10 bytes each): IMAGE_REL_AMD64_ADDR32NB = 3 against symbol 0 (`.rsrc`)
    for off in reloc_offsets {
        coff.extend_from_slice(&off.to_le_bytes()); // VirtualAddress
        coff.extend_from_slice(&0u32.to_le_bytes()); // SymbolTableIndex (0 = .rsrc)
        coff.extend_from_slice(&3u16.to_le_bytes()); // Type = IMAGE_REL_AMD64_ADDR32NB
    }

    // IMAGE_SYMBOL (18 bytes) for section 1 (`.rsrc`)
    coff.extend_from_slice(b".rsrc\0\0\0"); // ShortName
    coff.extend_from_slice(&0u32.to_le_bytes()); // Value
    coff.extend_from_slice(&1i16.to_le_bytes()); // SectionNumber (1-based)
    coff.extend_from_slice(&0u16.to_le_bytes()); // Type
    coff.push(3u8); // StorageClass = IMAGE_SYM_CLASS_STATIC
    coff.push(0u8); // NumberOfAuxSymbols

    // String table (4-byte size field = 4)
    coff.extend_from_slice(&4u32.to_le_bytes());

    coff
}
