//! Stern SPIKE 1 games: the static extraction (`spike1`), written as the SAM packs are
//! (WAV files, manifest.json, the AltSound files).
//!
//! - Files: every distinct stream a script plays once, at its own rate and channels
//!   (`s0123-<rom>.wav`, after the first script that plays it; `s0123-l2-<rom>.wav` for a
//!   language of its own), and every script that plays a loop or several streams as one
//!   continuous file, with a `smpl` loop when the script loops.
//! - Volume: the script's attenuation (1/3 dB units, the game's own table) and the factory
//!   volume potentiometer (its wiper as the program sets it for its default volume setting,
//!   the factor PinMAME applies), full scale with `--volume reference` or without it. The
//!   game's tone stage is a user setting and is not applied.
//! - AltSound: rows keyed by the 16-bit call id, one row per script the call picks from. No
//!   PinMAME reports the calls yet.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use serde_json::{Value, json};

use crate::altsound::{self, Kind, Row};
use crate::romcheck::{Member, Origin};
use crate::sampack::{Measured, SamLoop, measure, round1, round3, scaled, sound_file};
use crate::spike1::{self, Catalog, Elf, Image, Owner};
use crate::zipread::{self, Crc32};
use crate::{Cli, Job, loudness};

/// The board line of the manifest (the other readers of manifests look at its start).
pub const BOARD: &str = "SPIKE 1 (software mixer, I2S DAC, MCP4631 volume)";

/// The program and the image the format was checked on (gbust_117).
const PROVEN: (u32, u32) = (0x19ae_c4a4, 0x2679_6bf5);

const PROOF: &str = "gbust_117 (Ghostbusters Pro 1.17.0): the game run in PinMAME, calls forced, its DAC output against the decoded streams with the script attenuation and the game's tone stage: 16 sounds and songs; 15 at the level of the pack (gain 0.993 to 1.000), correlation above 0.9999, residual 2.2 LSB of the DAC at most; the other one (script 0x0133) the same but played 1.7 dB lower by the game, not explained (a fader?)";

// ------------------------------------------------------------------------------- files

/// Where a file of the set was found.
#[derive(Clone)]
enum Place {
    File(PathBuf),
    Zip(PathBuf, Box<zipread::Entry>),
}

impl Place {
    fn describe(&self) -> String {
        match self {
            Place::File(p) => p.display().to_string(),
            Place::Zip(p, e) => format!("{} ({})", p.display(), e.name),
        }
    }
}

/// A file of a zip or a folder by its name.
fn place_in(p: &Path, name: &str) -> Option<Place> {
    if p.is_dir() {
        let f = p.join(name);
        return f.is_file().then_some(Place::File(f));
    }
    let base = |n: &str| {
        n.rsplit(['/', '\\'])
            .next()
            .is_some_and(|b| b.eq_ignore_ascii_case(name))
    };
    zipread::list(p)
        .ok()?
        .into_iter()
        .find(|e| base(&e.name))
        .map(|e| Place::Zip(p.to_owned(), Box::new(e)))
}

/// A folder that holds a SPIKE 1 game (its program and its image), as PinMAME also takes a
/// set: `roms/<set>/`.
pub fn is_game_folder(p: &Path) -> bool {
    p.join("image.bin").is_file() && p.join("game").is_file()
}

/// The zips and the folders the set's files are looked for in: the set's, then its parent's
/// (a clone's zip may hold its own files only).
fn containers(job: &Job) -> Vec<PathBuf> {
    let mut names = vec![job.rom.clone()];
    if spike1::spike1_set(&job.rom).is_some()
        && let Some(p) = crate::drivers::load()
            .iter()
            .find(|d| d.name == job.rom)
            .and_then(|d| d.parent.clone())
    {
        names.push(p);
    }
    names
        .iter()
        .flat_map(|n| [job.roms.join(format!("{n}.zip")), job.roms.join(n)])
        .filter(|p| p.exists())
        .collect()
}

/// Whether a ROM is a SPIKE 1 game: a set of PinMAME's driver, or a zip or folder that holds
/// an ARM program `game` and an `image.bin`.
pub fn is_spike1(job: &Job) -> bool {
    if spike1::spike1_set(&job.rom).is_some() {
        return true;
    }
    let pair = |c: &PathBuf| {
        place_in(c, "image.bin").is_some()
            && place_in(c, "game").is_some_and(|g| starts_as_program(&g))
    };
    containers(job).iter().any(pair)
}

fn starts_as_program(p: &Place) -> bool {
    let mut head = Vec::new();
    match p {
        Place::File(f) => {
            let mut b = [0u8; 20];
            if File::open(f).and_then(|mut f| f.read_exact(&mut b)).is_ok() {
                head.extend_from_slice(&b);
            }
        }
        Place::Zip(z, e) => {
            // Stopped after the first piece.
            let _ = zipread::stream(z, e, &mut |d| {
                head.extend_from_slice(d);
                Err(String::new())
            });
        }
    }
    spike1::is_arm_elf(&head)
}

/// A file of the set read whole, up to `max` bytes, and its CRC32.
fn read_small(p: &Place, max: u64) -> Result<(Vec<u8>, u32), String> {
    let mut out = Vec::new();
    let size = match p {
        Place::File(f) => std::fs::metadata(f)
            .map_err(|e| format!("{}: {e}", f.display()))?
            .len(),
        Place::Zip(_, e) => e.size,
    };
    if size > max {
        return Err(format!(
            "{}: {size} bytes, not a game program",
            p.describe()
        ));
    }
    match p {
        Place::File(f) => {
            File::open(f)
                .and_then(|f| f.take(max).read_to_end(&mut out))
                .map_err(|e| format!("{}: {e}", f.display()))?;
        }
        Place::Zip(z, e) => zipread::stream(z, e, &mut |d| {
            out.extend_from_slice(d);
            Ok(())
        })?,
    }
    let crc = zipread::crc32(&out);
    Ok((out, crc))
}

/// `image.bin` opened for reading at any position, its CRC32, and how it is read.
struct Opened {
    image: Image,
    crc32: u32,
    /// "file", "stored zip member", "deflated zip member (temporary copy)".
    access: &'static str,
}

