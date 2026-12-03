//! Just enough of the ZIP format to read one member of a ROM zip (stored or deflated):
//! the central directory, then the member's data, inflated and checked against its CRC32.
//! Used for the Stern SAM flash image, which rom2altsound reads itself (no emulation), and
//! by the ROM verifier, which also writes correctly named copies of ROM zips ([`Writer`]).

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// One member, as the central directory lists it.
#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    pub method: u16,
    pub crc32: u32,
    pub compressed: u64,
    pub size: u64,
    local_header: u64,
}

fn u16_at(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}

fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}

/// The members of a zip file.
pub fn list(path: &Path) -> Result<Vec<Entry>, String> {
    let err = |e: std::io::Error| format!("{}: {e}", path.display());
    let mut f = File::open(path).map_err(err)?;
    let len = f.seek(SeekFrom::End(0)).map_err(err)?;
    // The end of central directory record is in the last 22 + 65535 bytes.
    let tail_len = len.min(22 + 65535);
    let mut tail = vec![0u8; tail_len as usize];
    f.seek(SeekFrom::Start(len - tail_len)).map_err(err)?;
    f.read_exact(&mut tail).map_err(err)?;
    let eocd = (0..tail.len().saturating_sub(21))
        .rev()
        .find(|&i| tail[i..i + 4] == *b"PK\x05\x06")
        .ok_or_else(|| format!("{}: not a zip file", path.display()))?;
    let count = u16_at(&tail, eocd + 10) as usize;
    let cd_size = u32_at(&tail, eocd + 12) as u64;
    let cd_off = u32_at(&tail, eocd + 16) as u64;
    if cd_off == 0xFFFF_FFFF || cd_size == 0xFFFF_FFFF {
        return Err(format!("{}: zip64 is not supported", path.display()));
    }
    if cd_off.saturating_add(cd_size) > len {
        return Err(format!("{}: bad central directory", path.display()));
    }
    let mut cd = vec![0u8; cd_size as usize];
    f.seek(SeekFrom::Start(cd_off)).map_err(err)?;
    f.read_exact(&mut cd).map_err(err)?;
    let mut out = Vec::with_capacity(count);
    let mut p = 0;
    while p + 46 <= cd.len() && cd[p..p + 4] == *b"PK\x01\x02" {
        let name_len = u16_at(&cd, p + 28) as usize;
        let extra_len = u16_at(&cd, p + 30) as usize;
        let comment_len = u16_at(&cd, p + 32) as usize;
        let name =
            String::from_utf8_lossy(cd.get(p + 46..p + 46 + name_len).unwrap_or(&[])).into_owned();
        out.push(Entry {
            name,
            method: u16_at(&cd, p + 10),
            crc32: u32_at(&cd, p + 16),
            compressed: u32_at(&cd, p + 20) as u64,
            size: u32_at(&cd, p + 24) as u64,
            local_header: u32_at(&cd, p + 42) as u64,
        });
        p += 46 + name_len + extra_len + comment_len;
    }
    Ok(out)
}

/// Reads one member, inflated, and checks its CRC32.
pub fn read(path: &Path, e: &Entry) -> Result<Vec<u8>, String> {
    let err = |m: String| format!("{} ({}): {m}", path.display(), e.name);
    let data = read_raw(path, e)?;
    let bytes = match e.method {
        0 => data,
        8 => {
            let out = miniz_oxide::inflate::decompress_to_vec_with_limit(&data, e.size as usize)
                .map_err(|x| err(format!("inflate: {x:?}")))?;
            drop(data);
            out
        }
        m => return Err(err(format!("compression method {m} is not supported"))),
    };
    if bytes.len() as u64 != e.size {
        return Err(err(format!("{} bytes, {} expected", bytes.len(), e.size)));
    }
    let crc = crc32(&bytes);
    if crc != e.crc32 {
        return Err(err(format!("CRC32 {crc:08x}, {:08x} expected", e.crc32)));
    }
    Ok(bytes)
}

