//! Stern SPIKE 1 (2012-2020): the sounds of the game program and its `image.bin`, read
//! statically.
//!
//! A SPIKE 1 game is an ARM Linux program that mixes its sounds itself; `image.bin` (up to
//! 1.9 GB) holds its assets. Format, as worked out and checked on Ghostbusters Pro 1.17.0
//! (PinMAME set gbust_117) against the DAC output of the game running in PinMAME
//! (`docs/families/stern-spike1.md`):
//!
//! - A location is a u64: bank in bits 56-63, offset below; file offset = offset + bank *
//!   0x800000.
//! - The script table of `image.bin` (program variables `hook_sound_script_table_*`): one
//!   location per script and language.
//! - A script: one opcode byte and its arguments, unaligned. The opcodes' names and lengths
//!   are read from the program's own table (`sscr_op_table`).
//! - A stream: `u32 frames, u16 channels, u8 rate divisor, u8 codec`, then samples: 16 bits
//!   interleaved (codec 0) or IMA ADPCM (codec 1, a nibble per channel in turn).
//! - The call table of the program (`sound_effect_table_data`, 20 bytes a record): the
//!   16-bit call id is the index, `+8` the list of script ids it picks one from.
//!
//! The image is never loaded whole: [`Image`] reads what is asked at its position. Every
//! value read is taken as untrusted: bounds checked, sizes capped.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::File;

include!(concat!(env!("OUT_DIR"), "/spike1_sets.rs"));

/// A SPIKE 1 set of PinMAME's driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Set {
    pub name: &'static str,
    /// The program's file name (`game`, or `gamer` on one ELG title) and CRC32.
    pub program: &'static str,
    pub program_crc: u32,
    /// The CRC32 and the length of `image.bin`; None on the ELG titles (Transformers The
    /// Pin, Avengers The Pin), whose sounds are WAV files of the set.
    pub image: Option<(u32, u64)>,
}

/// The SPIKE 1 set of PinMAME's driver with this name.
pub fn spike1_set(rom: &str) -> Option<Set> {
    SPIKE1_SETS
        .iter()
        .find(|s| s.0 == rom)
        .map(|&(name, program, program_crc, _, icrc, ilen)| Set {
            name,
            program,
            program_crc,
            image: (ilen > 0).then_some((icrc, ilen)),
        })
}

/// The bank size of a location.
const BANK: u64 = 0x80_0000;
/// The asset image never is 4 GB (a location's offset on the board), and the table searches
/// read its first part only.
const SEARCH: u64 = 64 << 20;
/// A program is a few MB (the largest of PinMAME's sets: 7 MB).
pub const MAX_PROGRAM: u64 = 64 << 20;
/// The longest stream or rendered sequence taken, in seconds at the DAC rate (the longest of
/// Ghostbusters is 187 s).
const MAX_SECS: u64 = 20 * 60;
const MAX_SCRIPTS: u32 = 0x1_0000;
const MAX_LANGS: usize = 16;
const MAX_CALLS: usize = 0x1_0000;
const MAX_LIST: usize = 4096;
/// Bytes and instructions of one script.
const MAX_SCRIPT: usize = 64 << 10;
/// Plays of one script, and instructions run (finite loops unrolled).
const MAX_PLAYS: usize = 1024;
const MAX_STEPS: usize = 20_000;

/// The DAC buffer, in frames, and the script ticks per second the sound thread aims at.
const BUFFER: u64 = 200;
const TICK_HZ: u64 = 4000;

// ------------------------------------------------------------------------------- image

/// `image.bin`, read at any position, from a file (the whole of it, or the part of a zip
/// where a stored member is).
pub struct Image {
    back: Back,
    len: u64,
}

enum Back {
    File {
        file: File,
        base: u64,
    },
    #[cfg(test)]
    Mem(Vec<u8>),
}

impl Image {
    pub fn new(file: File, base: u64, len: u64) -> Self {
        Image {
            back: Back::File { file, base },
            len,
        }
    }

    #[cfg(test)]
    pub fn mem(b: Vec<u8>) -> Self {
        Image {
            len: b.len() as u64,
            back: Back::Mem(b),
        }
    }

    pub fn len(&self) -> u64 {
        self.len
    }

    /// Fills `buf` from `off`; None past the end or on a read error.
    pub fn read(&self, off: u64, buf: &mut [u8]) -> Option<()> {
        let end = off.checked_add(buf.len() as u64)?;
        if end > self.len {
            return None;
        }
        match &self.back {
            Back::File { file, base } => read_at(file, base + off, buf).ok(),
            #[cfg(test)]
            Back::Mem(b) => {
                buf.copy_from_slice(&b[off as usize..end as usize]);
                Some(())
            }
        }
    }

    /// Up to `n` bytes from `off` (fewer at the end of the image).
    fn some(&self, off: u64, n: usize) -> Option<Vec<u8>> {
        let n = (n as u64).min(self.len.checked_sub(off)?) as usize;
        let mut v = vec![0u8; n];
        self.read(off, &mut v)?;
        Some(v)
    }

    fn u64(&self, off: u64) -> Option<u64> {
        let mut b = [0u8; 8];
        self.read(off, &mut b)?;
        Some(u64::from_le_bytes(b))
    }

    /// The file offset of a location, when it is in the image.
    fn loc(&self, p: u64) -> Option<u64> {
        let off = (p & ((1 << 56) - 1)).checked_add((p >> 56) * BANK)?;
        (off < self.len).then_some(off)
    }
}

#[cfg(unix)]
fn read_at(f: &File, off: u64, buf: &mut [u8]) -> std::io::Result<()> {
    std::os::unix::fs::FileExt::read_exact_at(f, buf, off)
}

#[cfg(windows)]
fn read_at(f: &File, mut off: u64, mut buf: &mut [u8]) -> std::io::Result<()> {
    use std::os::windows::fs::FileExt;
    while !buf.is_empty() {
        let n = f.seek_read(buf, off)?;
        if n == 0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        off += n as u64;
        buf = &mut buf[n..];
    }
    Ok(())
}

// ------------------------------------------------------------------------------- program

struct Seg {
    off: usize,
    vaddr: u32,
    filesz: u32,
    memsz: u32,
    writable: bool,
}

/// The game program: a 32-bit little-endian ARM ELF, its loaded segments and its symbols.
pub struct Elf {
    data: Vec<u8>,
    segs: Vec<Seg>,
    syms: HashMap<String, (u32, u32)>,
    names: HashMap<u32, String>,
}

fn u16_at(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        b.get(o..o.checked_add(2)?)?.try_into().ok()?,
    ))
}

fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        b.get(o..o.checked_add(4)?)?.try_into().ok()?,
    ))
}

fn u64_at(b: &[u8], o: usize) -> Option<u64> {
    Some(u64::from_le_bytes(
        b.get(o..o.checked_add(8)?)?.try_into().ok()?,
    ))
}

/// Whether these bytes start a 32-bit little-endian ARM ELF.
pub fn is_arm_elf(b: &[u8]) -> bool {
    b.starts_with(b"\x7fELF\x01\x01") && u16_at(b, 18) == Some(40)
}

/// The name of a C++ static variable: `_ZL13sscr_op_table` is `sscr_op_table`.
fn demangled(s: &str) -> &str {
    let Some(r) = s.strip_prefix("_ZL") else {
        return s;
    };
    let name = r.trim_start_matches(|c: char| c.is_ascii_digit());
    match r[..r.len() - name.len()].parse::<usize>() {
        Ok(n) if n == name.len() => name,
        _ => s,
    }
}

impl Elf {
    pub fn new(data: Vec<u8>) -> Result<Self, String> {
        Self::parse(data).ok_or_else(|| "not a 32-bit ARM Linux program".to_owned())
    }