fn open_image(p: &Place, tmp: &Path) -> Result<Opened, String> {
    match p {
        Place::File(f) => {
            let err = |e: std::io::Error| format!("{}: {e}", f.display());
            let mut file = File::open(f).map_err(err)?;
            let len = file.metadata().map_err(err)?.len();
            let mut crc = Crc32::default();
            let mut buf = vec![0u8; 1 << 20];
            loop {
                let n = file.read(&mut buf).map_err(err)?;
                if n == 0 {
                    break;
                }
                crc.update(&buf[..n]);
            }
            Ok(Opened {
                image: Image::new(file, 0, len),
                crc32: crc.value(),
                access: "file",
            })
        }
        Place::Zip(z, e) if e.method == 0 => {
            let file = File::open(z).map_err(|x| format!("{}: {x}", z.display()))?;
            let base = zipread::data_offset(z, e)?;
            // The CRC32 check, in pieces.
            zipread::stream(z, e, &mut |_| Ok(()))?;
            Ok(Opened {
                image: Image::new(file, base, e.size),
                crc32: e.crc32,
                access: "stored zip member",
            })
        }
        Place::Zip(z, e) => {
            if e.size > 4 << 30 {
                return Err(format!("{}: too large", p.describe()));
            }
            std::fs::create_dir_all(tmp).map_err(|x| format!("{}: {x}", tmp.display()))?;
            need_space(
                tmp,
                e.size,
                "to inflate image.bin (a zip that stores its files uncompressed, or a folder, needs none)",
            )?;
            let mut f = temporary(tmp)?;
            zipread::stream(z, e, &mut |d| {
                f.write_all(d)
                    .map_err(|x| format!("{}: {x}", tmp.display()))
            })?;
            f.seek(SeekFrom::Start(0))
                .map_err(|x| format!("{}: {x}", tmp.display()))?;
            Ok(Opened {
                image: Image::new(f, 0, e.size),
                crc32: e.crc32,
                access: "deflated zip member (temporary copy)",
            })
        }
    }
}

/// A file with no name left on the disk (Unix) or deleted by the system when closed
/// (Windows): nothing stays behind, whatever happens to the process.
fn temporary(dir: &Path) -> Result<File, String> {
    let path = dir.join(format!("image-{}.tmp", std::process::id()));
    let mut o = std::fs::OpenOptions::new();
    o.read(true).write(true).create_new(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_DELETE_ON_CLOSE: u32 = 0x0400_0000;
        o.custom_flags(FILE_FLAG_DELETE_ON_CLOSE);
    }
    let _ = std::fs::remove_file(&path);
    let f = o
        .open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    #[cfg(unix)]
    std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(f)
}

/// Free bytes for this user on the disk of `p`; None when the system does not say.
#[cfg(unix)]
fn free_space(p: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(p.as_os_str().as_bytes()).ok()?;
    // SAFETY: plain data, filled by the call; `c` is a C string.
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(c.as_ptr(), &mut s) } != 0 {
        return None;
    }
    // The fields' widths differ by system (u32 on macOS).
    #[allow(clippy::unnecessary_cast, clippy::useless_conversion)]
    Some((s.f_bavail as u64).saturating_mul(s.f_frsize as u64))
}

#[cfg(windows)]
fn free_space(p: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(
            dir: *const u16,
            available: *mut u64,
            total: *mut u64,
            free: *mut u64,
        ) -> i32;
    }
    let w: Vec<u16> = p.as_os_str().encode_wide().chain([0]).collect();
    let mut n = 0u64;
    // SAFETY: `w` is a zero-terminated path; null is allowed for the unused results.
    let r = unsafe {
        GetDiskFreeSpaceExW(
            w.as_ptr(),
            &mut n,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    (r != 0).then_some(n)
}

/// An error when the disk of `dir` has not `bytes` free, and some left.
fn need_space(dir: &Path, bytes: u64, why: &str) -> Result<(), String> {
    const MARGIN: u64 = 256 << 20;
    match free_space(dir) {
        Some(free) if free < bytes.saturating_add(MARGIN) => Err(format!(
            "{}: {} MB free, {} MB needed {why}",
            dir.display(),
            free >> 20,
            (bytes + MARGIN) >> 20
        )),
        _ => Ok(()),
    }
}

// ------------------------------------------------------------------------------- items

/// What one written item became.
struct Written {
    rate: u32,
    channels: u16,
    m: Measured,
    loop_info: Option<SamLoop>,
}

/// Work item: a stream played once or a sequence (index in the catalog).
#[derive(Clone, Copy)]
enum Item {
    Sound(usize),
    Sequence(usize),
}

impl Item {
    fn owners<'a>(&self, cat: &'a Catalog) -> &'a [Owner] {
        match *self {
            Item::Sound(k) => &cat.sounds[k].owners,
            Item::Sequence(k) => &cat.sequences[k].owners,
        }
    }
}

fn write(out: &Path, file: &str, pcm: &[i16], ch: u16, rate: u32) -> Result<(), String> {
    crate::extract::write_wav(&out.join(file), pcm, ch, rate)
        .map_err(|e| format!("{}: {e}", out.join(file).display()))
}

/// The files of a loop's intro and body: its extended version's cycles, when it has an intro
/// of its own.
fn has_own_intro(start: usize, rate: u32) -> bool {
    start as f64 >= altsound::OWN_INTRO_MIN_SECS * f64::from(rate)
}

fn extended_total(secs: f64, rate: u32) -> usize {
    (secs * f64::from(rate)).round() as usize
}

struct Job1<'a> {
    cat: &'a Catalog,
    img: &'a Image,
    out: &'a Path,
    intro_loop_secs: f64,
    /// The volume potentiometer's factor (1: full scale).
    volume: f64,
}

