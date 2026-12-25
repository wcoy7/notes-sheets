use crate::formula::CellPos;
use crate::model::{CellStyle, HAlign, NumberFormat, Sheet};
use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::path::Path;
use zip::ZipArchive;

// Known iWork / Apple Numbers archive message type IDs
const TN_DOCUMENT_ARCHIVE: u64 = 1;
const TN_SHEET_ARCHIVE: u64 = 2;
const TSWP_STORAGE_ARCHIVE: u64 = 2001;
const TST_TABLE_INFO_ARCHIVE: u64 = 6000;
const TST_TABLE_MODEL_ARCHIVE: u64 = 6001;
const TST_TILE_ARCHIVE: u64 = 6002;
#[cfg(test)]
const TST_TABLE_DATA_LIST_ARCHIVE: u64 = 6005;
const TST_RICH_TEXT_PAYLOAD_ARCHIVE: u64 = 6218;

/// Parse an Apple Numbers (`.numbers`) file (single-file ZIP archive or macOS package directory)
/// into one or more Notes Sheets `Sheet`s.
pub fn parse_numbers_file(path: &Path, start_id: u64) -> Result<Vec<Sheet>, String> {
    let base_name = clean_stem(path);
    let mut iwa_blobs: Vec<(String, Vec<u8>)> = Vec::new();

    if path.is_dir() {
        collect_dir_iwas(path, path, &mut iwa_blobs)?;
        if iwa_blobs.is_empty() {
            if path.join("index.xml").exists() || path.join("index.xml.gz").exists() {
                return Err(format!(
                    "{base_name} uses the legacy Numbers '09 XML format. Open and re-save it in Numbers to import."
                ));
            }
            return Err(format!("No Numbers document data found in {base_name}"));
        }
    } else {
        let data = std::fs::read(path)
            .map_err(|e| format!("Could not read {base_name}: {e}"))?;
        return parse_numbers_bytes(&data, &base_name, start_id);
    }

    parse_iwa_blobs(&iwa_blobs, &base_name, start_id)
}

/// Parse `.numbers` ZIP archive bytes directly (also used by unit tests).
pub fn parse_numbers_bytes(bytes: &[u8], base_name: &str, start_id: u64) -> Result<Vec<Sheet>, String> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|e| format!("Could not open Numbers archive: {e}"))?;

    let mut iwa_blobs = Vec::new();
    let mut has_legacy_xml = false;

    for i in 0..archive.len() {
        let Ok(mut entry) = archive.by_index(i) else {
            continue;
        };
        let Ok(name_cow) = entry.name() else {
            continue;
        };
        let name = name_cow.into_owned();
        if name.ends_with(".iwa") {
            let mut buf = Vec::new();
            if entry.read_to_end(&mut buf).is_ok() {
                iwa_blobs.push((name, buf));
            }
        } else if name.ends_with("index.xml") || name.ends_with("index.xml.gz") {
            has_legacy_xml = true;
        }
    }

    if iwa_blobs.is_empty() {
        if has_legacy_xml {
            return Err(format!(
                "{base_name} uses the legacy Numbers '09 XML format. Open and re-save it in Numbers to import."
            ));
        }
        return Err(format!("No Numbers document data found in {base_name}"));
    }

    parse_iwa_blobs(&iwa_blobs, base_name, start_id)
}

fn clean_stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Imported Sheet".into())
}