/// Where a member's stored bytes start in the zip file.
pub fn data_offset(path: &Path, e: &Entry) -> Result<u64, String> {
    let err = |m: String| format!("{} ({}): {m}", path.display(), e.name);
    let mut f = File::open(path).map_err(|x| err(x.to_string()))?;
    let mut lh = [0u8; 30];
    f.seek(SeekFrom::Start(e.local_header))
        .and_then(|_| f.read_exact(&mut lh))
        .map_err(|x| err(x.to_string()))?;
    if lh[..4] != *b"PK\x03\x04" {
        return Err(err("bad local header".into()));
    }
    Ok(e.local_header + 30 + u16_at(&lh, 26) as u64 + u16_at(&lh, 28) as u64)
}

/// Passes one member's data, inflated, to `sink` a piece at a time (a member of any size
/// in a bounded memory), and checks its size and its CRC32.
pub fn stream(
    path: &Path,
    e: &Entry,
    sink: &mut dyn FnMut(&[u8]) -> Result<(), String>,
) -> Result<(), String> {
    use miniz_oxide::inflate::stream::{InflateState, inflate};
    use miniz_oxide::{DataFormat, MZFlush, MZStatus};
    let err = |m: String| format!("{} ({}): {m}", path.display(), e.name);
    let mut f = File::open(path).map_err(|x| err(x.to_string()))?;
    f.seek(SeekFrom::Start(data_offset(path, e)?))
        .map_err(|x| err(x.to_string()))?;
    let mut left = e.compressed;
    let mut crc = Crc32::default();
    let mut total = 0u64;
    let mut take = |data: &[u8]| -> Result<(), String> {
        total += data.len() as u64;
        if total > e.size {
            return Err(err(format!("more than the {} bytes listed", e.size)));
        }
        crc.update(data);
        sink(data)
    };
    let mut buf = vec![0u8; 256 << 10];
    let mut fill = |buf: &mut [u8]| -> Result<usize, String> {
        let n = (buf.len() as u64).min(left) as usize;
        f.read_exact(&mut buf[..n])
            .map_err(|x| err(x.to_string()))?;
        left -= n as u64;
        Ok(n)
    };
    match e.method {
        0 => loop {
            let n = fill(&mut buf)?;
            if n == 0 {
                break;
            }
            take(&buf[..n])?;
        },
        8 => {
            let mut state = InflateState::new_boxed(DataFormat::Raw);
            let mut out = vec![0u8; 256 << 10];
            'member: loop {
                let n = fill(&mut buf)?;
                let mut input = &buf[..n];
                loop {
                    let r = inflate(&mut state, input, &mut out, MZFlush::None);
                    input = &input[r.bytes_consumed..];
                    take(&out[..r.bytes_written])?;
                    match r.status {
                        Ok(MZStatus::StreamEnd) => break 'member,
                        // Ok: more to do; a buffer error: more input is needed.
                        Ok(_) if r.bytes_consumed + r.bytes_written > 0 => {}
                        Ok(_) | Err(miniz_oxide::MZError::Buf) => break,
                        Err(x) => return Err(err(format!("inflate: {x:?}"))),
                    }
                }
                if n == 0 {
                    return Err(err("inflate: the data ends early".into()));
                }
            }
        }
        m => return Err(err(format!("compression method {m} is not supported"))),
    }
    if total != e.size {
        return Err(err(format!("{total} bytes, {} expected", e.size)));
    }
    let crc = crc.value();
    if crc != e.crc32 {
        return Err(err(format!("CRC32 {crc:08x}, {:08x} expected", e.crc32)));
    }
    Ok(())
}

/// One member's stored bytes, as they are in the zip (compressed with `e.method`), for
/// copying it into another zip without recompressing it.
pub fn read_raw(path: &Path, e: &Entry) -> Result<Vec<u8>, String> {
    let err = |m: String| format!("{} ({}): {m}", path.display(), e.name);
    let mut f = File::open(path).map_err(|x| err(x.to_string()))?;
    let mut lh = [0u8; 30];
    f.seek(SeekFrom::Start(e.local_header))
        .and_then(|_| f.read_exact(&mut lh))
        .map_err(|x| err(x.to_string()))?;
    if lh[..4] != *b"PK\x03\x04" {
        return Err(err("bad local header".into()));
    }
    let skip = 30 + u16_at(&lh, 26) as u64 + u16_at(&lh, 28) as u64;
    let mut data = vec![0u8; e.compressed as usize];
    f.seek(SeekFrom::Start(e.local_header + skip))
        .and_then(|_| f.read_exact(&mut data))
        .map_err(|x| err(x.to_string()))?;
    Ok(data)
}