impl Job1<'_> {
    fn sound(&self, k: usize, file: &str) -> Result<Written, String> {
        let s = &self.cat.sounds[k];
        let pcm = s
            .stream
            .decode(self.img)
            .ok_or_else(|| format!("stream at 0x{:x}: read error", s.stream.off))?;
        let pcm = scaled(pcm, self.cat.gain(s.atten) * self.volume);
        let (ch, rate) = (s.stream.channels, s.stream.rate(self.cat.dac));
        write(self.out, file, &pcm, ch, rate)?;
        Ok(Written {
            rate,
            channels: ch,
            m: measure(&pcm, usize::from(ch), rate),
            loop_info: None,
        })
    }

    fn sequence(&self, k: usize, file: &str) -> Result<Written, String> {
        let t = &self.cat.sequences[k].timeline;
        let gain = |a: u8| self.cat.gain(a) * self.volume;
        let r = spike1::render(self.img, t, self.cat.dac, &gain)?;
        let (pcm, ch, rate) = (r.pcm, r.channels, r.rate);
        let c = usize::from(ch);
        write(self.out, file, &pcm, ch, rate)?;
        let smpl = |name: &str, start: usize, end: usize| {
            let p = self.out.join(name);
            altsound::write_smpl(&p, start as u32, (end - 1) as u32)
                .map_err(|e| format!("{}: {e}", p.display()))
        };
        let mut loop_info = None;
        if let Some((start, end)) = r.looped.filter(|(a, b)| *b > a + 1 && b * c <= pcm.len()) {
            smpl(file, start, end)?;
            let period = end - start;
            let mut l = SamLoop {
                intro_samples: start,
                period_samples: period,
                repeats_from_samples: start,
                period_secs: round3(period as f64 / f64::from(rate)),
                cycles: 1,
                method: "spike1-script",
                confidence: 1.0,
                loop_file: None,
                extended_file: None,
                extended_cycles: None,
            };
            if has_own_intro(start, rate) {
                let body = &pcm[start * c..end * c];
                let name = match file.strip_suffix(".wav") {
                    Some(s) => format!("{s}-loop.wav"),
                    None => format!("{file}-loop.wav"),
                };
                write(self.out, &name, body, ch, rate)?;
                l.loop_file = Some(name);
                if self.intro_loop_secs > 0.0 {
                    let total = extended_total(self.intro_loop_secs, rate);
                    let cycles = altsound::extended_cycles(start, period, total);
                    let mut x = Vec::with_capacity((start + cycles * period) * c);
                    x.extend_from_slice(&pcm[..end * c]);
                    for _ in 1..cycles {
                        x.extend_from_slice(body);
                    }
                    let name = altsound::extended_name(file);
                    write(self.out, &name, &x, ch, rate)?;
                    drop(x);
                    smpl(&name, start, end)?;
                    l.extended_file = Some(name);
                    l.extended_cycles = Some(cycles);
                }
            }
            loop_info = Some(l);
        }
        Ok(Written {
            rate,
            channels: ch,
            m: measure(&pcm, c, rate),
            loop_info,
        })
    }

    /// Writes every file, a few at a time; results in item order.
    fn write_all(&self, items: &[(Item, String)]) -> Result<Vec<Written>, String> {
        let next = AtomicUsize::new(0);
        let results: Mutex<Vec<(usize, Result<Written, String>)>> = Mutex::new(Vec::new());
        // The longest sounds take a few hundred MB each while they are measured.
        let workers = std::thread::available_parallelism()
            .map_or(2, |n| n.get())
            .clamp(1, 4);
        std::thread::scope(|s| {
            for _ in 0..workers {
                s.spawn(|| {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some((item, file)) = items.get(i) else {
                            break;
                        };
                        let r = match *item {
                            Item::Sound(k) => self.sound(k, file),
                            Item::Sequence(k) => self.sequence(k, file),
                        };
                        if r.is_err() {
                            // A full disk: no use going on.
                            next.store(items.len(), Ordering::Relaxed);
                        }
                        results.lock().unwrap().push((i, r));
                    }
                });
            }
        });
        let mut r = results.into_inner().unwrap();
        r.sort_by_key(|x| x.0);
        r.into_iter().map(|x| x.1).collect()
    }
}

/// The bytes the files will take.
fn pack_bytes(cat: &Catalog, intro_loop_secs: f64) -> u64 {
    let mut n: u64 = cat
        .sounds
        .iter()
        .map(|s| 2 * u64::from(s.stream.frames) * u64::from(s.stream.channels) + 44)
        .sum();
    for q in &cat.sequences {
        let t = &q.timeline;
        let frame = 2 * t
            .plays
            .iter()
            .map(|p| u64::from(p.stream.channels))
            .max()
            .unwrap_or(1);
        n += t.end * frame + 112;
        if let Some((a, b)) = t.looped
            && has_own_intro(a as usize, cat.dac)
        {
            n += (b - a) * frame;
            if intro_loop_secs > 0.0 {
                let total = extended_total(intro_loop_secs, cat.dac);
                let cycles = altsound::extended_cycles(a as usize, (b - a) as usize, total);
                n += (a + cycles as u64 * (b - a)) * frame;
            }
        }
    }
    n
}

// ------------------------------------------------------------------------------- run

/// What the manifest says of the game's files.
struct Source {
    set: Option<spike1::Set>,
    program: Place,
    program_bytes: usize,
    program_crc: u32,
    image: Place,
    image_crc: u32,
    access: &'static str,
}

fn load(job: &Job, tmp: &Path) -> Result<(Elf, Image, Source), String> {
    let set = spike1::spike1_set(&job.rom);
    if set.is_some_and(|s| s.image.is_none()) {
        return Err(format!(
            "{}: one of Stern's two ELG titles (Transformers The Pin, Avengers The Pin), before SPIKE 1 proper: no image.bin, its sounds are the plain WAV files of the set itself, and which call plays which is in the program, not read yet. Nothing to decode: take the WAV files from the set",
            job.rom
        ));
    }
    let name = set.map_or("game", |s| s.program);
    let dirs = containers(job);
    let find = |name: &str, size: Option<u64>| {
        let found: Vec<Place> = dirs.iter().filter_map(|c| place_in(c, name)).collect();
        // A clone's own file first; a parent's of another size is not the clone's.
        let fits = |p: &Place| {
            size.is_none_or(|n| match p {
                Place::File(f) => std::fs::metadata(f).is_ok_and(|m| m.len() == n),
                Place::Zip(_, e) => e.size == n,
            })
        };
        found
            .iter()
            .find(|p| fits(p))
            .or(found.first())
            .cloned()
            .ok_or_else(|| {
                format!(
                    "{}: {name} not found in {} (a SPIKE 1 game's sounds are read from its `{}` and `image.bin`; the node boards' files are not needed)",
                    job.rom,
                    dirs.iter()
                        .map(|d| d.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", "),
                    set.map_or("game", |s| s.program),
                )
            })
    };
    let program = find(name, None)?;
    let image = find("image.bin", set.and_then(|s| s.image).map(|i| i.1))?;
    let (bytes, program_crc) = read_small(&program, spike1::MAX_PROGRAM)?;
    let program_bytes = bytes.len();
    let elf = Elf::new(bytes).map_err(|e| format!("{}: {e}", program.describe()))?;
    let o = open_image(&image, tmp)?;
    let source = Source {
        set,
        program,
        program_bytes,
        program_crc,
        image,
        image_crc: o.crc32,
        access: o.access,
    };
    Ok((elf, o.image, source))
}

/// The tables of a set from its two files, for the catalog (which checked their CRC32):
/// nothing is copied, so a deflated image is not read.
pub fn tables(program: &Member, image: &Member) -> Option<Catalog> {
    let place = |m: &Member| match m.origin.as_ref()? {
        Origin::Zip(p, e) => Some(Place::Zip(p.clone(), Box::new(e.clone()))),
        Origin::File(p) => Some(Place::File(p.clone())),
    };
    let (bytes, _) = read_small(&place(program)?, spike1::MAX_PROGRAM).ok()?;
    let elf = Elf::new(bytes).ok()?;
    let img = match place(image)? {
        Place::File(p) => Image::new(File::open(p).ok()?, 0, image.size),
        Place::Zip(p, e) if e.method == 0 => Image::new(
            File::open(&p).ok()?,
            zipread::data_offset(&p, &e).ok()?,
            e.size,
        ),
        Place::Zip(..) => return None,
    };
    spike1::catalog(&elf, &img).ok()
}

