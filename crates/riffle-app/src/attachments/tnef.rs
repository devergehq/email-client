//! `winmail.dat` (TNEF) decoding (REQ-ATT-24, REQ-ATT-25): a pure-Rust
//! reader of the TNEF attribute stream with size limits, extracting the
//! embedded files. Malformed input is an error, never a panic; the original
//! `.dat` stays available ("Show original").
//!
//! Stream: signature `0x223E9F78` (LE), a 2-byte key, then attributes:
//! level (1 = message, 2 = attachment), id (LE u32, type in the high word),
//! length (LE u32), data, checksum (LE u16, the byte sum of data mod 65536).

pub const SIGNATURE: u32 = 0x223E_9F78;
pub const LVL_MESSAGE: u8 = 1;
pub const LVL_ATTACHMENT: u8 = 2;
/// attAttachRendData: starts a new attachment.
pub const ATT_RENDDATA: u32 = 0x0006_9002;
/// attAttachTitle: the 8.3 or short file name.
pub const ATT_TITLE: u32 = 0x0001_8010;
/// attAttachData: the file's bytes.
pub const ATT_DATA: u32 = 0x0006_800F;
/// attAttachment: MAPI properties (holds PR_ATTACH_LONG_FILENAME).
pub const ATT_MAPI: u32 = 0x0006_9005;
/// PR_ATTACH_LONG_FILENAME, PT_STRING8 / PT_UNICODE.
const PR_LONG_FILENAME_A: u32 = 0x3707_001E;
const PR_LONG_FILENAME_W: u32 = 0x3707_001F;

/// Limits: the whole stream, any one attribute, and the attachment count.
pub const MAX_INPUT: usize = 50 * 1024 * 1024;
pub const MAX_ATTACHMENTS: usize = 512;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TnefFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TnefError {
    NotTnef,
    Truncated,
    BadChecksum,
    TooLarge,
}

impl TnefError {
    /// The chip's text (REQ-ATT-25).
    pub fn chip(&self) -> &'static str {
        "could not decode"
    }
}

fn u16_at(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

fn cstr(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..end]).into_owned()
}

/// The long file name from an attAttachment MAPI property block, if present.
fn long_name(b: &[u8]) -> Option<String> {
    let count = u32_at(b, 0)? as usize;
    let mut i = 4;
    for _ in 0..count.min(1024) {
        let tag = u32_at(b, i)?;
        i += 4;
        let ty = tag & 0xFFFF;
        match ty {
            0x001E | 0x001F | 0x0102 => {
                let n = u32_at(b, i)? as usize;
                i += 4;
                let mut val = None;
                for _ in 0..n.min(64) {
                    let len = u32_at(b, i)? as usize;
                    i += 4;
                    let data = b.get(i..i.checked_add(len)?)?;
                    i += len.div_ceil(4) * 4;
                    val = Some(data.to_vec());
                }
                if tag == PR_LONG_FILENAME_A {
                    return val.map(|v| cstr(&v));
                }
                if tag == PR_LONG_FILENAME_W {
                    let v = val?;
                    let units: Vec<u16> = v.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&u| u != 0).collect();
                    return Some(String::from_utf16_lossy(&units));
                }
            }
            0x0002 | 0x000B => i += 4,
            0x0003 | 0x0004 => i += 4,
            0x0005 | 0x0007 | 0x0014 | 0x0040 => i += 8,
            _ => return None,
        }
    }
    None
}