/// Writes a zip from members given as they are stored (no zip64, no data descriptor).
#[derive(Default)]
pub struct Writer {
    data: Vec<u8>,
    central: Vec<u8>,
    count: u16,
}

impl Writer {
    /// Adds a member: `stored` is its data compressed with `method` (0 stored, 8 deflate),
    /// `crc32` and `size` those of the uncompressed data.
    pub fn add_raw(&mut self, name: &str, method: u16, crc32: u32, size: u64, stored: &[u8]) {
        let offset = self.data.len() as u32;
        let header = |sig: &[u8], central: bool| {
            let mut h = Vec::new();
            h.extend_from_slice(sig);
            if central {
                h.extend_from_slice(&20u16.to_le_bytes()); // made by
            }
            h.extend_from_slice(&20u16.to_le_bytes()); // needed to extract
            h.extend_from_slice(&0u16.to_le_bytes()); // flags
            h.extend_from_slice(&method.to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes()); // time
            h.extend_from_slice(&0x0021u16.to_le_bytes()); // date: 1980-01-01
            h.extend_from_slice(&crc32.to_le_bytes());
            h.extend_from_slice(&(stored.len() as u32).to_le_bytes());
            h.extend_from_slice(&(size as u32).to_le_bytes());
            h.extend_from_slice(&(name.len() as u16).to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes()); // extra
            if central {
                h.extend_from_slice(&[0; 6]); // comment length, disk, internal attributes
                h.extend_from_slice(&0u32.to_le_bytes()); // external attributes
                h.extend_from_slice(&offset.to_le_bytes());
            }
            h.extend_from_slice(name.as_bytes());
            h
        };
        self.data.extend(header(b"PK\x03\x04", false));
        self.data.extend_from_slice(stored);
        self.central.extend(header(b"PK\x01\x02", true));
        self.count += 1;
    }

    /// Adds a member from its uncompressed data (deflated).
    pub fn add(&mut self, name: &str, data: &[u8]) {
        let packed = miniz_oxide::deflate::compress_to_vec(data, 6);
        self.add_raw(name, 8, crc32(data), data.len() as u64, &packed);
    }

    pub fn finish(mut self) -> Vec<u8> {
        let cd_off = self.data.len() as u32;
        let cd_size = self.central.len() as u32;
        self.data.extend_from_slice(&self.central);
        self.data.extend_from_slice(b"PK\x05\x06");
        self.data.extend_from_slice(&[0, 0, 0, 0]);
        self.data.extend_from_slice(&self.count.to_le_bytes());
        self.data.extend_from_slice(&self.count.to_le_bytes());
        self.data.extend_from_slice(&cd_size.to_le_bytes());
        self.data.extend_from_slice(&cd_off.to_le_bytes());
        self.data.extend_from_slice(&[0, 0]);
        self.data
    }
}

/// A CRC-32 (IEEE, as zip uses it) fed a piece at a time.
pub struct Crc32(u32);

impl Default for Crc32 {
    fn default() -> Self {
        Crc32(!0)
    }
}

impl Crc32 {
    pub fn update(&mut self, data: &[u8]) {
        static TABLE: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
        let t = TABLE.get_or_init(|| {
            let mut t = [0u32; 256];
            for (i, e) in t.iter_mut().enumerate() {
                let mut c = i as u32;
                for _ in 0..8 {
                    c = if c & 1 != 0 {
                        0xEDB8_8320 ^ (c >> 1)
                    } else {
                        c >> 1
                    };
                }
                *e = c;
            }
            t
        });
        self.0 = data.iter().fold(self.0, |c, &b| {
            t[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8)
        });
    }

    pub fn value(&self) -> u32 {
        !self.0
    }
}