    fn parse(data: Vec<u8>) -> Option<Self> {
        if !is_arm_elf(&data) {
            return None;
        }
        let b = &data;
        let u = |o: usize| u32_at(b, o).map(|v| v as usize);
        let (ph, sh) = (u(28)?, u(32)?);
        let (phn, shn) = (u16_at(b, 44)? as usize, u16_at(b, 48)? as usize);
        let mut segs = Vec::new();
        for i in 0..phn {
            let o = ph.checked_add(32 * i)?;
            let w = |k: usize| u32_at(b, o + 4 * k);
            // PT_LOAD
            if w(0)? == 1 {
                segs.push(Seg {
                    off: w(1)? as usize,
                    vaddr: w(2)?,
                    filesz: w(4)?,
                    memsz: w(5)?,
                    writable: w(6)? & 2 != 0,
                });
            }
        }
        let mut syms = HashMap::new();
        let mut names = HashMap::new();
        // The symbols are extra: a damaged table leaves what was read.
        let mut section = |i: usize| -> Option<()> {
            let s = sh.checked_add(40 * i)?;
            if u(s + 4)? != 2 {
                return Some(()); // SHT_SYMTAB
            }
            let (off, size, link) = (u(s + 16)?, u(s + 20)?, u(s + 24)?);
            if link >= shn {
                return None;
            }
            let strings = u(sh.checked_add(40 * link)?.checked_add(16)?)?;
            for k in 0..(size / 16).min(1 << 20) {
                let o = off.checked_add(16 * k)?;
                let (n, v, sz) = (u(o)?, u32_at(b, o + 4)?, u32_at(b, o + 8)?);
                if n == 0 || u16_at(b, o + 14)? == 0 {
                    continue;
                }
                let t = b.get(strings.checked_add(n)?..)?;
                // Template names are long; the ones looked for are not.
                let Some(end) = t.iter().take(128).position(|&c| c == 0) else {
                    continue;
                };
                let Ok(name) = std::str::from_utf8(&t[..end]) else {
                    continue;
                };
                let name = demangled(name);
                syms.entry(name.to_owned()).or_insert((v, sz));
                if name.starts_with(LIST_PREFIX) {
                    names.entry(v).or_insert_with(|| name.to_owned());
                }
            }
            Some(())
        };
        for i in 0..shn {
            if section(i).is_none() {
                break;
            }
        }
        Some(Elf {
            data,
            segs,
            syms,
            names,
        })
    }

    /// Drops the symbols (tests of the search by signature).
    #[cfg(test)]
    fn strip(&mut self) {
        self.syms.clear();
        self.names.clear();
    }

    /// The file offset of an address with file data behind it.
    fn off(&self, a: u32) -> Option<usize> {
        let s = self
            .segs
            .iter()
            .find(|s| a >= s.vaddr && a - s.vaddr < s.filesz)?;
        s.off.checked_add((a - s.vaddr) as usize)
    }

    /// The address is in a loaded segment (file data or not).
    fn mapped(&self, a: u32) -> bool {
        self.segs
            .iter()
            .any(|s| a >= s.vaddr && a - s.vaddr < s.memsz)
    }

    fn u8(&self, a: u32) -> Option<u8> {
        self.data.get(self.off(a)?).copied()
    }

    fn u32(&self, a: u32) -> Option<u32> {
        u32_at(&self.data, self.off(a)?)
    }

    fn u64(&self, a: u32) -> Option<u64> {
        u64_at(&self.data, self.off(a)?)
    }

    /// The zero-terminated string at an address (up to 64 bytes).
    fn text(&self, a: u32) -> Option<&str> {
        let t = self.data.get(self.off(a)?..)?;
        let end = t.iter().take(64).position(|&c| c == 0)?;
        std::str::from_utf8(&t[..end]).ok()
    }

    fn sym(&self, name: &str) -> Option<(u32, u32)> {
        self.syms.get(name).copied()
    }
}

/// The program's script lists are symbols `ssi_list_se_<name>`.
const LIST_PREFIX: &str = "ssi_list_";

// ------------------------------------------------------------------------------- opcodes

/// The script opcodes rom2altsound acts on; the others are stepped over by their length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Invalid,
    AssignFader,
    Attenuation,
    EndLoop,
    Header,
    Loop,
    Play,
    Quiet,
    Wait,
    WaitFor,
    Other,
}

fn op_named(name: &str) -> Op {
    match name {
        "INVALID" => Op::Invalid,
        "ASSIGNFADER" => Op::AssignFader,
        "ATTENUATION" => Op::Attenuation,
        "ENDLOOP" => Op::EndLoop,
        "HEADER" => Op::Header,
        "LOOP" => Op::Loop,
        "PLAY" => Op::Play,
        "QUIET" => Op::Quiet,
        "WAIT" => Op::Wait,
        "WAITFOR" => Op::WaitFor,
        _ => Op::Other,
    }
}

/// Ghostbusters' opcodes, for a program whose own table is not found.
const GBUST_OPS: [(Op, usize); 18] = [
    (Op::Invalid, 0),
    (Op::AssignFader, 2),
    (Op::Attenuation, 2),
    (Op::EndLoop, 0),
    (Op::Other, 2),
    (Op::Header, 6),
    (Op::Other, 0),
    (Op::Loop, 1),
    (Op::Other, 4),
    (Op::Other, 15),
    (Op::Play, 9),
    (Op::Quiet, 1),
    (Op::Other, 2),
    (Op::Other, 4),
    (Op::Other, 1),
    (Op::Wait, 4),
    (Op::WaitFor, 1),
    (Op::Other, 8),
];

/// The program's opcode table: per opcode its name and its argument bytes. None when the
/// program has none that reads, or when one lacks what a script needs.
fn op_table(elf: &Elf) -> Option<Vec<(Op, usize)>> {
    let mut at = match elf.sym("sscr_op_table") {
        Some((a, _)) => a,
        None => {
            // An entry (the first one, on Ghostbusters) points to "SSCR_OP_INVALID".
            let pat = b"SSCR_OP_INVALID\0";
            let o = elf.data.windows(pat.len()).position(|w| w == pat)?;
            let seg = elf
                .segs
                .iter()
                .find(|s| o >= s.off && o - s.off < s.filesz as usize)?;
            let name = seg.vaddr.checked_add((o - seg.off) as u32)?;
            elf.segs.iter().find_map(|s| {
                let d = elf.data.get(s.off..)?;
                let d = &d[..d.len().min(s.filesz as usize)];
                let i = d
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .position(|c| u32_at(c, 0) == Some(name))?;
                s.vaddr.checked_add(4 * i as u32)
            })?
        }
    };
    let name_at = |a: u32| {
        elf.u32(a)
            .and_then(|p| elf.text(p))
            .and_then(|s| s.strip_prefix("SSCR_OP_"))
    };
    if elf.sym("sscr_op_table").is_none() {
        for _ in 0..64 {
            match at.checked_sub(12).filter(|&a| name_at(a).is_some()) {
                Some(a) => at = a,
                None => break,
            }
        }
    }
    let mut out = Vec::new();
    while out.len() < 64 {
        let a = at.checked_add(12 * out.len() as u32)?;
        let Some(name) = name_at(a) else {
            break;
        };
        let len = elf.u32(a.checked_add(8)?)? as usize;
        let op = op_named(name);
        // What is read of the arguments has to be there.
        let need = match op {
            Op::AssignFader | Op::Attenuation => 2,
            Op::Loop | Op::Quiet | Op::WaitFor => 1,
            Op::Play => 9,
            Op::Wait => 4,
            _ => 0,
        };
        if len > 64 || len < need {
            return None;
        }
        out.push((op, len));
    }
    [Op::Invalid, Op::Header, Op::Play]
        .iter()
        .all(|o| out.iter().any(|(p, _)| p == o))
        .then_some(out)
}

/// One instruction of a script: what it is and its arguments (the first 16 bytes).
#[derive(Debug, Clone, Copy)]
pub struct Ins {
    op: Op,
    arg: [u8; 16],
}