/// What of this pack was not checked against a game's own sound.
fn unverified(cat: &Catalog, src: &Source) -> Vec<String> {
    let mut v = Vec::new();
    let mut add = |on: bool, s: String| {
        if on {
            v.push(s);
        }
    };
    let proven = (src.program_crc, src.image_crc) == PROVEN;
    add(
        !proven,
        "title: the format was checked against the game's own sound on gbust_117 only, not on this program and image".into(),
    );
    add(
        src.set.is_none(),
        "set: not one of PinMAME's SPIKE 1 sets, recognised by its files".into(),
    );
    add(
        !cat.by_symbols,
        "script table: found by its shape (no symbols in the program)".into(),
    );
    add(
        !cat.calls.is_empty() && !cat.calls_by_symbols,
        "call table: found by its shape (no symbols in the program), the call ids may be shifted"
            .into(),
    );
    add(
        !cat.ops_read,
        "script opcodes: the program's own table was not found, Ghostbusters' lengths were used"
            .into(),
    );
    add(
        !cat.dac_known,
        "sample rate: not found, 44.1 kHz assumed".into(),
    );
    add(
        cat.dac_known && cat.dac != 44_100,
        format!(
            "sample rate: {} Hz, no game at another rate than 44.1 kHz was checked",
            cat.dac
        ),
    );
    add(
        cat.adpcm_streams > 0,
        format!(
            "ADPCM: {} of {} streams are IMA ADPCM, decoded as the program's code says; no game with such streams was checked",
            cat.adpcm_streams, cat.streams
        ),
    );
    add(
        !cat.localized.is_empty(),
        "languages: no game with more than one spoken language was checked".into(),
    );
    add(
        cat.unreadable_scripts + cat.bad_streams > 0,
        format!(
            "{} script(s) and {} stream(s) do not read and were left out",
            cat.unreadable_scripts, cat.bad_streams
        ),
    );
    add(
        cat.volume.is_some() && !proven,
        "factory volume: the wiper for the program's default setting, checked on Ghostbusters only"
            .into(),
    );
    v
}

/// The factory volume as the manifests give it.
fn volume_json(cat: &Catalog) -> Value {
    match cat.volume {
        Some(v) => json!({
            "seen": true,
            "source": "read in the program: its default master volume setting (0-63) and the MCP4631 wiper (0-128) its volume table gives for it; not measured on a boot",
            "setting": v.setting,
            "pot": {"wiper": v.wiper, "full_scale": spike1::POT_FULL},
            "db": round3(v.db()),
        }),
        None => json!({
            "seen": false,
            "note": "the default volume is not found in the program (no symbols)",
        }),
    }
}

fn hex4(v: u32) -> String {
    format!("0x{v:04X}")
}