/// CRC-32 (IEEE, as zip uses it).
pub fn crc32(data: &[u8]) -> u32 {
    let mut c = Crc32::default();
    c.update(data);
    c.value()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_known_values() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(
            crc32(b"The quick brown fox jumps over the lazy dog"),
            0x414F_A339
        );
    }

    #[test]
    fn reads_a_stored_member() {
        // A one-member zip, method 0, built by hand.
        let data = b"hello sam";
        let crc = crc32(data);
        let name = b"a.bin";
        let mut z = Vec::new();
        z.extend_from_slice(b"PK\x03\x04");
        z.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        z.extend_from_slice(&crc.to_le_bytes());
        z.extend_from_slice(&(data.len() as u32).to_le_bytes());
        z.extend_from_slice(&(data.len() as u32).to_le_bytes());
        z.extend_from_slice(&(name.len() as u16).to_le_bytes());
        z.extend_from_slice(&[0, 0]);
        z.extend_from_slice(name);
        z.extend_from_slice(data);
        let cd = z.len() as u32;
        z.extend_from_slice(b"PK\x01\x02");
        z.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        z.extend_from_slice(&crc.to_le_bytes());
        z.extend_from_slice(&(data.len() as u32).to_le_bytes());
        z.extend_from_slice(&(data.len() as u32).to_le_bytes());
        z.extend_from_slice(&(name.len() as u16).to_le_bytes());
        z.extend_from_slice(&[0; 12]);
        z.extend_from_slice(&0u32.to_le_bytes());
        z.extend_from_slice(name);
        let cd_size = z.len() as u32 - cd;
        z.extend_from_slice(b"PK\x05\x06");
        z.extend_from_slice(&[0, 0, 0, 0, 1, 0, 1, 0]);
        z.extend_from_slice(&cd_size.to_le_bytes());
        z.extend_from_slice(&cd.to_le_bytes());
        z.extend_from_slice(&[0, 0]);
        let dir = std::env::temp_dir().join(format!("rom2altsound-zip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.zip");
        std::fs::write(&p, &z).unwrap();
        let l = list(&p).unwrap();
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].name, "a.bin");
        assert_eq!(read(&p, &l[0]).unwrap(), data);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn writer_round_trip() {
        let mut w = Writer::default();
        w.add("a.bin", b"hello hello hello hello");
        w.add_raw("dir/b.bin", 0, crc32(b"raw"), 3, b"raw");
        let dir = std::env::temp_dir().join(format!("rom2altsound-zipw-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("w.zip");
        std::fs::write(&p, w.finish()).unwrap();
        let l = list(&p).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].method, 8);
        assert_eq!(read(&p, &l[0]).unwrap(), b"hello hello hello hello");
        assert_eq!(l[1].name, "dir/b.bin");
        assert_eq!(read(&p, &l[1]).unwrap(), b"raw");
        assert_eq!(read_raw(&p, &l[1]).unwrap(), b"raw");
        for e in &l {
            let mut got = Vec::new();
            stream(&p, e, &mut |d| {
                got.extend_from_slice(d);
                Ok(())
            })
            .unwrap();
            assert_eq!(got, read(&p, e).unwrap());
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn large_members_stream_and_damaged_ones_are_refused() {
        // Compressible and not, over several buffers.
        let mut x = 1u32;
        let data: Vec<u8> = (0..1_500_000u32)
            .map(|i| {
                x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                if i % 3 == 0 { (x >> 24) as u8 } else { 7 }
            })
            .collect();
        let mut w = Writer::default();
        w.add("big.bin", &data);
        let zip = w.finish();
        let dir = std::env::temp_dir().join(format!("rom2altsound-zips-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("s.zip");
        std::fs::write(&p, &zip).unwrap();
        let mut e = list(&p).unwrap().remove(0);
        let mut got = Vec::new();
        let mut sink = |d: &[u8]| {
            got.extend_from_slice(d);
            Ok(())
        };
        stream(&p, &e, &mut sink).unwrap();
        assert!(got == data);
        // Listed smaller, cut short, or with another CRC32: an error, never more data.
        let mut none = |_: &[u8]| Ok(());
        e.size -= 1;
        assert!(stream(&p, &e, &mut none).is_err());
        e.size += 1;
        e.compressed /= 2;
        assert!(stream(&p, &e, &mut none).is_err());
        e.compressed *= 2;
        e.crc32 ^= 1;
        assert!(stream(&p, &e, &mut none).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