/// Reads the script at `off`: a header first, up to the end opcode. None when it is not one.
fn parse_script(img: &Image, off: u64, ops: &[(Op, usize)]) -> Option<Vec<Ins>> {
    let mut b = img.some(off, 256)?;
    let mut out: Vec<Ins> = Vec::new();
    let mut p = 0usize;
    loop {
        if p + 80 > b.len() && b.len() < MAX_SCRIPT {
            // A longer script than what was read so far.
            let n = (b.len() * 4).min(MAX_SCRIPT);
            let more = img.some(off, n)?;
            if more.len() > b.len() {
                b = more;
            }
        }
        let (op, len) = *ops.get(*b.get(p)? as usize)?;
        if out.is_empty() != (op == Op::Header) {
            return None;
        }
        let a = b.get(p + 1..p + 1 + len)?;
        let mut arg = [0u8; 16];
        let n = len.min(16);
        arg[..n].copy_from_slice(&a[..n]);
        out.push(Ins { op, arg });
        if op == Op::Invalid {
            return Some(out);
        }
        p += 1 + len;
    }
}

// ------------------------------------------------------------------------------- streams

/// The header of a sound stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stream {
    /// File offset of the header (the samples follow, 8 bytes on).
    pub off: u64,
    pub frames: u32,
    pub channels: u16,
    pub divisor: u8,
    pub adpcm: bool,
}

impl Stream {
    /// Bytes of the samples in the image.
    pub fn bytes(&self) -> u64 {
        let n = u64::from(self.frames) * u64::from(self.channels);
        if self.adpcm { n.div_ceil(2) } else { n * 2 }
    }

    pub fn rate(&self, dac: u32) -> u32 {
        dac / u32::from(self.divisor)
    }

    /// Length in DAC frames.
    fn dac_frames(&self) -> u64 {
        u64::from(self.frames) * u64::from(self.divisor)
    }

    pub fn secs(&self, dac: u32) -> f64 {
        self.dac_frames() as f64 / f64::from(dac.max(1))
    }

    /// The samples, interleaved, at the stream's own rate.
    pub fn decode(&self, img: &Image) -> Option<Vec<i16>> {
        // The header was checked: at most MAX_SECS, and inside the image.
        let mut b = vec![0u8; self.bytes() as usize];
        img.read(self.off + 8, &mut b)?;
        if !self.adpcm {
            return Some(
                b.as_chunks::<2>()
                    .0
                    .iter()
                    .map(|c| i16::from_le_bytes(*c))
                    .collect(),
            );
        }
        let ch = usize::from(self.channels);
        let n = self.frames as usize * ch;
        let mut state = [(0i32, 0i32); 2];
        Some(
            (0..n)
                .map(|i| {
                    let nib = (b[i / 2] >> (4 * (i & 1))) & 15;
                    ima(&mut state[i % ch], nib)
                })
                .collect(),
        )
    }
}

/// One IMA ADPCM nibble.
fn ima(s: &mut (i32, i32), nib: u8) -> i16 {
    let st = crate::sam::STEP[s.1 as usize];
    let mut d = st >> 3;
    if nib & 1 != 0 {
        d += st >> 2;
    }
    if nib & 2 != 0 {
        d += st >> 1;
    }
    if nib & 4 != 0 {
        d += st;
    }
    s.0 = (if nib & 8 != 0 { s.0 - d } else { s.0 + d }).clamp(-32768, 32767);
    s.1 = (s.1 + crate::sam::IDX[nib as usize]).clamp(0, 88);
    s.0 as i16
}

/// The stream at a location, when its header makes sense and its samples are in the image.
fn stream_at(img: &Image, location: u64, dac: u32) -> Option<Stream> {
    let off = img.loc(location)?;
    let mut h = [0u8; 8];
    img.read(off, &mut h)?;
    let s = Stream {
        off,
        frames: u32_at(&h, 0)?,
        channels: u16_at(&h, 4)?,
        divisor: h[6],
        adpcm: h[7] == 1,
    };
    let ok = s.frames > 0
        && (1..=2).contains(&s.channels)
        && (1..=8).contains(&s.divisor)
        && h[7] <= 1
        && s.dac_frames() <= MAX_SECS * u64::from(dac)
        && off + 8 + s.bytes() <= img.len();
    ok.then_some(s)
}

// ------------------------------------------------------------------------------- scripts

/// A stream a script plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Play {
    pub stream: Stream,
    /// When, in DAC frames from the script's start, and how many frames of it are heard.
    pub at: u64,
    pub len: u64,
    pub track: u8,
    /// The script's attenuation of the track (1/3 dB units).
    pub atten: u8,
}

/// What a script plays, in order, with its endless loop.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Timeline {
    pub plays: Vec<Play>,
    /// DAC frames: the loop plays from `start` to `end` for ever.
    pub looped: Option<(u64, u64)>,
    pub end: u64,
}

impl Timeline {
    /// One stream played once from the start, whole: its file is the stream's own samples.
    pub fn single(&self) -> Option<&Play> {
        match self.plays.as_slice() {
            [p] if self.looped.is_none() && p.at == 0 && p.len == p.stream.dac_frames() => Some(p),
            _ => None,
        }
    }
}

/// What a script is.
#[derive(Debug, Clone, Default)]
pub struct Script {
    pub timeline: Timeline,
    /// The physical tracks the header asks for.
    pub tracks: u8,
    /// A track of it follows fader 0, the music's (the one speech and effects move).
    pub music: bool,
    /// Streams whose header does not read.
    pub bad_streams: usize,
}

/// Runs a script on paper: the plays in time, waits counted, finite loops unrolled, the
/// first endless loop kept. The game's 200-frame buffer grid (a stream ends, and the next
/// one starts, up to 199 frames late) and the faders' moves (ducking) are left out.
fn run_script(img: &Image, ins: &[Ins], dac: u32) -> Script {
    let mut s = Script::default();
    let rate = u64::from(dac.max(1));
    // Script ticks per DAC buffer, as the sound thread computes them.
    let ticks = (TICK_HZ / (rate / BUFFER).max(1)).max(1);
    let mut att = [0u8; 8];
    let mut playing: [Option<usize>; 8] = [None; 8];
    let mut now = 0u64;
    // (first instruction of the body, passes left; None: endless, and its start time)
    let mut loops: Vec<(usize, Option<u8>, u64)> = Vec::new();
    let limit = MAX_SECS * rate;
    let mut pc = 0;
    let mut steps = 0;
    let stop = |playing: &mut [Option<usize>; 8], plays: &mut [Play], t: usize, now: u64| {
        if let Some(p) = playing[t].take().and_then(|i| plays.get_mut(i)) {
            p.len = p.len.min(now.saturating_sub(p.at));
        }
    };
    while let Some(i) = ins.get(pc) {
        pc += 1;
        steps += 1;
        if steps > MAX_STEPS || now > limit {
            break;
        }
        let a = &i.arg;
        match i.op {
            Op::Invalid => break,
            Op::Header => s.tracks = a[0],
            Op::AssignFader => s.music |= a[1] == 0,
            Op::Attenuation => {
                if let Some(v) = att.get_mut(a[0] as usize) {
                    *v = a[1];
                }
            }
            Op::Loop if loops.len() < 5 => {
                loops.push((pc, (a[0] > 0).then_some(a[0]), now));
            }
            Op::EndLoop => match loops.last_mut() {
                Some((_, None, start)) => {
                    let start = *start;
                    if now > start && s.timeline.plays.iter().any(|p| p.at >= start) {
                        s.timeline.looped = Some((start, now));
                    }
                    break;
                }
                Some((body, Some(n), _)) if *n > 1 => {
                    *n -= 1;
                    pc = *body;
                }
                _ => {
                    loops.pop();
                }
            },
            Op::Play => {
                let t = a[0] as usize;
                let at = u64_at(a, 1).unwrap_or(u64::MAX);
                let Some(st) = stream_at(img, at, dac).filter(|_| t < 8) else {
                    s.bad_streams += 1;
                    continue;
                };
                stop(&mut playing, &mut s.timeline.plays, t, now);
                if s.timeline.plays.len() >= MAX_PLAYS {
                    break;
                }
                playing[t] = Some(s.timeline.plays.len());
                s.timeline.plays.push(Play {
                    stream: st,
                    at: now,
                    len: st.dac_frames(),
                    track: t as u8,
                    atten: att[t],
                });
            }
            Op::Quiet => {
                for t in (0..8).filter(|t| a[0] >> t & 1 != 0) {
                    stop(&mut playing, &mut s.timeline.plays, t, now);
                }
            }
            Op::Wait => {
                let n = u64::from(u32_at(a, 0).unwrap_or(0));
                now = now.saturating_add((n * BUFFER + ticks / 2) / ticks);
            }
            Op::WaitFor => {
                for t in (0..8).filter(|t| a[0] >> t & 1 != 0) {
                    if let Some(p) = playing[t].and_then(|i| s.timeline.plays.get(i)) {
                        now = now.max(p.at + p.len);
                    }
                }
            }
            Op::Loop | Op::Other => {}
        }
    }
    let t = &mut s.timeline;
    t.plays.retain(|p| p.len > 0);
    if let Some((_, end)) = t.looped {
        // The next cycle starts a track again: what still played is cut there.
        for p in &mut t.plays {
            p.len = p.len.min(end.saturating_sub(p.at));
        }
        t.end = end;
    } else {
        t.end = t.plays.iter().map(|p| p.at + p.len).max().unwrap_or(0);
    }
    if t.end > limit {
        // Not a sound any game has: refused rather than rendered.
        *t = Timeline::default();
    }
    s
}