/// Decode the files inside a TNEF stream.
pub fn decode(b: &[u8]) -> Result<Vec<TnefFile>, TnefError> {
    if b.len() > MAX_INPUT {
        return Err(TnefError::TooLarge);
    }
    if u32_at(b, 0) != Some(SIGNATURE) {
        return Err(TnefError::NotTnef);
    }
    let mut i = 6;
    let mut files: Vec<TnefFile> = vec![];
    let mut current: Option<TnefFile> = None;
    while i < b.len() {
        let level = *b.get(i).ok_or(TnefError::Truncated)?;
        let id = u32_at(b, i + 1).ok_or(TnefError::Truncated)?;
        let len = u32_at(b, i + 5).ok_or(TnefError::Truncated)? as usize;
        let start = i + 9;
        let end = start.checked_add(len).ok_or(TnefError::Truncated)?;
        let data = b.get(start..end).ok_or(TnefError::Truncated)?;
        let sum = u16_at(b, end).ok_or(TnefError::Truncated)?;
        let calc = data.iter().fold(0u32, |a, &x| a.wrapping_add(x as u32)) as u16;
        if sum != calc {
            return Err(TnefError::BadChecksum);
        }
        if level == LVL_ATTACHMENT {
            match id {
                ATT_RENDDATA => {
                    if let Some(f) = current.take() {
                        files.push(f);
                    }
                    if files.len() >= MAX_ATTACHMENTS {
                        return Err(TnefError::TooLarge);
                    }
                    current = Some(TnefFile { name: String::new(), bytes: vec![] });
                }
                ATT_TITLE => {
                    if let Some(f) = current.as_mut() {
                        if f.name.is_empty() {
                            f.name = cstr(data);
                        }
                    }
                }
                ATT_DATA => {
                    if let Some(f) = current.as_mut() {
                        f.bytes = data.to_vec();
                    }
                }
                ATT_MAPI => {
                    if let (Some(f), Some(n)) = (current.as_mut(), long_name(data)) {
                        f.name = n;
                    }
                }
                _ => {}
            }
        }
        i = end + 2;
    }
    if let Some(f) = current.take() {
        files.push(f);
    }
    for (n, f) in files.iter_mut().enumerate() {
        if f.name.is_empty() {
            f.name = format!("attachment-{}", n + 1);
        }
    }
    Ok(files)
}

/// Build a TNEF stream (for tests and fixtures).
pub fn encode(files: &[TnefFile]) -> Vec<u8> {
    fn attr(out: &mut Vec<u8>, level: u8, id: u32, data: &[u8]) {
        out.push(level);
        out.extend_from_slice(&id.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(data);
        let sum = data.iter().fold(0u32, |a, &x| a.wrapping_add(x as u32)) as u16;
        out.extend_from_slice(&sum.to_le_bytes());
    }
    let mut out = SIGNATURE.to_le_bytes().to_vec();
    out.extend_from_slice(&0x0001u16.to_le_bytes());
    attr(&mut out, LVL_MESSAGE, 0x0008_9006, &[0x01, 0x00, 0x01, 0x00]); // attTnefVersion-like
    for f in files {
        attr(&mut out, LVL_ATTACHMENT, ATT_RENDDATA, &[0u8; 14]);
        let mut short = f.name.clone().into_bytes();
        short.push(0);
        attr(&mut out, LVL_ATTACHMENT, ATT_TITLE, &short);
        attr(&mut out, LVL_ATTACHMENT, ATT_DATA, &f.bytes);
        let mut mapi = 1u32.to_le_bytes().to_vec();
        mapi.extend_from_slice(&PR_LONG_FILENAME_A.to_le_bytes());
        mapi.extend_from_slice(&1u32.to_le_bytes());
        let mut name = f.name.clone().into_bytes();
        name.push(0);
        mapi.extend_from_slice(&(name.len() as u32).to_le_bytes());
        let pad = name.len().div_ceil(4) * 4 - name.len();
        mapi.extend_from_slice(&name);
        mapi.extend(std::iter::repeat_n(0u8, pad));
        attr(&mut out, LVL_ATTACHMENT, ATT_MAPI, &mapi);
    }
    out
}

/// The chips for a `winmail.dat` (REQ-ATT-24): each embedded file as an
/// ordinary attachment marked "from winmail.dat"; the original record stays.
pub fn extract(
    original: &riffle_store::attachments::AttachmentRecord,
    dat: &[u8],
) -> Result<Vec<(riffle_store::attachments::AttachmentRecord, Vec<u8>)>, TnefError> {
    use riffle_store::attachments::{AttachmentState, Disposition};
    Ok(decode(dat)?
        .into_iter()
        .enumerate()
        .map(|(i, f)| {
            let name = super::names::sanitise(&f.name);
            let assessed = super::risk::assess(&name, "application/octet-stream", Some(&f.bytes));
            let mut r = original.clone();
            r.id = format!("{}:tnef{i}", original.id);
            r.part_id = format!("{}:tnef{i}", original.part_id);
            r.filename = name;
            r.declared_type = super::risk::sniff(&f.bytes).unwrap_or("application/octet-stream").to_string();
            r.size = f.bytes.len() as u64;
            r.disposition = Disposition::Extracted;
            r.state = AttachmentState::Cached;
            r.risk = assessed.level;
            (r, f.bytes)
        })
        .collect())
}

/// The chip label suffix for extracted files.
pub const FROM_WINMAIL: &str = "from winmail.dat";

/// Whether a file name is a TNEF container.
pub fn is_tnef(name: &str, declared_type: &str) -> bool {
    name.eq_ignore_ascii_case("winmail.dat") || declared_type == "application/ms-tnef" || declared_type == "application/vnd.ms-tnef"
}