/// Extracts a SPIKE 1 game (`run` hands it over).
pub fn run(cli: &Cli, job: &Job, work: &Path) -> Result<(), String> {
    if cli.cold_boot_only || cli.sam_volume_test.is_some() {
        return Err("Stern SPIKE 1: the sounds are read from the files, nothing is booted".into());
    }
    let wall = Instant::now();
    for (set, what) in [
        (cli.only.is_some(), "--only"),
        (cli.limit.is_some(), "--limit"),
        (cli.factory_volume, "--factory-volume"),
        (cli.merge_twins, "--merge-twins"),
        (cli.check_ducking, "--check-ducking"),
        (cli.dc_block, "--dc-block"),
    ] {
        if set {
            eprintln!("note: {what} does not apply to Stern SPIKE 1 (static extraction), ignored");
        }
    }
    let (elf, img, src) = load(job, &work.join("spike1"))?;
    eprintln!(
        "SPIKE 1: program {} ({} bytes, CRC32 {:08x}{}), image {} ({} bytes, CRC32 {:08x}{}, {})",
        src.program.describe(),
        src.program_bytes,
        src.program_crc,
        match src.set {
            Some(s) if s.program_crc == src.program_crc => " = PinMAME's",
            Some(_) => ", NOT the program PinMAME expects",
            None => "",
        },
        src.image.describe(),
        img.len(),
        src.image_crc,
        match src.set.and_then(|s| s.image) {
            Some((c, _)) if c == src.image_crc => " = PinMAME's",
            Some(_) => ", NOT the image PinMAME expects",
            None => "",
        },
        src.access,
    );
    let t_cat = Instant::now();
    let cat = spike1::catalog(&elf, &img).map_err(|e| format!("{}: {e}", job.rom))?;
    drop(elf);
    let catalog_secs = t_cat.elapsed().as_secs_f64();
    let notes = unverified(&cat, &src);
    eprintln!(
        "SPIKE 1: script table at 0x{:x} ({}): {} scripts, {} language column(s), {} Hz, {} streams ({} ADPCM, {:.0} s), {} played alone, {} sequences, {} without sound; {} calls ({:.1} s)",
        cat.table,
        if cat.by_symbols {
            "symbols"
        } else {
            "by its shape"
        },
        cat.scripts,
        cat.langs,
        cat.dac,
        cat.streams,
        cat.adpcm_streams,
        cat.stream_secs,
        cat.sounds.len(),
        cat.sequences.len(),
        cat.silent_scripts,
        cat.calls.len(),
        catalog_secs
    );
    for n in &notes {
        eprintln!("SPIKE 1: not verified: {n}");
    }
    if cat.calls.is_empty() {
        eprintln!("SPIKE 1: WARNING: no call table found, the pack has no AltSound rows");
    }
    std::fs::create_dir_all(&job.out).map_err(|e| e.to_string())?;

    // At the factory volume, unless `--volume reference` or it is unknown.
    let at_factory = cli.factory() && cli.volume_mode() == crate::VolumeMode::Factory;
    let volume = cat.volume.filter(|_| at_factory);
    let gain_db = volume.map(|v| round3(v.db()));
    if at_factory && volume.is_none() {
        eprintln!("SPIKE 1: factory volume not known, files written at full scale");
    }
    if cli.boot_only {
        let report = json!({
            "measurement": crate::measurement(cli),
            "rom": job.rom,
            "boards": [BOARD],
            "factory_volume": volume_json(&cat),
            "note": "--boot-only: nothing is booted, the factory volume is read in the program",
        });
        let path = job.out.join(crate::FACTORY_BOOT_REPORT);
        return std::fs::write(&path, serde_json::to_string_pretty(&report).unwrap())
            .map_err(|e| format!("{}: {e}", path.display()));
    }

    // File names, after the first script that plays the item.
    let rom = job.rom.as_str();
    let mut items: Vec<(Item, String)> = Vec::new();
    for i in (0..cat.sounds.len()).map(Item::Sound) {
        items.push((i, String::new()));
    }
    for i in (0..cat.sequences.len()).map(Item::Sequence) {
        items.push((i, String::new()));
    }
    for (i, file) in &mut items {
        // A script and a language play one thing: names do not collide.
        let (script, lang) = i.owners(&cat)[0];
        *file = match u16::try_from(script) {
            Ok(s) => sound_file(rom, s, lang),
            Err(_) => return Err("script table: too many scripts".into()),
        };
    }
    need_space(
        &job.out,
        pack_bytes(&cat, cli.intro_loop_secs),
        "for the pack (--intro-loop-secs 0 leaves out the extended loops)",
    )?;
    let t_files = Instant::now();
    let written = Job1 {
        cat: &cat,
        img: &img,
        out: &job.out,
        intro_loop_secs: cli.intro_loop_secs,
        volume: volume.map_or(1.0, |v| f64::from(v.wiper) / f64::from(spike1::POT_FULL)),
    }
    .write_all(&items)?;
    let files_secs = t_files.elapsed().as_secs_f64();

    let calls_of = cat.calls_of();
    let call_name: BTreeMap<u32, &str> =
        cat.calls.iter().map(|c| (c.id, c.name.as_str())).collect();
    let mut file_of: BTreeMap<Owner, usize> = BTreeMap::new();
    for (i, (item, _)) in items.iter().enumerate() {
        for &o in item.owners(&cat) {
            file_of.entry(o).or_insert(i);
        }
    }
    let kind_of = |script: u32, name: &str| -> Kind {
        if cat.music_scripts.contains(&script) {
            Kind::Music
        } else if cat.localized.contains(&script) || name.split('_').any(|w| w == "vo") {
            Kind::Callout
        } else {
            Kind::Sfx
        }
    };
    let kind_word = |k: Kind| match k {
        Kind::Music => "music",
        Kind::Callout => "voice",
        Kind::Sfx => "sound",
    };

    // The AltSound rows: per call, one row per script it picks from (language 0).
    let mut rows: Vec<Row> = Vec::new();
    let mut row_item: Vec<usize> = Vec::new();
    let mut missing = 0;
    let (mut calls_all, mut calls_some, mut calls_none, mut variants) = (0usize, 0, 0, 0);
    for c in &cat.calls {
        let n = c.scripts.len();
        let mut have = 0;
        for (v, &s) in c.scripts.iter().enumerate() {
            let Some(&i) = file_of.get(&(s, 0)) else {
                missing += 1;
                continue;
            };
            have += 1;
            let w = &written[i];
            let kind = kind_of(s, &c.name);
            let mut label = if c.name.is_empty() {
                format!("call {:04X} {} script {s:04X}", c.id, kind_word(kind))
            } else {
                c.name.clone()
            };
            if n > 1 {
                label.push_str(&format!(" {}/{n}", v + 1));
            }
            let name = altsound::csv_name(&label, &format!("{:04X}", c.id));
            let file = &items[i].1;
            let (fname, looped, continuous) = match &w.loop_info {
                None => (file.clone(), false, false),
                Some(l) => match (&l.extended_file, &l.loop_file) {
                    (Some(x), _) => (x.clone(), false, true),
                    (None, Some(body)) => (body.clone(), true, false),
                    (None, None) => (file.clone(), true, false),
                },
            };
            rows.push(Row::plain(c.id, kind, looped, continuous, name, fname));
            row_item.push(i);
        }
        match have {
            0 => calls_none += usize::from(n > 0),
            h if h == n => calls_all += 1,
            _ => calls_some += 1,
        }
        variants += usize::from(have > 1);
    }
    let with_sound = calls_all + calls_some;
    let coverage = json!({
        "sources": [{"source": "program call table", "commands": with_sound + calls_none}],
        "expected": with_sound,
        "tried": with_sound + calls_none,
        "with_sound": with_sound,
        "written": calls_all,
        "not_written": {
            "some_scripts_without_a_stream": calls_some,
        },
        "calls_without_sound": calls_none,
        "calls_with_variants": variants,
        "streams": cat.streams,
        "scripts_no_call_picks": spike1::uncalled(&cat),
        "note": "static decode: expected = the calls of the program's call table that start a stream (the others stop a track); written = the calls every script of which has a file (language 0)",
    });
    let mut pack_of: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (r, &i) in row_item.iter().enumerate() {
        pack_of.entry(i).or_default().push(r);
    }

    // Sounds in the manifest.
    let mut sounds_json = Vec::new();
    let mut loud_all = Vec::new();
    let mut loud_once = Vec::new();
    let mut lufs_once = Vec::new();
    let (mut secs_all, mut secs_once) = (0.0, 0.0);
    let mut clipped = 0;
    for (i, ((item, file), w)) in items.iter().zip(&written).enumerate() {
        let owners = item.owners(&cat);
        let (script, lang) = owners[0];
        let mut calls: Vec<u32> = owners
            .iter()
            .filter(|o| o.1 == 0)
            .flat_map(|o| calls_of.get(&o.0).cloned().unwrap_or_default())
            .collect();
        calls.sort_unstable();
        calls.dedup();
        let named = calls
            .iter()
            .find_map(|c| call_name.get(c).filter(|n| !n.is_empty()))
            .copied()
            .unwrap_or("");
        let kind = kind_of(script, named);
        let streams: Vec<(spike1::Stream, u8, u8)> = match *item {
            Item::Sound(k) => {
                let s = &cat.sounds[k];
                vec![(s.stream, s.atten, 0)]
            }
            Item::Sequence(k) => cat.sequences[k]
                .timeline
                .plays
                .iter()
                .map(|p| (p.stream, p.atten, p.track))
                .collect(),
        };
        let mut detail = json!({
            "kind": kind_word(kind),
            "script": hex4(script),
            "lang": lang,
            "also": owners[1..].iter().map(|(s, l)| format!("{}/{l}", hex4(*s))).collect::<Vec<_>>(),
            "calls": calls.iter().map(|&c| hex4(c)).collect::<Vec<_>>(),
            "physical_tracks": cat.tracks.get(&script).map(|t| format!("{t:02X}")),
            "streams": streams.iter().take(64).map(|(s, a, t)| json!({
                "offset": format!("0x{:x}", s.off),
                "frames": s.frames,
                "channels": s.channels,
                "rate": s.rate(cat.dac),
                "codec": if s.adpcm { "ima-adpcm" } else { "raw16" },
                "track": t,
                "attenuation": a,
                "attenuation_db": round3(20.0 * cat.gain(*a).max(1e-9).log10()),
            })).collect::<Vec<_>>(),
        });
        if streams.iter().any(|s| s.0.adpcm) {
            detail["unverified"] = json!("ADPCM");
        }
        let looping = w.loop_info.is_some();
        // Every language's voice lines are files, the first language's counted.
        if lang == 0 {
            loud_all.push(&w.m.loud);
            secs_all += w.m.duration;
            if !looping {
                loud_once.push(&w.m.loud);
                secs_once += w.m.duration;
                lufs_once.extend(w.m.lufs);
            }
        }
        clipped += usize::from(w.m.clipped_samples > 0);
        let mut e = json!({
            "id": if lang == 0 { format!("s{script:04X}") } else { format!("s{script:04X}-l{lang}") },
            "name": if named.is_empty() { format!("script {}", hex4(script)) } else { named.to_owned() },
            "file": file,
            "duration": w.m.duration,
            "blip": false,
            "lufs": w.m.lufs,
            "true_peak_dbtp": w.m.true_peak_dbtp,
            "level_lufs": w.m.level_lufs,
            "peak_dbfs": w.m.peak_dbfs,
            "rms_dbfs": w.m.rms_dbfs,
            "clipped_samples": w.m.clipped_samples,
            "dc_offset": w.m.dc_offset,
            "ended_by": if looping { "loop" } else { "end" },
            "looping_or_truncated": looping,
            "board": "SPIKE1",
            "sample_rate": w.rate,
            "channels": w.channels,
            "spike1": detail,
        });
        if let Some(l) = &w.loop_info {
            e["loop"] = json!(l);
        }
        if let Some(rs) = pack_of.get(&i) {
            let r = &rows[rs[0]];
            e["pack"] = json!({
                "calls": rs.iter().map(|&k| hex4(rows[k].id)).collect::<Vec<_>>(),
                "file": r.fname,
                "file_kind": match &w.loop_info {
                    None => "one-shot",
                    Some(l) if l.extended_file.is_some() => "intro-loop-extended",
                    Some(_) => "body-loop",
                },
                "loop": u8::from(r.looped) * 100,
                "channel": r.channel,
                "gsound_type": r.gtype.as_str(),
            });
        }
        sounds_json.push(e);
    }
    let aggregate = |l: &[&loudness::FileLoudness], secs: f64| {
        let mut a = loudness::aggregate(l.iter().copied(), cat.dac);
        a.seconds = round3(secs);
        a
    };
    let all = aggregate(&loud_all, secs_all);
    let once = aggregate(&loud_once, secs_once);
    let median = loudness::median(lufs_once);
    let loops = written.iter().filter(|w| w.loop_info.is_some()).count();
    let extended = written
        .iter()
        .filter(|w| {
            w.loop_info
                .as_ref()
                .is_some_and(|l| l.extended_file.is_some())
        })
        .count();
    let referenced: BTreeSet<&String> = rows.iter().map(|r| &r.fname).collect();
    let wiper = |v: spike1::Volume| format!("{:02X}", v.wiper);
    let manifest = json!({
        "measurement": crate::measurement(cli),
        "rom": job.rom,
        "parent": Value::Null,
        "mode": if gain_db.is_some() {
            "factory (Stern SPIKE 1: static extraction at the factory volume read in the program)"
        } else {
            "reference (Stern SPIKE 1: static extraction, the volume at full scale)"
        },
        "volume_mode": if gain_db.is_some() { "factory" } else { "reference" },
        "factory_gain": gain_db.map(|d| json!({
            "gain_db": d,
            "mapping": "the MCP4631 wiper / 128 (what PinMAME applies), times each script's attenuation (the program's table, 1/3 dB a unit)",
            "rounding": "the decoded samples times the gain, rounded to the nearest 16-bit value (no dither)",
        })),
        "recorded_volume": [{
            "board": 0,
            "family": "SPIKE1",
            "volume": volume.map_or_else(|| "80 (full scale)".to_owned(), wiper),
            "from": match volume {
                Some(v) => format!("factory: the volume potentiometer's wiper ({} of {}) for the program's default volume setting ({}), {:+.2} dB, and each script's own attenuation, applied to the decoded samples", v.wiper, spike1::POT_FULL, v.setting, v.db()),
                None if at_factory => "full scale: the factory volume is not known; each script's own attenuation is applied".to_owned(),
                None => "the reference volume (--volume reference): the potentiometer at full scale, each script's own attenuation applied".to_owned(),
            },
        }],
        "boards": [BOARD],
        "sample_rate": cat.dac,
        "channels": 2,
        "factory_volume": volume_json(&cat),
        "volume_init": volume.map(|v| format!("factory {}", wiper(v))),
        "levels_note": if gain_db.is_some() {
            "Every file holds the decoded samples at the script's attenuation and the factory volume. Not applied: the game's tone stage (a user setting; at its default it takes 2 to 4 dB off the mid range and leaves the bass), the faders' moves (ducking)."
        } else {
            "Every file holds the decoded samples at the script's attenuation, the volume potentiometer at full scale (the reference volume). Not applied: the game's tone stage, the faders' moves (ducking). Add factory_offset_db to a level to get it at the factory volume."
        },
        "factory_offset_db": cat.volume.map(|v| round3(v.db())),
        "factory_offset": {
            "method": "read in the program: the volume table's wiper for the default setting, of 128",
            "reference_volume": "80",
            "factory_volume": cat.volume.map(wiper),
            "verified": cat.volume.is_some() && (src.program_crc, src.image_crc) == PROVEN,
            "verified_by": "gbust_117: the DAC output of the game in PinMAME at its factory settings is 0.1089 to 0.1093 of the decoded samples through the game's tone stage (14/128 = 0.1094)",
            "note": "without the scripts' attenuations (spike1.streams: attenuation_db), which are the sounds' own",
        },
        "counts": {
            "written": written.len(),
            "sounds": cat.sounds.len(),
            "sequences": cat.sequences.len(),
            "streams": cat.streams,
            "loops": loops,
            "clipped": clipped,
            "blips": 0,
        },
        "coverage": coverage,
        "loudness": {
            "measured_as": "DC-blocked; a mono file duplicated to 2 identical channels (VPX playback); the first language's files",
            "in_game": "static decode: the decoded samples at the script's attenuation and the factory volume; the game's tone stage, its ducking and its mix are not applied, so this is not the level PinMAME plays in a game",
            "all": all,
            "excluding_loops": once,
            "median_file_lufs": median,
        },
        "spike1": {
            "verified": notes.is_empty(),
            "unverified": notes,
            "verified_by": PROOF,
            "program": {
                "from": src.program.describe(),
                "bytes": src.program_bytes,
                "crc32": format!("{:08x}", src.program_crc),
                "pinmame_crc32": src.set.map(|s| format!("{:08x}", s.program_crc)),
            },
            "image": {
                "from": src.image.describe(),
                "bytes": img.len(),
                "crc32": format!("{:08x}", src.image_crc),
                "pinmame_crc32": src.set.and_then(|s| s.image).map(|i| format!("{:08x}", i.0)),
                "access": src.access,
            },
            "scripts": {
                "table_offset": format!("0x{:x}", cat.table),
                "found_by": if cat.by_symbols { "symbols" } else { "shape" },
                "count": cat.scripts,
                "languages": cat.langs,
                "localized": cat.localized.len(),
                "without_sound": cat.silent_scripts,
                "unreadable": cat.unreadable_scripts,
                "no_call_picks": spike1::uncalled(&cat),
                "opcode_lengths": if cat.ops_read { "program" } else { "assumed" },
            },
            "streams": {
                "count": cat.streams,
                "adpcm": cat.adpcm_streams,
                "unreadable": cat.bad_streams,
                "seconds": round1(cat.stream_secs),
            },
            "call_table": {
                "address": cat.calls_at.map(|a| format!("0x{a:x}")),
                "found_by": if cat.calls_by_symbols { "symbols" } else { "shape" },
                "calls": cat.calls.len(),
                "note": "call id = record index; a call picks one of its scripts (at random, the last ones aside)",
                "list": cat.calls.iter().map(|c| json!({
                    "id": hex4(c.id),
                    "name": c.name,
                    "scripts": c.scripts.iter().map(|&s| hex4(s)).collect::<Vec<_>>(),
                    "priority": c.priority,
                    "priority_decay": c.priority_decay,
                    "flags": c.flags,
                    "history": c.history,
                })).collect::<Vec<_>>(),
            },
            "loop_seams": "sample-exact; the game starts a stream on its 200-frame buffer grid, up to 199 frames later",
            "timing": { "catalog_secs": round1(catalog_secs), "files_secs": round1(files_secs) },
        },
        "altsound": if cli.no_altsound { Value::Null } else { json!({
            "files": [altsound::ALTSOUND_CSV, altsound::GSOUND_CSV, altsound::ALTSOUND_INI],
            "rows": rows.len(),
            "calls": with_sound,
            "scripts_without_a_file": missing,
            "loops_with_smpl": loops,
            "intro_loops_extended": extended,
            "intro_loop_secs": cli.intro_loop_secs,
            "files_referenced": referenced.len(),
            "twins": 0,
            "playable_in_pinmame": false,
            "note": "No PinMAME reports a SPIKE 1 game's sound calls yet: VPinball does not play the pack. altsound.csv / g-sound.csv are keyed by the game's 16-bit call ids (spike1.call_table), one row per script a call picks from (language 0).",
        }) },
        "sounds": sounds_json,
    });
    let path = job.out.join("manifest.json");
    std::fs::write(&path, serde_json::to_string_pretty(&manifest).unwrap())
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if !cli.no_altsound {
        for (name, text) in [
            (altsound::ALTSOUND_CSV, altsound::altsound_csv(&rows)),
            (altsound::GSOUND_CSV, altsound::gsound_csv(&rows)),
            (altsound::ALTSOUND_INI, spike1_ini()),
        ] {
            let p = job.out.join(name);
            let text = if name == altsound::ALTSOUND_INI {
                altsound::merge_ini(std::fs::read_to_string(&p).ok().as_deref(), &text)
            } else {
                text
            };
            std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
        }
    }

    println!(
        "{}: Stern SPIKE 1, static: {} stream(s), {} file(s) played alone, {} sequence(s), {} loop(s) ({} extended), {} file(s) reaching full scale as written; {} calls, {} with sound, {} with variants; {:.1} s wall",
        job.rom,
        cat.streams,
        cat.sounds.len(),
        cat.sequences.len(),
        loops,
        extended,
        clipped,
        cat.calls.len(),
        with_sound,
        variants,
        wall.elapsed().as_secs_f64()
    );
    match cat.volume {
        Some(v) => println!(
            "  factory_volume: setting {}, potentiometer {}/{} = {:+.2} dB (read in the program)",
            v.setting,
            v.wiper,
            spike1::POT_FULL,
            v.db()
        ),
        None => println!("  factory_volume: not found in the program"),
    }
    let fmt = |a: &loudness::Aggregate| {
        format!(
            "{} files, {:.1} s: {}, loudest true peak {}",
            a.files,
            a.seconds,
            a.lufs.map_or("n/a".into(), |v| format!("{v:.1} LUFS")),
            a.true_peak_dbtp
                .map_or("n/a".into(), |v| format!("{v:.1} dBTP"))
        )
    };
    println!(
        "  loudness ({}): all {}",
        if gain_db.is_some() {
            "at the factory volume"
        } else {
            "full scale"
        },
        fmt(&all)
    );
    println!("    without loops:     {}", fmt(&once));
    if !notes.is_empty() {
        println!(
            "  NOT VERIFIED ({}): see manifest.json spike1.unverified",
            notes.len()
        );
    }
    if !cli.no_altsound {
        println!(
            "  altsound: {} row(s) for {} call(s), {} file(s) referenced (no PinMAME reports SPIKE 1 calls yet: VPinball does not play the pack)",
            rows.len(),
            with_sound,
            referenced.len()
        );
    }
    Ok(())
}