/// What [`render`] makes.
pub struct Rendered {
    /// Interleaved.
    pub pcm: Vec<i16>,
    pub channels: u16,
    pub rate: u32,
    /// The loop in frames of the file.
    pub looped: Option<(usize, usize)>,
}

/// The sequence as one piece of audio: the streams one after the other (or together) at
/// their times, sample-exact, `gain` giving each attenuation's factor.
pub fn render(
    img: &Image,
    t: &Timeline,
    dac: u32,
    gain: &dyn Fn(u8) -> f64,
) -> Result<Rendered, String> {
    let ch = t.plays.iter().map(|p| p.stream.channels).max().unwrap_or(1);
    // The streams' own rate when they share it.
    let first = t.plays.first().map_or(1, |p| p.stream.divisor);
    let div = if t.plays.iter().all(|p| p.stream.divisor == first) {
        u64::from(first)
    } else {
        1
    };
    let frames = t.end.div_ceil(div) as usize;
    let c = usize::from(ch);
    let mut mix = vec![0f32; frames * c];
    let mut decoded: Option<(u64, Vec<i16>)> = None;
    for p in &t.plays {
        let s = &p.stream;
        if decoded.as_ref().is_none_or(|d| d.0 != s.off) {
            let pcm = s
                .decode(img)
                .ok_or_else(|| format!("stream at 0x{:x}: read error", s.off))?;
            decoded = Some((s.off, pcm));
        }
        let Some((_, pcm)) = &decoded else { continue };
        let g = gain(p.atten) as f32;
        let sc = usize::from(s.channels);
        // Output frames per stream frame: each sample held, as the game streams it.
        let hold = (u64::from(s.divisor) / div) as usize;
        let at = (p.at / div) as usize;
        let len = p.len.div_ceil(div) as usize;
        for k in 0..len.min(frames.saturating_sub(at)) {
            let f = k / hold.max(1);
            for x in 0..c {
                let Some(&v) = pcm.get(f * sc + x.min(sc - 1)) else {
                    break;
                };
                mix[(at + k) * c + x] += f32::from(v) * g;
            }
        }
    }
    Ok(Rendered {
        pcm: mix
            .into_iter()
            .map(|v| v.round().clamp(-32768.0, 32767.0) as i16)
            .collect(),
        channels: ch,
        rate: dac / div as u32,
        looped: t
            .looped
            .map(|(a, b)| ((a / div) as usize, (b / div) as usize)),
    })
}

// ------------------------------------------------------------------------------- tables

/// One record of the call table: its id is its index.
#[derive(Debug, Clone)]
pub struct Call {
    pub id: u32,
    /// The program's name for it (`tune_main_play`), empty without symbols.
    pub name: String,
    /// The scripts it picks one from.
    pub scripts: Vec<u32>,
    pub priority: u8,
    pub priority_decay: i16,
    pub flags: u8,
    pub history: u16,
}

const CALL_BYTES: usize = 20;

/// A call's script list: ids, 0 ends it. Empty when it starts with 0 (no sound); None when
/// it is not one.
fn script_list(elf: &Elf, mut a: u32, nscripts: u32) -> Option<Vec<u32>> {
    let mut out = Vec::new();
    loop {
        let v = elf.u32(a)?;
        if v == 0 {
            return Some(out);
        }
        if v >= nscripts || out.len() >= MAX_LIST {
            return None;
        }
        out.push(v);
        a = a.checked_add(4)?;
    }
}

fn call_at(elf: &Elf, id: u32, rec: &[u8], nscripts: u32) -> Option<Call> {
    let list = u32_at(rec, 8)?;
    let scripts = if list == 0 {
        Vec::new()
    } else {
        script_list(elf, list, nscripts).unwrap_or_default()
    };
    let name = elf.names.get(&list).map_or("", |s| {
        let s = s.strip_prefix(LIST_PREFIX).unwrap_or(s);
        s.strip_prefix("se_").unwrap_or(s)
    });
    Some(Call {
        id,
        name: name.to_owned(),
        scripts,
        priority_decay: u16_at(rec, 12)? as i16,
        history: u16_at(rec, 14)?,
        priority: *rec.get(16)?,
        flags: *rec.get(17)?,
    })
}

/// The call table by its shape: the longest run of 20-byte records of a writable segment
/// whose pointers lead to lists of script ids.
fn find_calls(elf: &Elf, nscripts: u32) -> Option<(u32, usize)> {
    let mut best: Option<(u32, usize)> = None;
    // Words of script lists read: a bound on what a hostile program costs.
    let mut budget = 32usize << 20;
    for s in elf.segs.iter().filter(|s| s.writable) {
        let Some(d) = elf.data.get(s.off..) else {
            continue;
        };
        let d = &d[..d.len().min(s.filesz as usize)];
        let good: Vec<bool> = (0..d.len() / 4)
            .map(|i| {
                let Some(r) = d.get(4 * i..4 * i + CALL_BYTES) else {
                    return false;
                };
                let w = |o| u32_at(r, o).unwrap_or(u32::MAX);
                let (hist, index, list) = (w(0), w(4), w(8));
                if list == 0
                    || list & 3 != 0
                    || r[17] > 3
                    || r[18] > 1
                    || r[19] != 0
                    || u16_at(r, 14).is_none_or(|h| h > 64)
                    || elf.off(list).is_none()
                    || !((hist == 0 && index == 0)
                        || (hist & 3 == 0 && index & 1 == 0 && elf.mapped(hist)))
                    || budget == 0
                {
                    return false;
                }
                match script_list(elf, list, nscripts) {
                    Some(l) => {
                        budget = budget.saturating_sub(l.len() + 1);
                        true
                    }
                    None => {
                        budget = budget.saturating_sub(16);
                        false
                    }
                }
            })
            .collect();
        for i in 0..good.len() {
            if !good[i] || (i >= 5 && good[i - 5]) {
                continue;
            }
            let n = good[i..].iter().step_by(5).take_while(|&&g| g).count();
            if n > best.map_or(0, |b| b.1) {
                best = Some((s.vaddr.wrapping_add(4 * i as u32), n));
            }
        }
    }
    best
}

/// Where the script table is.
struct ScriptTable {
    off: u64,
    scripts: u32,
    langs: usize,
    dac: Option<u32>,
    by_symbols: bool,
}

fn plausible_rate(r: u32) -> Option<u32> {
    (8000..=96_000).contains(&r).then_some(r)
}

fn table_by_symbols(elf: &Elf, img: &Image) -> Option<ScriptTable> {
    let value = |name: &str| -> Option<u64> {
        let (a, size) = elf.sym(name)?;
        if size >= 8 {
            elf.u64(a)
        } else {
            elf.u32(a).map(u64::from)
        }
    };
    let off = img.loc(value("hook_sound_script_table_flash_offset")?)?;
    let scripts = u32::try_from(value("hook_sound_script_table_entry_count")?).ok()?;
    let config = img.loc(value("hook_sound_config_flash_offset")?)?;
    let mut c = [0u8; 16];
    img.read(config, &mut c)?;
    let langs = usize::from(c[15]);
    let bytes = u64::from(scripts).checked_mul(8 * langs as u64)?;
    ((1..=MAX_SCRIPTS).contains(&scripts)
        && (1..=MAX_LANGS).contains(&langs)
        && off.checked_add(bytes)? <= img.len())
    .then(|| ScriptTable {
        off,
        scripts,
        langs,
        dac: u32_at(&c, 8).and_then(plausible_rate),
        by_symbols: true,
    })
}