fn collect_dir_iwas(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|e| format!("Failed reading Numbers package directory: {e}"))?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_dir_iwas(root, &p, out)?;
        } else if p.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("iwa")) {
            let rel = p
                .strip_prefix(root)
                .map(|r| r.to_string_lossy().replace('\\', "/"))
                .unwrap_or_default();
            if let Ok(bytes) = std::fs::read(&p) {
                out.push((rel, bytes));
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// IWA / Snappy framing & minimal protobuf wire decoder
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct ArchiveObject {
    id: u64,
    msg_type: u64,
    payload: Vec<u8>,
}

/// Decompress an `.iwa` file (Snappy-framed chunks) into its protobuf archive objects.
fn decode_iwa(data: &[u8]) -> Result<Vec<ArchiveObject>, String> {
    let mut decompressed = Vec::new();
    let mut offset = 0usize;

    while offset + 4 <= data.len() {
        let chunk_type = data[offset];
        let chunk_len = (data[offset + 1] as usize)
            | ((data[offset + 2] as usize) << 8)
            | ((data[offset + 3] as usize) << 16);
        offset += 4;
        if offset + chunk_len > data.len() {
            break;
        }
        let chunk = &data[offset..offset + chunk_len];
        offset += chunk_len;

        match chunk_type {
            0 => {
                let mut dec = snap::raw::Decoder::new();
                let out = dec
                    .decompress_vec(chunk)
                    .map_err(|e| format!("Snappy decompression failed: {e}"))?;
                decompressed.extend_from_slice(&out);
            }
            1 => {
                decompressed.extend_from_slice(chunk);
            }
            _ => {}
        }
    }

    let mut objects = Vec::new();
    let mut pos = 0usize;
    while pos < decompressed.len() {
        let Some((info_len, adv)) = read_varint(&decompressed[pos..]) else {
            break;
        };
        pos += adv;
        let info_len = info_len as usize;
        if pos + info_len > decompressed.len() {
            break;
        }
        let info_bytes = &decompressed[pos..pos + info_len];
        pos += info_len;

        let (obj_id, msg_type, payload_len) = parse_archive_info(info_bytes);
        if pos + payload_len > decompressed.len() {
            break;
        }
        let payload = decompressed[pos..pos + payload_len].to_vec();
        pos += payload_len;

        if obj_id != 0 {
            objects.push(ArchiveObject {
                id: obj_id,
                msg_type,
                payload,
            });
        }
    }

    Ok(objects)
}

fn parse_archive_info(bytes: &[u8]) -> (u64, u64, usize) {
    let mut id = 0u64;
    let mut msg_type = 0u64;
    let mut total_len = 0usize;

    for field in iter_fields(bytes) {
        match (field.number, field.value) {
            (1, PbVal::Varint(v)) => id = v,
            (2, PbVal::Bytes(b)) => {
                for mf in iter_fields(b) {
                    match (mf.number, mf.value) {
                        (1, PbVal::Varint(v)) if msg_type == 0 => msg_type = v,
                        (3, PbVal::Varint(v)) => total_len = total_len.saturating_add(v as usize),
                        (3, PbVal::Bytes(packed)) => {
                            let mut p = 0;
                            while p < packed.len() {
                                if let Some((v, a)) = read_varint(&packed[p..]) {
                                    total_len = total_len.saturating_add(v as usize);
                                    p += a;
                                } else {
                                    break;
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    (id, msg_type, total_len)
}

#[derive(Clone, Copy, Debug)]
struct PbField<'a> {
    number: u64,
    value: PbVal<'a>,
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
enum PbVal<'a> {
    Varint(u64),
    Fixed64(u64),
    Bytes(&'a [u8]),
    Fixed32(u32),
}

fn iter_fields(data: &[u8]) -> Vec<PbField<'_>> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < data.len() {
        let Some((tag, adv)) = read_varint(&data[pos..]) else {
            break;
        };
        pos += adv;
        let field_num = tag >> 3;
        let wire_type = tag & 0x07;
        match wire_type {
            0 => {
                let Some((v, a)) = read_varint(&data[pos..]) else {
                    break;
                };
                pos += a;
                out.push(PbField {
                    number: field_num,
                    value: PbVal::Varint(v),
                });
            }
            1 => {
                if pos + 8 > data.len() {
                    break;
                }
                let v = u64::from_le_bytes(data[pos..pos + 8].try_into().unwrap());
                pos += 8;
                out.push(PbField {
                    number: field_num,
                    value: PbVal::Fixed64(v),
                });
            }
            2 => {
                let Some((len, a)) = read_varint(&data[pos..]) else {
                    break;
                };
                pos += a;
                let len = len as usize;
                if pos + len > data.len() {
                    break;
                }
                let slice = &data[pos..pos + len];
                pos += len;
                out.push(PbField {
                    number: field_num,
                    value: PbVal::Bytes(slice),
                });
            }
            5 => {
                if pos + 4 > data.len() {
                    break;
                }
                let v = u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap());
                pos += 4;
                out.push(PbField {
                    number: field_num,
                    value: PbVal::Fixed32(v),
                });
            }
            _ => break,
        }
    }
    out
}

fn read_varint(data: &[u8]) -> Option<(u64, usize)> {
    let mut result = 0u64;
    let mut shift = 0u32;
    for (i, &b) in data.iter().enumerate() {
        if i >= 10 {
            return None;
        }
        result |= ((b & 0x7F) as u64) << shift;
        if b & 0x80 == 0 {
            return Some((result, i + 1));
        }
        shift += 7;
    }
    None
}

fn read_ref_id(bytes: &[u8]) -> Option<u64> {
    for f in iter_fields(bytes) {
        if f.number == 1 {
            if let PbVal::Varint(id) = f.value {
                return Some(id);
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// High-level Numbers document & table extraction
// ---------------------------------------------------------------------------

struct ParsedTable {
    name: String,
    num_rows: usize,
    num_cols: usize,
    tile_refs: Vec<u64>,
    string_table_ref: Option<u64>,
    rich_text_table_ref: Option<u64>,
}

struct ParsedSheetMeta {
    name: String,
    drawable_refs: Vec<u64>,
}

fn parse_iwa_blobs(
    iwa_blobs: &[(String, Vec<u8>)],
    base_name: &str,
    start_id: u64,
) -> Result<Vec<Sheet>, String> {
    let mut objects: HashMap<u64, ArchiveObject> = HashMap::new();
    for (_name, blob) in iwa_blobs {
        if let Ok(objs) = decode_iwa(blob) {
            for obj in objs {
                objects.insert(obj.id, obj);
            }
        }
    }

    if objects.is_empty() {
        return Err(format!("Could not decode any data from {base_name}"));
    }

    // Extract sheet order from DocumentArchive (type 1)
    let mut sheet_ids: Vec<u64> = Vec::new();
    for obj in objects.values() {
        if obj.msg_type == TN_DOCUMENT_ARCHIVE {
            for f in iter_fields(&obj.payload) {
                if f.number == 1 {
                    if let PbVal::Bytes(b) = f.value {
                        if let Some(sid) = read_ref_id(b) {
                            sheet_ids.push(sid);
                        }
                    }
                }
            }
        }
    }

    // If DocumentArchive wasn't found, fall back to all SheetArchives in ID order
    if sheet_ids.is_empty() {
        let mut fallback: Vec<u64> = objects
            .values()
            .filter(|o| o.msg_type == TN_SHEET_ARCHIVE)
            .map(|o| o.id)
            .collect();
        fallback.sort_unstable();
        sheet_ids = fallback;
    }

    // Collect rich text storage strings: RichTextPayloadArchive (6218) -> StorageArchive (2001)
    let mut storage_texts: HashMap<u64, String> = HashMap::new();
    for obj in objects.values() {
        if obj.msg_type == TSWP_STORAGE_ARCHIVE {
            let mut joined = String::new();
            for f in iter_fields(&obj.payload) {
                if f.number == 3 {
                    if let PbVal::Bytes(b) = f.value {
                        if let Ok(s) = std::str::from_utf8(b) {
                            joined.push_str(s);
                        }
                    }
                }
            }
            if !joined.is_empty() {
                storage_texts.insert(obj.id, joined);
            }
        }
    }

    let mut rich_payload_texts: HashMap<u64, String> = HashMap::new();
    for obj in objects.values() {
        if obj.msg_type == TST_RICH_TEXT_PAYLOAD_ARCHIVE {
            for f in iter_fields(&obj.payload) {
                if f.number == 1 {
                    if let PbVal::Bytes(b) = f.value {
                        if let Some(sid) = read_ref_id(b) {
                            if let Some(t) = storage_texts.get(&sid) {
                                rich_payload_texts.insert(obj.id, t.clone());
                            }
                        }
                    }
                }
            }
        }
    }

    // Resolve sheet -> table models
    let mut ordered_tables: Vec<(String, ParsedTable)> = Vec::new();
    for sid in sheet_ids {
        let Some(sobj) = objects.get(&sid) else { continue };
        if sobj.msg_type != TN_SHEET_ARCHIVE {
            continue;
        }
        let meta = parse_sheet_archive(&sobj.payload);
        for dref in meta.drawable_refs {
            let Some(dobj) = objects.get(&dref) else { continue };
            if dobj.msg_type != TST_TABLE_INFO_ARCHIVE {
                continue;
            }
            let Some(model_ref) = find_table_model_ref(&dobj.payload) else { continue };
            let Some(mobj) = objects.get(&model_ref) else { continue };
            if mobj.msg_type != TST_TABLE_MODEL_ARCHIVE {
                continue;
            }
            let table = parse_table_model(&mobj.payload);
            ordered_tables.push((meta.name.clone(), table));
        }
    }

    // Fallback: if no sheet->table chain resolved, inspect all TableModelArchives directly
    if ordered_tables.is_empty() {
        let mut models: Vec<&ArchiveObject> = objects
            .values()
            .filter(|o| o.msg_type == TST_TABLE_MODEL_ARCHIVE)
            .collect();
        models.sort_by_key(|o| o.id);
        for mobj in models {
            let table = parse_table_model(&mobj.payload);
            ordered_tables.push((base_name.to_string(), table));
        }
    }

    let total_tables = ordered_tables.len();
    let mut out = Vec::new();
    let mut next_id = start_id;

    for (sheet_name, table) in ordered_tables {
        let title = if total_tables == 1 {
            if !table.name.is_empty()
                && !table.name.eq_ignore_ascii_case("Table 1")
            {
                format!("{base_name} — {}", table.name)
            } else if !sheet_name.is_empty()
                && !sheet_name.eq_ignore_ascii_case("Sheet 1")
                && sheet_name != base_name
            {
                format!("{base_name} — {sheet_name}")
            } else {
                base_name.to_string()
            }
        } else if !table.name.is_empty() && !table.name.eq_ignore_ascii_case("Table 1") {
            if !sheet_name.is_empty() {
                format!("{sheet_name} — {}", table.name)
            } else {
                table.name.clone()
            }
        } else if !sheet_name.is_empty() {
            sheet_name.clone()
        } else {
            format!("{base_name} ({})", next_id - start_id + 1)
        };

        let string_table = table
            .string_table_ref
            .and_then(|id| objects.get(&id))
            .map(|o| parse_string_data_list(&o.payload))
            .unwrap_or_default();

        let rich_table = table
            .rich_text_table_ref
            .and_then(|id| objects.get(&id))
            .map(|o| parse_rich_text_data_list(&o.payload, &rich_payload_texts))
            .unwrap_or_default();

        if let Some(sheet) = build_sheet_from_tiles(
            next_id,
            title,
            &table,
            &objects,
            &string_table,
            &rich_table,
        ) {
            out.push(sheet);
            next_id += 1;
        }
    }

    if out.is_empty() {
        return Err(format!("No table data found in {base_name}"));
    }
    Ok(out)
}

fn parse_sheet_archive(bytes: &[u8]) -> ParsedSheetMeta {
    let mut name = String::new();
    let mut drawable_refs = Vec::new();
    for f in iter_fields(bytes) {
        match (f.number, f.value) {
            (1, PbVal::Bytes(b)) => {
                if let Ok(s) = std::str::from_utf8(b) {
                    name = s.to_string();
                }
            }
            (2, PbVal::Bytes(b)) => {
                if let Some(id) = read_ref_id(b) {
                    drawable_refs.push(id);
                }
            }
            _ => {}
        }
    }
    ParsedSheetMeta { name, drawable_refs }
}

fn find_table_model_ref(bytes: &[u8]) -> Option<u64> {
    for f in iter_fields(bytes) {
        if f.number == 2 {
            if let PbVal::Bytes(b) = f.value {
                if let Some(id) = read_ref_id(b) {
                    return Some(id);
                }
            }
        }
    }
    None
}

fn parse_table_model(bytes: &[u8]) -> ParsedTable {
    let mut name = String::new();
    let mut num_rows = 0usize;
    let mut num_cols = 0usize;
    let mut tile_refs = Vec::new();
    let mut string_table_ref = None;
    let mut rich_text_table_ref = None;

    for f in iter_fields(bytes) {
        match (f.number, f.value) {
            (4, PbVal::Bytes(ds)) => {
                // TST.DataStore
                for df in iter_fields(ds) {
                    match (df.number, df.value) {
                        (3, PbVal::Bytes(ts)) => {
                            // TileStorage
                            for tf in iter_fields(ts) {
                                if tf.number == 1 {
                                    if let PbVal::Bytes(tile_msg) = tf.value {
                                        for tmf in iter_fields(tile_msg) {
                                            if tmf.number == 2 {
                                                if let PbVal::Bytes(rb) = tmf.value {
                                                    if let Some(id) = read_ref_id(rb) {
                                                        tile_refs.push(id);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        (4, PbVal::Bytes(rb)) => string_table_ref = read_ref_id(rb),
                        (11, PbVal::Bytes(rb)) => rich_text_table_ref = read_ref_id(rb),
                        _ => {}
                    }
                }
            }
            (6, PbVal::Varint(v)) => num_rows = v as usize,
            (7, PbVal::Varint(v)) => num_cols = v as usize,
            (8, PbVal::Bytes(b)) => {
                if let Ok(s) = std::str::from_utf8(b) {
                    name = s.to_string();
                }
            }
            _ => {}
        }
    }

    ParsedTable {
        name,
        num_rows,
        num_cols,
        tile_refs,
        string_table_ref,
        rich_text_table_ref,
    }
}

fn parse_string_data_list(bytes: &[u8]) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    for f in iter_fields(bytes) {
        if f.number == 3 {
            if let PbVal::Bytes(entry) = f.value {
                let mut key = 0u32;
                let mut val = None;
                for ef in iter_fields(entry) {
                    match (ef.number, ef.value) {
                        (1, PbVal::Varint(v)) => key = v as u32,
                        (3, PbVal::Bytes(b)) => {
                            if let Ok(s) = std::str::from_utf8(b) {
                                val = Some(s.to_string());
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(s) = val {
                    map.insert(key, s);
                }
            }
        }
    }
    map
}

fn parse_rich_text_data_list(
    bytes: &[u8],
    rich_payloads: &HashMap<u64, String>,
) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    for f in iter_fields(bytes) {
        if f.number == 3 {
            if let PbVal::Bytes(entry) = f.value {
                let mut key = 0u32;
                let mut ref_id = None;
                for ef in iter_fields(entry) {
                    match (ef.number, ef.value) {
                        (1, PbVal::Varint(v)) => key = v as u32,
                        (9, PbVal::Bytes(rb)) => ref_id = read_ref_id(rb),
                        _ => {}
                    }
                }
                if let Some(rid) = ref_id {
                    if let Some(t) = rich_payloads.get(&rid) {
                        map.insert(key, t.clone());
                    }
                }
            }
        }
    }
    map
}

fn build_sheet_from_tiles(
    id: u64,
    title: String,
    table: &ParsedTable,
    objects: &HashMap<u64, ArchiveObject>,
    string_table: &HashMap<u32, String>,
    rich_table: &HashMap<u32, String>,
) -> Option<Sheet> {
    let mut sheet = Sheet::new(id, title, "Just now");
    let mut max_row = 0usize;
    let mut max_col = 0usize;
    let mut has_any = false;

    for tile_ref in &table.tile_refs {
        let Some(tobj) = objects.get(tile_ref) else { continue };
        if tobj.msg_type != TST_TILE_ARCHIVE {
            continue;
        }
        for f in iter_fields(&tobj.payload) {
            if f.number != 5 {
                continue;
            }
            let PbVal::Bytes(row_bytes) = f.value else { continue };
            let mut row_idx = 0usize;
            let mut buf_v4: &[u8] = &[];
            let mut off_v4: &[u8] = &[];
            let mut buf_v5: &[u8] = &[];
            let mut off_v5: &[u8] = &[];

            for rf in iter_fields(row_bytes) {
                match (rf.number, rf.value) {
                    (1, PbVal::Varint(v)) => row_idx = v as usize,
                    (3, PbVal::Bytes(b)) => buf_v4 = b,
                    (4, PbVal::Bytes(b)) => off_v4 = b,
                    (7, PbVal::Bytes(b)) => buf_v5 = b,
                    (8, PbVal::Bytes(b)) => off_v5 = b,
                    _ => {}
                }
            }

            let (buf, offsets, is_v5) = if !buf_v5.is_empty() && !off_v5.is_empty() {
                (buf_v5, off_v5, true)
            } else if !buf_v4.is_empty() && !off_v4.is_empty() {
                (buf_v4, off_v4, false)
            } else {
                continue;
            };

            let num_offsets = offsets.len() / 2;
            for col_idx in 0..num_offsets {
                let off = u16::from_le_bytes([offsets[col_idx * 2], offsets[col_idx * 2 + 1]]);
                if off == 0xFFFF || (off as usize) >= buf.len() {
                    continue;
                }
                let cell_slice = &buf[off as usize..];
                let decoded = if is_v5 {
                    decode_cell_v5(cell_slice, string_table, rich_table)
                } else {
                    decode_cell_v4(cell_slice, string_table, rich_table)
                };
                if let Some((raw, style)) = decoded {
                    if !raw.is_empty() {
                        has_any = true;
                        max_row = max_row.max(row_idx);
                        max_col = max_col.max(col_idx);
                        sheet.set_cell(col_idx, row_idx, raw, style);
                    }
                }
            }
        }
    }

    if !has_any {
        return None;
    }

    sheet.col_count = max_col.max(table.num_cols.saturating_sub(1)).saturating_add(4).max(12);
    sheet.row_count = max_row.max(table.num_rows.saturating_sub(1)).saturating_add(15).max(35);
    sheet.col_widths = vec![118.0; sheet.col_count];

    // Heuristic header row styling
    let header_text_count = (0..=max_col)
        .filter(|&c| {
            sheet
                .cells
                .get(&CellPos::new(c, 0))
                .is_some_and(|cell| {
                    let t = cell.raw.trim();
                    !t.is_empty() && t.parse::<f64>().is_err()
                })
        })
        .count();
    if header_text_count >= 2 && max_row >= 1 {
        for c in 0..=max_col {
            if let Some(cell) = sheet.cells.get_mut(&CellPos::new(c, 0)) {
                cell.style.bold = true;
                if cell.style.fill_color.is_none() {
                    cell.style.fill_color = Some(0xF1F3F1);
                }
            }
        }
    }

    sheet.recalc();

    for c in 0..=max_col {
        let mut max_len = 0usize;
        for r in 0..=max_row.min(50) {
            max_len = max_len.max(sheet.display_text(CellPos::new(c, r)).chars().count());
        }
        if max_len > 0 && c < sheet.col_widths.len() {
            sheet.col_widths[c] = (max_len as f32 * 7.6 + 26.0).clamp(80.0, 240.0);
        }
    }

    Some(sheet)
}

/// Decode a Numbers v5 cell storage record (iWork '18+ / BID128 decimals).
fn decode_cell_v5(
    data: &[u8],
    strings: &HashMap<u32, String>,
    rich: &HashMap<u32, String>,
) -> Option<(String, CellStyle)> {
    if data.len() < 8 {
        return None;
    }
    let cell_type = data[1];
    if cell_type == 0 {
        return None;
    }
    let flags = u32::from_le_bytes(data[4..8].try_into().ok()?);
    let mut pos = 8usize;

    let mut decimal_val: Option<f64> = None;
    let mut double_val: Option<f64> = None;
    let mut date_val: Option<f64> = None;
    let mut string_id: Option<u32> = None;
    let mut rich_id: Option<u32> = None;

    if flags & 0x0001 != 0 && pos + 16 <= data.len() {
        decimal_val = decode_bid128(&data[pos..pos + 16]);
        pos += 16;
    }
    if flags & 0x0002 != 0 && pos + 8 <= data.len() {
        double_val = Some(f64::from_le_bytes(data[pos..pos + 8].try_into().ok()?));
        pos += 8;
    }
    if flags & 0x0004 != 0 && pos + 8 <= data.len() {
        date_val = Some(f64::from_le_bytes(data[pos..pos + 8].try_into().ok()?));
        pos += 8;
    }
    if flags & 0x0008 != 0 && pos + 4 <= data.len() {
        string_id = Some(u32::from_le_bytes(data[pos..pos + 4].try_into().ok()?));
        pos += 4;
    }
    if flags & 0x0010 != 0 && pos + 4 <= data.len() {
        rich_id = Some(u32::from_le_bytes(data[pos..pos + 4].try_into().ok()?));
        let _ = pos;
    }

    format_cell_value(cell_type, decimal_val.or(double_val), date_val, string_id, rich_id, strings, rich)
}

/// Decode a Numbers v3/v4 cell storage record (pre-BNC / IEEE 754 f64).
fn decode_cell_v4(
    data: &[u8],
    strings: &HashMap<u32, String>,
    rich: &HashMap<u32, String>,
) -> Option<(String, CellStyle)> {
    if data.len() < 12 {
        return None;
    }
    let version = data[0];
    let cell_type = data[1];
    if cell_type == 0 {
        return None;
    }
    let (flags, mut pos) = if version == 4 {
        (u32::from_le_bytes(data[4..8].try_into().ok()?), 8usize)
    } else {
        (u32::from_le_bytes(data[8..12].try_into().ok()?), 12usize)
    };

    let mut double_val: Option<f64> = None;
    let mut date_val: Option<f64> = None;
    let mut string_id: Option<u32> = None;
    let mut rich_id: Option<u32> = None;

    if flags & 0x0200 != 0 && pos + 8 <= data.len() {
        double_val = Some(f64::from_le_bytes(data[pos..pos + 8].try_into().ok()?));
        pos += 8;
    }
    if flags & 0x0004 != 0 && pos + 8 <= data.len() {
        date_val = Some(f64::from_le_bytes(data[pos..pos + 8].try_into().ok()?));
        pos += 8;
    }
    if flags & 0x0008 != 0 && pos + 4 <= data.len() {
        string_id = Some(u32::from_le_bytes(data[pos..pos + 4].try_into().ok()?));
        pos += 4;
    }
    if flags & 0x0010 != 0 && pos + 4 <= data.len() {
        rich_id = Some(u32::from_le_bytes(data[pos..pos + 4].try_into().ok()?));
        let _ = pos;
    }

    format_cell_value(cell_type, double_val, date_val, string_id, rich_id, strings, rich)
}

fn format_cell_value(
    cell_type: u8,
    num_val: Option<f64>,
    date_val: Option<f64>,
    string_id: Option<u32>,
    rich_id: Option<u32>,
    strings: &HashMap<u32, String>,
    rich: &HashMap<u32, String>,
) -> Option<(String, CellStyle)> {
    match cell_type {
        // Number
        2 => {
            let n = num_val?;
            Some((
                format_num_clean(n),
                CellStyle {
                    align: HAlign::Right,
                    format: NumberFormat::Automatic,
                    ..CellStyle::default()
                },
            ))
        }
        // Currency
        10 => {
            let n = num_val?;
            Some((
                format!("{n:.2}"),
                CellStyle {
                    align: HAlign::Right,
                    format: NumberFormat::Currency,
                    ..CellStyle::default()
                },
            ))
        }
        // Text
        3 => {
            let id = string_id?;
            let s = strings.get(&id)?.clone();
            Some((s, CellStyle::default()))
        }
        // Rich Text
        9 => {
            let id = rich_id?;
            let s = rich.get(&id)?.clone();
            Some((s, CellStyle::default()))
        }
        // Date (seconds since Cocoa epoch 2001-01-01T00:00:00Z)
        5 => {
            let secs = date_val.or(num_val)?;
            Some((cocoa_seconds_to_date(secs), CellStyle::default()))
        }
        // Boolean
        6 => {
            let v = num_val.unwrap_or(0.0);
            Some((
                if v != 0.0 { "TRUE".into() } else { "FALSE".into() },
                CellStyle {
                    align: HAlign::Center,
                    ..CellStyle::default()
                },
            ))
        }
        // Duration (seconds)
        7 => {
            let secs = num_val?;
            Some((format_num_clean(secs), CellStyle { align: HAlign::Right, ..CellStyle::default() }))
        }
        // Error
        8 => Some((
            "#ERROR!".into(),
            CellStyle {
                align: HAlign::Center,
                text_color: Some(0xB42318),
                ..CellStyle::default()
            },
        )),
        _ => None,
    }
}

fn format_num_clean(f: f64) -> String {
    if !f.is_finite() {
        return String::new();
    }
    if (f - f.round()).abs() < 1e-12 && f.abs() < 1e15 {
        format!("{}", f.round() as i64)
    } else {
        let s = format!("{f:.10}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Convert Apple Cocoa timestamp (seconds since 2001-01-01T00:00:00Z) to `YYYY-MM-DD`.
pub fn cocoa_seconds_to_date(secs: f64) -> String {
    if !secs.is_finite() {
        return String::new();
    }
    // 2001-01-01T00:00:00Z is 978_307_200 seconds after Unix epoch 1970-01-01.
    let unix_secs = secs + 978_307_200.0;
    let days = (unix_secs / 86_400.0).floor() as i64;
    let (y, m, d) = civil_from_unix_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn civil_from_unix_days(unix_days: i64) -> (i64, u32, u32) {
    let z = unix_days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32, d as u32)
}

/// Decode an IEEE 754-2008 128-bit Binary Integer Decimal (BID128) into `f64`.
pub fn decode_bid128(bytes: &[u8]) -> Option<f64> {
    if bytes.len() != 16 {
        return None;
    }
    let val = u128::from_le_bytes(bytes.try_into().ok()?);
    let sign = if (val >> 127) != 0 { -1.0 } else { 1.0 };
    let top_two = (val >> 125) & 0b11;

    let (exp_biased, coeff): (i32, u128) = if top_two == 0b11 {
        // Check NaN / Infinity
        if ((val >> 123) & 0b1111) == 0b1111 {
            return None;
        }
        let exp = ((val >> 111) & 0x3FFF) as i32;
        let mant = (val & ((1u128 << 111) - 1)) | (1u128 << 113);
        (exp, mant)
    } else {
        let exp = ((val >> 113) & 0x3FFF) as i32;
        let mant = val & ((1u128 << 113) - 1);
        (exp, mant)
    };

    if coeff == 0 {
        return Some(0.0);
    }

    let exp = exp_biased - 6176;
    let f = sign * (coeff as f64) * 10f64.powi(exp);
    if f.is_finite() { Some(f) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    fn pb_varint(mut v: u64, out: &mut Vec<u8>) {
        loop {
            let mut b = (v & 0x7F) as u8;
            v >>= 7;
            if v != 0 {
                b |= 0x80;
            }
            out.push(b);
            if v == 0 {
                break;
            }
        }
    }

    fn pb_key(field: u64, wire: u64, out: &mut Vec<u8>) {
        pb_varint((field << 3) | wire, out);
    }

    fn pb_bytes(field: u64, data: &[u8], out: &mut Vec<u8>) {
        pb_key(field, 2, out);
        pb_varint(data.len() as u64, out);
        out.extend_from_slice(data);
    }

    fn pb_varint_field(field: u64, val: u64, out: &mut Vec<u8>) {
        pb_key(field, 0, out);
        pb_varint(val, out);
    }

    fn pb_ref(id: u64) -> Vec<u8> {
        let mut b = Vec::new();
        pb_varint_field(1, id, &mut b);
        b
    }

    fn encode_iwa_object(id: u64, msg_type: u64, payload: &[u8], out: &mut Vec<u8>) {
        let mut msg_info = Vec::new();
        pb_varint_field(1, msg_type, &mut msg_info);
        pb_varint_field(3, payload.len() as u64, &mut msg_info);

        let mut archive_info = Vec::new();
        pb_varint_field(1, id, &mut archive_info);
        pb_bytes(2, &msg_info, &mut archive_info);

        pb_varint(archive_info.len() as u64, out);
        out.extend_from_slice(&archive_info);
        out.extend_from_slice(payload);
    }

    fn snappy_frame(raw: &[u8]) -> Vec<u8> {
        let compressed = snap::raw::Encoder::new().compress_vec(raw).unwrap();
        let len = compressed.len();
        let mut out = vec![0u8, (len & 0xFF) as u8, ((len >> 8) & 0xFF) as u8, ((len >> 16) & 0xFF) as u8];
        out.extend_from_slice(&compressed);
        out
    }

    fn encode_bid128_int(n: i64) -> [u8; 16] {
        let neg = n < 0;
        let coeff = n.unsigned_abs() as u128;
        let exp: u128 = 6176;
        let mut val = (exp << 113) | coeff;
        if neg {
            val |= 1u128 << 127;
        }
        val.to_le_bytes()
    }

    fn build_minimal_numbers_zip() -> Vec<u8> {
        // String table (ID 40)
        let mut string_list = Vec::new();
        for (k, s) in [(1u64, "Item"), (2, "Cost"), (3, "Coffee")] {
            let mut entry = Vec::new();
            pb_varint_field(1, k, &mut entry);
            pb_bytes(3, s.as_bytes(), &mut entry);
            pb_bytes(3, &entry, &mut string_list);
        }

        // Tile (ID 50) with 2 rows:
        // Row 0: "Item", "Cost"
        // Row 1: "Coffee", 4.5 (as BID128 or int)
        let mut tile = Vec::new();
        // Row 0 buffer (v5)
        let mut r0_buf = Vec::new();
        let mut r0_off = Vec::new();
        // Col 0: string key 1 ("Item")
        r0_off.extend_from_slice(&(r0_buf.len() as u16).to_le_bytes());
        r0_buf.extend_from_slice(&[5, 3, 0, 0]);
        r0_buf.extend_from_slice(&0x0008u32.to_le_bytes());
        r0_buf.extend_from_slice(&1u32.to_le_bytes());
        // Col 1: string key 2 ("Cost")
        r0_off.extend_from_slice(&(r0_buf.len() as u16).to_le_bytes());
        r0_buf.extend_from_slice(&[5, 3, 0, 0]);
        r0_buf.extend_from_slice(&0x0008u32.to_le_bytes());
        r0_buf.extend_from_slice(&2u32.to_le_bytes());

        let mut row0 = Vec::new();
        pb_varint_field(1, 0, &mut row0);
        pb_bytes(7, &r0_buf, &mut row0);
        pb_bytes(8, &r0_off, &mut row0);
        pb_bytes(5, &row0, &mut tile);

        // Row 1 buffer (v5)
        let mut r1_buf = Vec::new();
        let mut r1_off = Vec::new();
        // Col 0: string key 3 ("Coffee")
        r1_off.extend_from_slice(&(r1_buf.len() as u16).to_le_bytes());
        r1_buf.extend_from_slice(&[5, 3, 0, 0]);
        r1_buf.extend_from_slice(&0x0008u32.to_le_bytes());
        r1_buf.extend_from_slice(&3u32.to_le_bytes());
        // Col 1: BID128 number 12
        r1_off.extend_from_slice(&(r1_buf.len() as u16).to_le_bytes());
        r1_buf.extend_from_slice(&[5, 2, 0, 0]);
        r1_buf.extend_from_slice(&0x0001u32.to_le_bytes());
        r1_buf.extend_from_slice(&encode_bid128_int(12));

        let mut row1 = Vec::new();
        pb_varint_field(1, 1, &mut row1);
        pb_bytes(7, &r1_buf, &mut row1);
        pb_bytes(8, &r1_off, &mut row1);
        pb_bytes(5, &row1, &mut tile);

        // TileStorage inside DataStore
        let mut tile_msg = Vec::new();
        pb_varint_field(1, 0, &mut tile_msg);
        pb_bytes(2, &pb_ref(50), &mut tile_msg);
        let mut tile_storage = Vec::new();
        pb_bytes(1, &tile_msg, &mut tile_storage);
        let mut data_store = Vec::new();
        pb_bytes(3, &tile_storage, &mut data_store);
        pb_bytes(4, &pb_ref(40), &mut data_store);

        // TableModelArchive (ID 30)
        let mut model = Vec::new();
        pb_bytes(4, &data_store, &mut model);
        pb_varint_field(6, 2, &mut model);
        pb_varint_field(7, 2, &mut model);
        pb_bytes(8, b"Expenses", &mut model);

        // TableInfoArchive (ID 20)
        let mut info = Vec::new();
        pb_bytes(2, &pb_ref(30), &mut info);

        // SheetArchive (ID 10)
        let mut sheet = Vec::new();
        pb_bytes(1, b"Sheet 1", &mut sheet);
        pb_bytes(2, &pb_ref(20), &mut sheet);

        // DocumentArchive (ID 1)
        let mut doc = Vec::new();
        pb_bytes(1, &pb_ref(10), &mut doc);

        let mut raw_iwa = Vec::new();
        encode_iwa_object(1, TN_DOCUMENT_ARCHIVE, &doc, &mut raw_iwa);
        encode_iwa_object(10, TN_SHEET_ARCHIVE, &sheet, &mut raw_iwa);
        encode_iwa_object(20, TST_TABLE_INFO_ARCHIVE, &info, &mut raw_iwa);
        encode_iwa_object(30, TST_TABLE_MODEL_ARCHIVE, &model, &mut raw_iwa);
        encode_iwa_object(40, TST_TABLE_DATA_LIST_ARCHIVE, &string_list, &mut raw_iwa);
        encode_iwa_object(50, TST_TILE_ARCHIVE, &tile, &mut raw_iwa);

        let framed = snappy_frame(&raw_iwa);

        let mut buf = Cursor::new(Vec::new());
        {
            let mut zw = ZipWriter::new(&mut buf);
            zw.start_file("Index/Document.iwa", SimpleFileOptions::default()).unwrap();
            zw.write_all(&framed).unwrap();
            zw.finish().unwrap();
        }
        buf.into_inner()
    }

    #[test]
    fn parses_modern_numbers_iwa_zip() {
        let bytes = build_minimal_numbers_zip();
        let sheets = parse_numbers_bytes(&bytes, "Trip", 100).expect("should parse numbers zip");
        assert_eq!(sheets.len(), 1);
        let s = &sheets[0];
        assert_eq!(s.title, "Trip — Expenses");
        assert_eq!(s.display_text(CellPos::new(0, 0)), "Item");
        assert_eq!(s.display_text(CellPos::new(1, 0)), "Cost");
        assert!(s.get_style(CellPos::new(0, 0)).bold);
        assert_eq!(s.display_text(CellPos::new(0, 1)), "Coffee");
        assert_eq!(s.display_text(CellPos::new(1, 1)), "12");
    }

    #[test]
    fn decodes_bid128_and_cocoa_dates() {
        assert_eq!(decode_bid128(&encode_bid128_int(42)), Some(42.0));
        assert_eq!(decode_bid128(&encode_bid128_int(-1850)), Some(-1850.0));
        assert_eq!(cocoa_seconds_to_date(0.0), "2001-01-01");
    }
}