/// The plain altsound.ini, with a SPIKE 1 note on top.
fn spike1_ini() -> String {
    format!(
        "; Stern SPIKE 1: no PinMAME reports the game's sound calls yet, VPinball does not play this pack.\n\
         ; The IDs are the game's sound call ids.\n{}",
        altsound::altsound_ini()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rom2altsound-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn job(roms: &Path, rom: &str) -> Job {
        Job {
            rom: rom.into(),
            roms: roms.to_owned(),
            out: roms.join("out"),
        }
    }

    fn folder(d: &Path, rom: &str) {
        let (p, i) = spike1::tests::synthetic(0, false);
        let f = d.join(rom);
        std::fs::create_dir_all(&f).unwrap();
        std::fs::write(f.join("game"), p).unwrap();
        std::fs::write(f.join("image.bin"), i).unwrap();
    }

    fn samples(p: &Path) -> (hound::WavSpec, Vec<i16>) {
        let mut r = hound::WavReader::open(p).unwrap();
        (r.spec(), r.samples::<i16>().map(Result::unwrap).collect())
    }

    #[test]
    fn a_folder_becomes_a_pack() {
        let d = dir("spike1-pack");
        folder(&d, "mygame");
        let j = job(&d, "mygame");
        assert!(is_spike1(&j));
        let spec = crate::batch::resolve(d.join("mygame").to_str().unwrap(), None).unwrap();
        assert_eq!(
            (spec.name.as_str(), spec.dir.as_path()),
            ("mygame", d.as_path())
        );
        assert!(crate::batch::resolve("mygame", Some(&d)).is_ok());
        let cli = crate::parse_args(["mygame", "--intro-loop-secs", "1"]).unwrap();
        run(&cli, &j, &d).unwrap();

        // The volume (32/128) and the script's attenuation (30: -10 dB).
        let (spec, pcm) = samples(&j.out.join("s0001-mygame.wav"));
        assert_eq!((spec.channels, spec.sample_rate), (1, 22_050));
        let k = 10f64.powf(-0.5) / 4.0;
        let want = scaled(spike1::tests::tone(5000, 1), k);
        assert_eq!(pcm, want);
        // The voice's second language.
        assert!(j.out.join("s0007-l1-mygame.wav").is_file());
        // The song: 3000 frames, then a loop of 5000, extended to 1 s at least.
        let (spec, pcm) = samples(&j.out.join("s0004-mygame.wav"));
        assert_eq!((spec.channels, pcm.len()), (2, 16_000));
        let (_, body) = samples(&j.out.join("s0004-mygame-loop.wav"));
        assert_eq!(body, pcm[6000..]);
        let (_, ext) = samples(&j.out.join("s0004-mygame-extended.wav"));
        assert_eq!(ext.len(), 2 * (3000 + 9 * 5000));
        let raw = std::fs::read(j.out.join("s0004-mygame.wav")).unwrap();
        let tail = &raw[raw.len() - 68..];
        assert_eq!(&tail[..4], b"smpl");
        assert_eq!(u32::from_le_bytes(tail[52..56].try_into().unwrap()), 3000);
        assert_eq!(u32::from_le_bytes(tail[56..60].try_into().unwrap()), 7999);

        let csv = std::fs::read_to_string(j.out.join("altsound.csv")).unwrap();
        assert!(csv.contains("0x0002,0,100,100,0,0,tune_main,s0004-mygame-extended.wav"));
        assert!(csv.contains("0x0003,,100,100,0,0,vo_hello 2/3,s0008-mygame.wav"));
        assert!(
            !csv.contains("0x0004,"),
            "a call that only stops a track has no row"
        );
        let g = std::fs::read_to_string(j.out.join("g-sound.csv")).unwrap();
        assert!(g.contains("0x0003,callout,"));
        let m: Value =
            serde_json::from_slice(&std::fs::read(j.out.join("manifest.json")).unwrap()).unwrap();
        assert_eq!(m["spike1"]["verified"], false);
        let notes = m["spike1"]["unverified"].to_string();
        assert!(
            notes.contains("ADPCM") && notes.contains("title"),
            "{notes}"
        );
        assert_eq!(m["factory_offset_db"], -12.041);
        assert_eq!(m["coverage"]["expected"], 63);
        assert_eq!(m["coverage"]["calls_with_variants"], 1);
        assert_eq!(m["altsound"]["playable_in_pinmame"], false);
        // The library and the catalog read it.
        let pack = crate::pack::Pack::open(&j.out).unwrap();
        assert!(
            pack.sounds
                .iter()
                .any(|s| s.name == "tune_main" && s.loop_points.is_some())
        );
        let l = crate::catalog::loudness_of("mygame", &m, &Value::Null);
        assert_eq!((l.source, l.lufs), ("static", None));
        assert_eq!(l.factory_volume[0].bytes, "20");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn zips_stored_and_deflated_give_the_same_image() {
        let d = dir("spike1-zip");
        let (p, i) = spike1::tests::synthetic(0, false);
        let mut w = zipread::Writer::default();
        w.add("game", &p);
        w.add_raw("image.bin", 0, zipread::crc32(&i), i.len() as u64, &i);
        std::fs::write(d.join("stored.zip"), w.finish()).unwrap();
        let mut w = zipread::Writer::default();
        w.add("x/game", &p);
        w.add("x/image.bin", &i);
        std::fs::write(d.join("packed.zip"), w.finish()).unwrap();
        for (rom, access) in [("stored", "stored zip"), ("packed", "deflated zip")] {
            let j = job(&d, rom);
            assert!(is_spike1(&j));
            let (elf, img, src) = load(&j, &d.join("tmp")).unwrap();
            assert!(src.access.starts_with(access));
            let mut b = vec![0u8; i.len()];
            img.read(0, &mut b).unwrap();
            assert!(b == i);
            assert_eq!(spike1::catalog(&elf, &img).unwrap().streams, 69);
        }
        // Damaged data: the CRC32 says so.
        let mut z = std::fs::read(d.join("stored.zip")).unwrap();
        let at = z.windows(9).position(|w| w == b"image.bin").unwrap() + 9 + 5000;
        z[at] ^= 1;
        std::fs::write(d.join("stored.zip"), &z).unwrap();
        assert!(
            load(&job(&d, "stored"), &d)
                .err()
                .unwrap()
                .contains("CRC32")
        );
        // Nothing stays of the temporary copy.
        drop(load(&job(&d, "packed"), &d.join("tmp")));
        assert_eq!(std::fs::read_dir(d.join("tmp")).unwrap().count(), 0);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn what_cannot_be_read_says_why() {
        let d = dir("spike1-no");
        // An ELG title, a set without its image, another machine's zip.
        let e = load(&job(&d, "tfcp_1018"), &d).err().unwrap();
        assert!(e.contains("ELG") && e.contains("WAV"), "{e}");
        folder(&d, "gbust_117");
        std::fs::remove_file(d.join("gbust_117/image.bin")).unwrap();
        let e = load(&job(&d, "gbust_117"), &d).err().unwrap();
        assert!(e.contains("image.bin not found"), "{e}");
        let mut w = zipread::Writer::default();
        w.add("game", b"not a program");
        w.add("image.bin", b"x");
        std::fs::write(d.join("other.zip"), w.finish()).unwrap();
        assert!(!is_spike1(&job(&d, "other")));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_parent_set_lends_its_image() {
        let d = dir("spike1-parent");
        folder(&d, "gbust_117");
        folder(&d, "gbust_117h");
        std::fs::remove_file(d.join("gbust_117/image.bin")).unwrap();
        let (_, _, src) = load(&job(&d, "gbust_117"), &d).unwrap();
        assert!(src.image.describe().contains("gbust_117h"));
        assert!(src.program.describe().contains("gbust_117/") || cfg!(windows));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