/// The script table by its shape: the longest run of locations that each lead to a script,
/// in the first part of the image. The sound configuration is the record that starts with
/// its own offset and holds a sample rate.
fn table_by_signature(img: &Image, ops: &[(Op, usize)]) -> Option<ScriptTable> {
    const PIECE: usize = 1 << 20;
    let header = ops.iter().position(|o| o.0 == Op::Header)? as u8;
    let mut known: HashMap<u64, bool> = HashMap::new();
    // Scripts tried: a bound on what a hostile image costs.
    let mut budget = 1usize << 20;
    let mut best = (0u64, 0u64);
    let mut run = (0u64, 0u64);
    let mut config = None;
    let end = img.len().min(SEARCH) & !7;
    let mut at = 0u64;
    while at < end {
        let piece = img.some(at, PIECE.min((end - at) as usize))?;
        for (k, w) in piece.as_chunks::<8>().0.iter().enumerate() {
            let o = at + 8 * k as u64;
            let p = u64_at(w, 0)?;
            if p == o && o > 0 && config.is_none() {
                let mut c = [0u8; 16];
                if img.read(o, &mut c).is_some() {
                    config = u32_at(&c, 8)
                        .and_then(plausible_rate)
                        .filter(|r| [22_050, 24_000, 32_000, 44_100, 48_000].contains(r))
                        .map(|r| (r, usize::from(c[15])));
                }
            }
            let ok = p != 0
                && img.loc(p).is_some_and(|a| {
                    *known.entry(a).or_insert_with(|| {
                        let mut h = [0u8; 3];
                        budget > 0
                            && img.read(a, &mut h).is_some()
                            && h[0] == header
                            && h[2] <= 8
                            && {
                                budget -= 1;
                                parse_script(img, a, ops).is_some()
                            }
                    })
                });
            // Small values are valid offsets by the million in other tables: forget them.
            if known.len() > 1 << 20 {
                known.clear();
            }
            if !ok {
                run = (o + 8, 0);
                continue;
            }
            run.1 += 1;
            if run.1 > best.1 {
                best = run;
            }
        }
        at += piece.len() as u64;
    }
    let (off, n) = best;
    if n < 50 {
        return None;
    }
    let first = img.u64(off)?;
    let mut langs = 1;
    while langs < MAX_LANGS && img.u64(off + 8 * langs as u64) == Some(first) {
        langs += 1;
    }
    // The configuration says how many, when one was found.
    let langs = config
        .map(|c| c.1)
        .filter(|l| (1..=MAX_LANGS).contains(l) && n.is_multiple_of(*l as u64))
        .unwrap_or(langs);
    Some(ScriptTable {
        off,
        scripts: (n / langs as u64).min(u64::from(MAX_SCRIPTS)) as u32,
        langs,
        dac: config.map(|c| c.0),
        by_symbols: false,
    })
}

// ------------------------------------------------------------------------------- catalog

/// Who plays an item: a script, in a language.
pub type Owner = (u32, u8);

/// A sound: one stream played once, at one attenuation.
#[derive(Debug, Clone)]
pub struct Sound {
    pub stream: Stream,
    pub atten: u8,
    pub owners: Vec<Owner>,
}

/// A sequence: an intro and its loop, a loop, streams one after the other.
#[derive(Debug, Clone)]
pub struct Sequence {
    pub timeline: Timeline,
    pub owners: Vec<Owner>,
}

/// Everything read from a game.
pub struct Catalog {
    pub table: u64,
    pub scripts: u32,
    pub langs: usize,
    pub dac: u32,
    /// The DAC rate was read (else 44.1 kHz is assumed).
    pub dac_known: bool,
    pub by_symbols: bool,
    pub calls_by_symbols: bool,
    /// The opcode lengths come from the program's own table.
    pub ops_read: bool,
    /// Scripts whose languages differ (voice lines).
    pub localized: BTreeSet<u32>,
    /// Scripts that follow the music's fader, or play on the music's loop.
    pub music_scripts: BTreeSet<u32>,
    pub tracks: BTreeMap<u32, u8>,
    pub unreadable_scripts: usize,
    pub bad_streams: usize,
    pub silent_scripts: usize,
    pub streams: usize,
    pub adpcm_streams: usize,
    pub stream_secs: f64,
    pub sounds: Vec<Sound>,
    pub sequences: Vec<Sequence>,
    pub calls: Vec<Call>,
    pub calls_at: Option<u32>,
    pub volume: Option<Volume>,
    /// The game's attenuation table (65536 = full scale), by unit of 1/3 dB.
    attenuation: Option<Vec<u16>>,
}

/// The factory volume, read from the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Volume {
    /// The volume setting the program starts with, 0-63.
    pub setting: u8,
    /// The potentiometer's wiper for it, of [`POT_FULL`].
    pub wiper: u8,
}

/// Full scale of the MCP4631's wiper.
pub const POT_FULL: u32 = 128;

impl Volume {
    pub fn db(&self) -> f64 {
        20.0 * (f64::from(self.wiper) / f64::from(POT_FULL)).log10()
    }
}

fn factory_volume(elf: &Elf) -> Option<Volume> {
    let (a, _) = elf.sym("hook_sound_master_volume_default")?;
    let (t, size) = elf.sym("main_hdw_volume_table")?;
    let setting = elf.u8(a)?;
    if u32::from(setting) >= size.min(64) {
        return None;
    }
    let wiper = elf.u8(t.checked_add(u32::from(setting))?)?;
    (1..=POT_FULL as u8)
        .contains(&wiper)
        .then_some(Volume { setting, wiper })
}

impl Catalog {
    /// The factor of a script attenuation.
    pub fn gain(&self, atten: u8) -> f64 {
        match self
            .attenuation
            .as_ref()
            .and_then(|t| t.get(atten as usize))
        {
            // 65535 stands for 1.
            Some(&v) => f64::from(v) / 65_535.0,
            None => 10f64.powf(-f64::from(atten) / 60.0),
        }
    }

    /// The calls that pick each script.
    pub fn calls_of(&self) -> HashMap<u32, Vec<u32>> {
        let mut out: HashMap<u32, Vec<u32>> = HashMap::new();
        for c in &self.calls {
            for &s in &c.scripts {
                let v = out.entry(s).or_default();
                if v.last() != Some(&c.id) {
                    v.push(c.id);
                }
            }
        }
        out
    }
}

/// Reads a game's tables and scripts.
pub fn catalog(elf: &Elf, img: &Image) -> Result<Catalog, String> {
    let read_ops = op_table(elf);
    let ops_read = read_ops.is_some();
    let ops = read_ops.unwrap_or_else(|| GBUST_OPS.to_vec());
    let table = table_by_symbols(elf, img)
        .or_else(|| table_by_signature(img, &ops))
        .ok_or(if elf.sym("hook_sound_script_table_flash_offset").is_some() {
            "no SPIKE 1 sound script table found: the program names its sound tables, but their \
             values lead nowhere in image.bin, as on the later SPIKE 1 releases (Primus, Pabst \
             Blue Ribbon, Heavy Metal), whose sound data looks encrypted; this title's sounds \
             are not read"
        } else {
            "no SPIKE 1 sound script table found (no symbol for it in the program, and nothing \
             in image.bin that looks like one): another sound layout, or encrypted data; this \
             title's sounds cannot be read yet"
        })?;
    let dac = table.dac.unwrap_or(44_100);
    let mut locations = Vec::with_capacity(table.scripts as usize * table.langs);
    for i in 0..u64::from(table.scripts) * table.langs as u64 {
        locations.push(
            img.u64(table.off + 8 * i)
                .ok_or("script table: read error")?,
        );
    }
    let mut cat = Catalog {
        table: table.off,
        scripts: table.scripts,
        langs: table.langs,
        dac,
        dac_known: table.dac.is_some(),
        by_symbols: table.by_symbols,
        calls_by_symbols: false,
        ops_read,
        localized: BTreeSet::new(),
        music_scripts: BTreeSet::new(),
        tracks: BTreeMap::new(),
        unreadable_scripts: 0,
        bad_streams: 0,
        silent_scripts: 0,
        streams: 0,
        adpcm_streams: 0,
        stream_secs: 0.0,
        sounds: Vec::new(),
        sequences: Vec::new(),
        calls: Vec::new(),
        calls_at: None,
        volume: factory_volume(elf),
        attenuation: elf.sym("attenuation_table").and_then(|(a, _)| {
            let t: Option<Vec<u16>> = (0..256u32)
                .map(|i| u16_at(&elf.data, elf.off(a.checked_add(2 * i)?)?))
                .collect();
            t.filter(|t| t[0] > 65_000 && t.windows(2).all(|w| w[1] <= w[0]))
        }),
    };
    let mut scripts: HashMap<u64, Option<Script>> = HashMap::new();
    let mut streams: BTreeMap<u64, Stream> = BTreeMap::new();
    let mut sounds: HashMap<(u64, u8), usize> = HashMap::new();
    let mut sequences: HashMap<u64, usize> = HashMap::new();
    let mut rendered = 0u64;
    // Language by language, so that the first language's scripts come first.
    for lang in 0..table.langs {
        for id in 0..table.scripts {
            let k = id as usize * table.langs;
            let p = locations[k + lang];
            if lang > 0 {
                if p == locations[k] {
                    continue;
                }
                cat.localized.insert(id);
                if locations[k..k + lang].contains(&p) {
                    continue;
                }
            }
            let owner = (id, lang as u8);
            let Some(off) = img.loc(p) else {
                cat.unreadable_scripts += 1;
                continue;
            };
            let s = scripts
                .entry(off)
                .or_insert_with(|| Some(run_script(img, &parse_script(img, off, &ops)?, dac)));
            let Some(s) = s else {
                cat.unreadable_scripts += 1;
                continue;
            };
            cat.bad_streams += s.bad_streams;
            cat.tracks.entry(id).or_insert(s.tracks);
            for p in &s.timeline.plays {
                streams.insert(p.stream.off, p.stream);
            }
            if s.music && !s.timeline.plays.is_empty() {
                cat.music_scripts.insert(id);
            }
            if s.timeline.plays.is_empty() {
                cat.silent_scripts += 1;
            } else if let Some(p) = s.timeline.single() {
                let i = *sounds.entry((p.stream.off, p.atten)).or_insert_with(|| {
                    cat.sounds.push(Sound {
                        stream: p.stream,
                        atten: p.atten,
                        owners: Vec::new(),
                    });
                    cat.sounds.len() - 1
                });
                cat.sounds[i].owners.push(owner);
            } else if let Some(i) = sequences
                .get(&off)
                .copied()
                .or_else(|| cat.sequences.iter().position(|q| q.timeline == s.timeline))
            {
                cat.sequences[i].owners.push(owner);
            } else {
                // Sequences are rendered: a bound on all of them together.
                rendered += s.timeline.end;
                if rendered > 24 * 3600 * u64::from(dac) || cat.sequences.len() >= 8192 {
                    return Err("image.bin: the sound scripts describe more than 24 hours of music: not a SPIKE 1 sound layout".into());
                }
                sequences.insert(off, cat.sequences.len());
                cat.sequences.push(Sequence {
                    timeline: s.timeline.clone(),
                    owners: vec![owner],
                });
            }
        }
    }
    cat.streams = streams.len();
    cat.adpcm_streams = streams.values().filter(|s| s.adpcm).count();
    cat.stream_secs = streams.values().map(|s| s.secs(dac)).sum();
    if streams.is_empty() {
        return Err(format!(
            "{} sound scripts but none plays a stream that reads ({} unreadable scripts, {} \
             unreadable streams): another sound layout, or encrypted data",
            table.scripts, cat.unreadable_scripts, cat.bad_streams
        ));
    }
    // Streams do not share their samples: together they fit in the image.
    let total: u64 = streams.values().map(Stream::bytes).sum();
    if total > img.len() {
        return Err(format!(
            "the {} sound streams hold {total} bytes, more than image.bin ({}): not a SPIKE 1 \
             sound layout",
            streams.len(),
            img.len()
        ));
    }
    if looks_encrypted(img, &streams) {
        return Err(
            "the sound streams read as noise: encrypted or packed sound data, which rom2altsound \
             does not read"
                .into(),
        );
    }
    calls(elf, &mut cat);
    Ok(cat)
}

fn calls(elf: &Elf, cat: &mut Catalog) {
    let found = match elf.sym("sound_effect_table_data") {
        Some((a, size)) => {
            cat.calls_by_symbols = true;
            Some((a, size as usize / CALL_BYTES))
        }
        None => find_calls(elf, cat.scripts),
    };
    let Some((at, n)) = found else { return };
    cat.calls_at = Some(at);
    // All lists together: a bound on what a hostile program costs.
    let mut listed = 0;
    for i in 0..n.min(MAX_CALLS) {
        let Some(c) = at
            .checked_add((i * CALL_BYTES) as u32)
            .and_then(|a| elf.off(a))
            .and_then(|o| elf.data.get(o..o.checked_add(CALL_BYTES)?))
            .and_then(|r| call_at(elf, i as u32, r, cat.scripts))
        else {
            break;
        };
        listed += c.scripts.len();
        if listed > 1 << 20 {
            break;
        }
        cat.calls.push(c);
    }
}

/// Whether most streams are white noise at full level: what encrypted data looks like, and
/// no game's sounds.
fn looks_encrypted(img: &Image, streams: &BTreeMap<u64, Stream>) -> bool {
    const N: usize = 4096;
    let raw: Vec<&Stream> = streams
        .values()
        .filter(|s| !s.adpcm && s.frames as usize * usize::from(s.channels) >= N)
        .collect();
    let (mut tried, mut noise) = (0, 0);
    for s in raw.iter().step_by(raw.len().div_ceil(48).max(1)) {
        // From the middle: sounds start and end in silence.
        let skip = (s.bytes() / 2 - N as u64) & !3;
        let Some(b) = img.some(s.off + 8 + skip, 2 * N) else {
            continue;
        };
        let x: Vec<f64> = b
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| f64::from(i16::from_le_bytes(*c)))
            .collect();
        let ch = usize::from(s.channels);
        let e: f64 = x.iter().map(|v| v * v).sum();
        let r: f64 = x
            .iter()
            .zip(&x[ch.min(x.len())..])
            .map(|(a, b)| a * b)
            .sum();
        tried += 1;
        if (e / x.len().max(1) as f64).sqrt() > 15_000.0 && (r / e).abs() < 0.1 {
            noise += 1;
        }
    }
    tried >= 4 && noise * 2 > tried
}

/// The scripts no call picks.
pub fn uncalled(cat: &Catalog) -> usize {
    let used: HashSet<u32> = cat.calls.iter().flat_map(|c| c.scripts.clone()).collect();
    (1..cat.scripts).filter(|s| !used.contains(s)).count()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const OPS: [(&str, u32); 18] = [
        ("INVALID", 0),
        ("ASSIGNFADER", 2),
        ("ATTENUATION", 2),
        ("ENDLOOP", 0),
        ("GLOBALFADER", 2),
        ("HEADER", 6),
        ("JUMPMARKER", 0),
        ("LOOP", 1),
        ("MARKER", 4),
        ("MOVEFADER", 15),
        ("PLAY", 9),
        ("QUIET", 1),
        ("SETFADER", 2),
        ("SIGNAL", 4),
        ("TRACKS", 1),
        ("WAIT", 4),
        ("WAITFOR", 1),
        ("WAITSIGNAL", 8),
    ];

    fn code(name: &str, shift: usize) -> u8 {
        ((OPS.iter().position(|o| o.0 == name).unwrap() + shift) % OPS.len()) as u8
    }

    /// Samples that are no noise and differ from stream to stream.
    pub fn tone(n: usize, seed: usize) -> Vec<i16> {
        (0..n)
            .map(|i| ((i as f64 * (0.01 + seed as f64 * 0.001)).sin() * 9000.0) as i16)
            .collect()
    }

    /// A synthetic game: a program with the tables, and an image. `shift` renumbers the
    /// opcodes; `noise` makes every stream white noise.
    ///
    /// Scripts: 1 a mono sound at half the rate, 2 a stereo one, 3 ADPCM, 4 an intro and its
    /// loop, 5 a finite loop, 6 a quiet, 7 a voice in two languages, 8 to 69 plain sounds.
    pub fn synthetic(shift: usize, noise: bool) -> (Vec<u8>, Vec<u8>) {
        const SCRIPTS: usize = 70;
        let op = |n: &str| code(n, shift);
        let mut img = vec![0u8; 0xc0 + 16 * SCRIPTS];
        // The sound configuration: its own offset, the rate, the languages.
        let config = img.len();
        img.extend((config as u64).to_le_bytes());
        img.extend(44_100u32.to_le_bytes());
        img.extend([0, 0, 8, 2]);
        let mut x = 1u32;
        let mut stream = |img: &mut Vec<u8>, pcm: &[i16], ch: u16, div: u8, codec: u8| -> u64 {
            while !img.len().is_multiple_of(8) {
                img.push(0);
            }
            let at = img.len() as u64;
            img.extend((pcm.len() as u32 / u32::from(ch)).to_le_bytes());
            img.extend(ch.to_le_bytes());
            img.extend([div, codec]);
            if codec == 1 {
                img.extend(crate::sam::ima_encode(pcm));
            } else {
                for &s in pcm {
                    x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let v = if noise { (x >> 16) as i16 } else { s };
                    img.extend(v.to_le_bytes());
                }
            }
            at
        };
        let s1 = stream(&mut img, &tone(5000, 1), 1, 2, 0);
        let s2 = stream(&mut img, &tone(8000, 2), 2, 1, 0);
        let s3 = stream(&mut img, &tone(5000, 3), 1, 1, 1);
        let intro = stream(&mut img, &tone(6000, 4), 2, 1, 0);
        let body = stream(&mut img, &tone(10_000, 5), 2, 1, 0);
        let voice2 = stream(&mut img, &tone(4100, 6), 1, 1, 0);
        let rest: Vec<u64> = (7..SCRIPTS)
            .map(|k| stream(&mut img, &tone(4096 + k, k), 1, 1, 0))
            .collect();
        let play = |t: u8, s: u64| -> Vec<u8> {
            let mut v = vec![op("PLAY"), t];
            v.extend(s.to_le_bytes());
            v
        };
        let head = |tracks: u8| vec![op("HEADER"), tracks, 1, 0, 0, 0, 0];
        let cat = |p: &[&[u8]]| -> Vec<u8> { p.concat() };
        let single = |s: u64, att: u8| {
            cat(&[
                &head(0x1c),
                &[op("ATTENUATION"), 0, att],
                &play(0, s),
                &[op("WAITFOR"), 1, op("INVALID")],
            ])
        };
        let mut scripts: Vec<Vec<u8>> = vec![
            cat(&[&head(0), &[op("INVALID")]]),
            single(s1, 30),
            single(s2, 0),
            single(s3, 0),
            cat(&[
                &head(1),
                &[op("ASSIGNFADER"), 0, 0, op("ATTENUATION"), 0, 60],
                &play(0, intro),
                &[op("WAITFOR"), 1, op("LOOP"), 0],
                &play(0, body),
                &[op("WAITFOR"), 1, op("ENDLOOP"), op("INVALID")],
            ]),
            cat(&[
                &head(4),
                &[op("LOOP"), 3],
                &play(0, s2),
                &[op("WAIT"), 9, 0, 0, 0, op("ENDLOOP"), op("INVALID")],
            ]),
            cat(&[&head(1), &[op("QUIET"), 1, op("INVALID")]]),
        ];
        scripts.extend(rest.iter().map(|&s| single(s, 0)));
        let voice2 = {
            let b = single(voice2, 0);
            let at = img.len() as u64;
            img.extend(b);
            at
        };
        for (i, b) in scripts.iter().enumerate() {
            let at = img.len() as u64;
            img.extend(b);
            let second = if i == 7 { voice2 } else { at };
            img[0xc0 + 16 * i..][..8].copy_from_slice(&at.to_le_bytes());
            img[0xc0 + 16 * i + 8..][..8].copy_from_slice(&second.to_le_bytes());
        }

        // The program: one read-only and one writable segment.
        const RO: u32 = 0x8000;
        const RW: u32 = 0x4_0000;
        let mut ro = Vec::new();
        let mut rw = Vec::new();
        let mut syms: Vec<(String, u32, u32)> = Vec::new();
        let mut names = vec![0u32; OPS.len()];
        for (i, o) in OPS.iter().enumerate() {
            names[i] = RO + ro.len() as u32;
            ro.extend(format!("SSCR_OP_{}\0", o.0).into_bytes());
        }
        while !ro.len().is_multiple_of(4) {
            ro.push(0);
        }
        syms.push((
            "_ZL21main_hdw_volume_table".into(),
            RO + ro.len() as u32,
            64,
        ));
        ro.extend((0..64u8).map(|v| v * 2));
        syms.push(("_ZL13sscr_op_table".into(), RW, 216));
        for i in 0..OPS.len() {
            let k = (i + OPS.len() - shift) % OPS.len();
            rw.extend(names[k].to_le_bytes());
            // The handler (no string there).
            rw.extend(0x1_0000u32.to_le_bytes());
            rw.extend(OPS[k].1.to_le_bytes());
        }
        for (name, v) in [
            ("hook_sound_script_table_flash_offset", 0xc0u64),
            ("hook_sound_script_table_entry_count", SCRIPTS as u64),
            ("hook_sound_config_flash_offset", config as u64),
            ("hook_sound_master_volume_default", 16),
        ] {
            let size = if name.ends_with("count") {
                4
            } else if name.ends_with("default") {
                1
            } else {
                8
            };
            syms.push((name.into(), RW + rw.len() as u32, size));
            rw.extend(v.to_le_bytes());
        }
        // Calls: 0 nothing, 1 "test", 2 "tune" , 3 a voice of three, then one a script.
        let lists: Vec<(String, Vec<u32>)> = [
            ("se_invalid", vec![]),
            ("se_test", vec![1]),
            ("se_tune_main", vec![4]),
            ("se_vo_hello", vec![7, 8, 9]),
            ("se_quiet", vec![6]),
        ]
        .into_iter()
        .map(|(n, l)| (n.to_owned(), l))
        .chain((10..SCRIPTS as u32).map(|s| (format!("se_fx_{s}"), vec![s])))
        .collect();
        let mut at = Vec::new();
        for (n, l) in &lists {
            at.push(RW + rw.len() as u32);
            syms.push((format!("ssi_list_{n}"), RW + rw.len() as u32, 0));
            for v in l.iter().chain([&0]) {
                rw.extend(v.to_le_bytes());
            }
        }
        let calls = RW + rw.len() as u32;
        syms.push((
            "sound_effect_table_data".into(),
            calls,
            20 * lists.len() as u32,
        ));
        for (i, a) in at.iter().enumerate() {
            rw.extend([0; 8]);
            rw.extend(a.to_le_bytes());
            rw.extend([0, 0, 0, 0, i as u8, 1, 0, 0]);
        }
        rw.extend(u32::MAX.to_le_bytes());
        let mut strtab = vec![0u8];
        let mut symtab = vec![0u8; 16];
        for (n, v, s) in &syms {
            symtab.extend((strtab.len() as u32).to_le_bytes());
            symtab.extend(v.to_le_bytes());
            symtab.extend(s.to_le_bytes());
            symtab.extend([0x11, 0, 1, 0]);
            strtab.extend(n.as_bytes());
            strtab.push(0);
        }
        let mut b = Vec::new();
        let words = |v: &[u32]| -> Vec<u8> { v.iter().flat_map(|w| w.to_le_bytes()).collect() };
        b.extend(b"\x7fELF\x01\x01\x01\0\0\0\0\0\0\0\0\0\x02\0\x28\0");
        let (n_ro, n_rw) = (ro.len() as u32, rw.len() as u32);
        let o_ro = 52 + 64;
        let o_sym = o_ro + n_ro + n_rw;
        let o_str = o_sym + symtab.len() as u32;
        let o_sh = o_str + strtab.len() as u32;
        b.extend(words(&[1, 0x8000, 52, o_sh, 0]));
        b.extend([52, 0, 32, 0, 2, 0, 40, 0, 3, 0, 0, 0]);
        b.extend(words(&[1, o_ro, RO, RO, n_ro, n_ro, 5, 4]));
        b.extend(words(&[1, o_ro + n_ro, RW, RW, n_rw, n_rw + 4096, 6, 4]));
        b.extend(&ro);
        b.extend(&rw);
        b.extend(&symtab);
        b.extend(&strtab);
        b.extend(words(&[0; 10]));
        b.extend(words(&[
            0,
            2,
            0,
            0,
            o_sym,
            symtab.len() as u32,
            2,
            0,
            4,
            16,
        ]));
        b.extend(words(&[0, 3, 0, 0, o_str, strtab.len() as u32, 0, 0, 1, 0]));
        (b, img)
    }

    fn read(shift: usize, strip: bool) -> (Catalog, Image) {
        let (p, i) = synthetic(shift, false);
        let mut elf = Elf::new(p).unwrap();
        if strip {
            elf.strip();
        }
        let img = Image::mem(i);
        (catalog(&elf, &img).unwrap(), img)
    }

    #[test]
    fn sets_come_from_the_driver() {
        let s = spike1_set("gbust_117").unwrap();
        assert_eq!((s.program, s.program_crc), ("game", 0x19ae_c4a4));
        assert_eq!(s.image, Some((0x2679_6bf5, 0x462d_cb94)));
        let elg = spike1_set("tfcp_1018").unwrap();
        assert_eq!((elg.program, elg.image), ("gamer", None));
        assert!(spike1_set("avscp_103").unwrap().image.is_none());
        assert!(spike1_set("acd_168h").is_none());
        // Every other set has both.
        assert_eq!(SPIKE1_SETS.iter().filter(|s| s.5 == 0).count(), 2);
    }

    #[test]
    fn tables_by_symbols_and_by_shape_give_the_same_sounds() {
        for shift in [0, 5] {
            let (a, img) = read(shift, false);
            let (b, _) = read(shift, true);
            assert!(a.by_symbols && a.calls_by_symbols && a.ops_read && a.dac_known);
            assert!(!b.by_symbols && !b.calls_by_symbols && b.ops_read && b.dac_known);
            for c in [&a, &b] {
                assert_eq!((c.scripts, c.langs, c.dac), (70, 2, 44_100));
                assert_eq!(c.streams, 69);
                assert_eq!(c.adpcm_streams, 1);
                // Alone: 1 2 3, 7 in two languages, 8 to 69.
                assert_eq!((c.sounds.len(), c.sequences.len()), (3 + 2 + 62, 2));
                assert_eq!(c.localized.iter().copied().collect::<Vec<_>>(), [7]);
                assert_eq!(c.music_scripts.iter().copied().collect::<Vec<_>>(), [4]);
                assert_eq!(c.silent_scripts, 2);
                assert_eq!(c.calls.len(), 65);
                assert_eq!(c.calls[3].scripts, [7, 8, 9]);
                assert_eq!((c.calls[4].id, c.calls[4].priority), (4, 4));
            }
            assert_eq!(a.calls[2].name, "tune_main");
            assert_eq!(b.calls[2].name, "");
            assert_eq!(
                a.volume,
                Some(Volume {
                    setting: 16,
                    wiper: 32
                })
            );
            assert_eq!(b.volume, None);
            assert!((a.gain(60) - 0.1).abs() < 1e-9);
            let s = &a.sounds[0];
            assert_eq!((s.atten, s.stream.rate(a.dac)), (30, 22_050));
            assert_eq!(s.stream.decode(&img).unwrap(), tone(5000, 1));
            assert_eq!(a.sounds[1].stream.decode(&img).unwrap(), tone(8000, 2));
            let adpcm = a.sounds[2].stream.decode(&img).unwrap();
            let want = tone(5000, 3);
            assert!(adpcm.iter().zip(&want).all(|(x, y)| (x - y).abs() < 900));
        }
    }

    #[test]
    fn sequences_are_rendered_sample_exact() {
        let (c, img) = read(0, false);
        let song = &c.sequences[0].timeline;
        assert_eq!(song.looped, Some((3000, 8000)));
        let r = render(&img, song, c.dac, &|_| 1.0).unwrap();
        assert_eq!(
            (r.channels, r.rate, r.looped),
            (2, 44_100, Some((3000, 8000)))
        );
        assert_eq!(r.pcm, [tone(6000, 4), tone(10_000, 5)].concat());
        // Three passes of a 4000-frame sound, each cut 9 ticks (100 frames) on.
        let t = &c.sequences[1].timeline;
        assert_eq!(t.plays.len(), 3);
        assert_eq!(
            t.plays.iter().map(|p| p.at).collect::<Vec<_>>(),
            [0, 100, 200]
        );
        assert_eq!(t.end, 200 + 4000);
        let r = render(&img, t, c.dac, &|_| 0.5).unwrap();
        assert_eq!(r.pcm.len(), 8400);
        assert_eq!(r.pcm[2], (f32::from(tone(8000, 2)[2]) * 0.5).round() as i16);
    }

    #[test]
    fn noise_is_refused_as_encrypted() {
        let (p, i) = synthetic(0, true);
        let e = catalog(&Elf::new(p).unwrap(), &Image::mem(i))
            .err()
            .unwrap();
        assert!(e.contains("encrypted"), "{e}");
    }

    #[test]
    fn locations_have_banks() {
        let img = Image::mem(vec![0; (BANK + 16) as usize]);
        assert_eq!(img.loc((1 << 56) + 8), Some(BANK + 8));
        assert_eq!(img.loc((2 << 56) + 8), None);
        assert_eq!(img.loc(u64::MAX), None);
    }

    #[test]
    fn other_machines_are_not_games() {
        assert!(Elf::new(Vec::new()).is_err());
        let (mut p, _) = synthetic(0, false);
        p[18] = 62; // x86-64
        assert!(Elf::new(p).is_err());
    }

    /// A whole read, as the extraction does it: no panic, whatever the bytes.
    fn swallow(p: &[u8], i: &[u8], strip: bool) {
        let Ok(mut elf) = Elf::new(p.to_vec()) else {
            return;
        };
        if strip {
            elf.strip();
        }
        let img = Image::mem(i.to_vec());
        let Ok(c) = catalog(&elf, &img) else { return };
        for s in c.sounds.iter().take(4) {
            let _ = s.stream.decode(&img);
        }
        for q in c.sequences.iter().take(4) {
            let _ = render(&img, &q.timeline, c.dac, &|a| c.gain(a));
        }
    }

    #[test]
    fn cut_files_never_panic() {
        let (p, i) = synthetic(0, false);
        for n in (0..p.len()).step_by(37) {
            swallow(&p[..n], &i, false);
        }
        for n in (0..i.len().min(0x1000))
            .step_by(61)
            .chain((0..i.len()).step_by(9973))
        {
            swallow(&p, &i[..n], false);
        }
    }

    #[test]
    fn damaged_files_never_panic() {
        let (p, i) = synthetic(0, false);
        let mut x = 0x1234_5678u32;
        let mut rnd = || {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x as usize
        };
        for round in 0..400 {
            let (mut p, mut i) = (p.clone(), i.clone());
            let tail = i.len() - 4096;
            for _ in 0..1 + rnd() % 24 {
                let v = [0, 1, 0x7f, 0x80, 0xff, rnd() as u8][rnd() % 6];
                if round % 2 == 0 {
                    let k = rnd() % p.len();
                    p[k] = v;
                } else {
                    // Tables and scripts, at both ends of the image.
                    let k = if rnd() & 1 == 0 {
                        rnd() % 0x800
                    } else {
                        tail + rnd() % 4096
                    };
                    i[k] = v;
                }
            }
            swallow(&p, &i, round % 8 == 0);
        }
    }
}
