//! What the sound chips played during one recording, as they handed it to PinMAME's mixer
//! (mixer.h `mixer_set_tap`: before the channel's volume and before any resampling), and
//! its fingerprint.
//!
//! The recorded file is that stream resampled to 44.1 kHz, and two plays of a sound fall a
//! fraction of a sample apart there: their files are never the same bytes. The chip's own
//! samples can be: see docs/how-it-works.md, "Twins".

use crate::sha1::{Sha1, to_hex};
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::sync::atomic::{AtomicBool, Ordering};

/// A mixer channel was told to play a sample by itself (`mixer_play_sample`): what it
/// plays is not in the blocks, and nothing says when it stops. No recording of this run
/// gets a fingerprint from then on.
pub static PLAYED_BY_ITSELF: AtomicBool = AtomicBool::new(false);
/// A block could not be handed to the recording in progress, which is therefore not whole.
pub static MISSED: AtomicBool = AtomicBool::new(false);

/// Whether a recording that ends now saw everything the mixer played.
pub fn whole() -> bool {
    !PLAYED_BY_ITSELF.load(Ordering::Relaxed) && !MISSED.load(Ordering::Relaxed)
}

/// One sample as the mixer plays it: the chip's value (the bits of an `i16` or of an
/// `f32`), the frequency of its block and the volume the mixer applies on each side. A
/// sample that plays nothing (a zero, or any value at no volume) is a zero at no volume.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Sample {
    bits: u32,
    freq: u64,
    left: i32,
    right: i32,
}

impl Sample {
    fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.bits.to_le_bytes());
        self.write_state(out);
    }

    fn write_state(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.freq.to_le_bytes());
        out.extend_from_slice(&self.left.to_le_bytes());
        out.extend_from_slice(&self.right.to_le_bytes());
    }

    fn plays(&self) -> bool {
        self.left != 0 || self.right != 0
    }
}

/// Bytes waiting for the hash before they go to it in one piece.
const PENDING: usize = 1 << 16;

/// One mixer channel during one recording. Its sound is what lies between the value it
/// rests on when the recording starts and the value it rests on when the recording ends:
/// the run of one value at each end is not part of it, however long.
struct Channel {
    float: bool,
    /// The value the recording starts on.
    first: Sample,
    /// Samples seen.
    seen: u64,
    /// Index of the first sample that is not `first`, and its frequency.
    start: Option<(u64, u64)>,
    /// The last value seen and how many times in a row.
    run: (Sample, u64),
    /// The runs between the first one and the last one.
    sha: Sha1,
    pending: Vec<u8>,
    /// Samples in those runs.
    hashed: u64,
    /// Frequency and volume of the last run that went to the hash with them.
    state: Option<Sample>,
}

impl Channel {
    fn new(float: bool, first: Sample) -> Self {
        Channel {
            float,
            first,
            seen: 0,
            start: None,
            run: (first, 0),
            sha: Sha1::default(),
            pending: Vec::with_capacity(PENDING + 32),
            hashed: 0,
            state: None,
        }
    }

    fn push(&mut self, s: Sample) {
        if s == self.run.0 {
            self.run.1 += 1;
        } else {
            if self.start.is_none() {
                self.start = Some((self.seen, s.freq));
            } else {
                self.flush_run();
            }
            self.run = (s, 1);
        }
        self.seen += 1;
    }

    /// The run that just ended is inside the sound: it goes to the hash as a count and a
    /// value. A count of 0 comes first, with the frequency and the volume, when they are
    /// not those of the run before; a run that plays nothing has no volume to announce,
    /// only its frequency.
    fn flush_run(&mut self) {
        let (s, mut count) = self.run;
        let same = self.state.is_some_and(|was| {
            was.freq == s.freq && (!s.plays() || (was.left, was.right) == (s.left, s.right))
        });
        if !same {
            self.state = Some(s);
            self.pending.extend_from_slice(&0u32.to_le_bytes());
            s.write_state(&mut self.pending);
        }
        self.hashed += count;
        while count > 0 {
            let n = count.min(u64::from(u32::MAX)) as u32;
            self.pending.extend_from_slice(&n.to_le_bytes());
            self.pending.extend_from_slice(&s.bits.to_le_bytes());
            count -= u64::from(n);
        }
        if self.pending.len() >= PENDING {
            self.sha.update(&self.pending);
            self.pending.clear();
        }
    }
}

/// What the mixer got from the chips during one recording.
#[derive(Default)]
pub struct Capture {
    channels: BTreeMap<i32, Channel>,
}

impl Capture {
    /// A block of a streamed channel: the bits of its samples (`i16` or `f32`), its
    /// frequency and the volume the mixer applies on each side.
    pub fn block(
        &mut self,
        ch: i32,
        bits: impl Iterator<Item = u32>,
        float: bool,
        freq: f64,
        left: i32,
        right: i32,
    ) {
        const MINUS_ZERO: u32 = 0x8000_0000;
        let muted = left == 0 && right == 0;
        let freq = freq.to_bits();
        let mut samples = bits.map(|bits| {
            if muted || bits == 0 || (float && bits == MINUS_ZERO) {
                Sample {
                    bits: 0,
                    freq,
                    left: 0,
                    right: 0,
                }
            } else {
                Sample {
                    bits,
                    freq,
                    left,
                    right,
                }
            }
        });
        let c = match self.channels.entry(ch) {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => {
                let Some(first) = samples.next() else {
                    return;
                };
                let c = e.insert(Channel::new(float, first));
                c.push(first);
                c
            }
        };
        for s in samples {
            c.push(s);
        }
    }

    /// The fingerprint of what the chips played: SHA-1 of every channel that left the value
    /// it rested on, with that value, the one it ends on, the samples between them and how
    /// many samples after the first channel to move it starts. `None` when no channel
    /// moved, and when the channels that did are not at one frequency: nothing then places
    /// a sample of one against a sample of the other.
    pub fn fingerprint(self) -> Option<String> {
        let mut starts = self.channels.values().filter_map(|c| c.start);
        let (mut origin, freq) = starts.next()?;
        for (at, f) in starts {
            if f != freq {
                return None;
            }
            origin = origin.min(at);
        }
        let mut all = Sha1::default();
        let mut head = Vec::new();
        for (ch, mut c) in self.channels {
            let Some((start, _)) = c.start else {
                continue;
            };
            c.sha.update(&c.pending);
            head.clear();
            head.extend_from_slice(&ch.to_le_bytes());
            head.push(u8::from(c.float));
            head.extend_from_slice(&(start - origin).to_le_bytes());
            c.first.write(&mut head);
            c.run.0.write(&mut head);
            head.extend_from_slice(&c.hashed.to_le_bytes());
            head.extend_from_slice(&c.sha.finish());
            all.update(&head);
        }
        Some(to_hex(&all.finish()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f64 = 31250.0;
    const UNITY: i32 = 100 * 100;

    fn bits(samples: &[i16]) -> impl Iterator<Item = u32> + '_ {
        samples.iter().map(|&v| v as u16 as u32)
    }

    /// A capture of 16-bit channels at `RATE` and `UNITY`, each given as (channel,
    /// samples), handed over in blocks of `block` samples.
    fn capture(channels: &[(i32, &[i16])], block: usize) -> Capture {
        let mut c = Capture::default();
        let longest = channels.iter().map(|(_, s)| s.len()).max().unwrap_or(0);
        for at in (0..longest).step_by(block) {
            for (ch, samples) in channels {
                let part = &samples[at.min(samples.len())..(at + block).min(samples.len())];
                c.block(*ch, bits(part), false, RATE, UNITY, 0);
            }
        }
        c
    }

    /// `lead` samples at `rest`, the sound, `tail` samples at `rest`.
    fn padded(rest: i16, lead: usize, sound: &[i16], tail: usize) -> Vec<i16> {
        let mut v = vec![rest; lead];
        v.extend_from_slice(sound);
        v.extend(std::iter::repeat_n(rest, tail));
        v
    }

    fn print_of(samples: &[i16], block: usize) -> Option<String> {
        capture(&[(0, samples)], block).fingerprint()
    }

    // A sound with a run of one value inside it, and zeros in it too.
    const SOUND: [i16; 9] = [3, -200, -200, -200, 0, 0, 7, 12000, -1];

    #[test]
    fn the_same_sound_has_one_fingerprint_wherever_it_starts() {
        let a = print_of(&padded(0, 100, &SOUND, 50), 16);
        assert!(a.is_some());
        // Later in the recording, a longer silence after it, other block edges.
        assert_eq!(a, print_of(&padded(0, 37, &SOUND, 900), 7));
        assert_eq!(a, print_of(&padded(0, 1, &SOUND, 1), 1000));
        // A board that rests away from zero.
        let b = print_of(&padded(40, 100, &SOUND, 50), 16);
        assert_eq!(b, print_of(&padded(40, 3, &SOUND, 700), 5));
    }

    #[test]
    fn one_sample_changes_it() {
        let a = print_of(&padded(0, 100, &SOUND, 50), 16);
        let mut other = SOUND;
        other[6] = 8;
        assert_ne!(a, print_of(&padded(0, 100, &other, 50), 16));
        // One more sample of the run inside the sound, one more zero inside it.
        let longer = [3, -200, -200, -200, -200, 0, 0, 7, 12000, -1];
        assert_ne!(a, print_of(&padded(0, 100, &longer, 50), 16));
        let gap = [3, -200, -200, -200, 0, 0, 0, 7, 12000, -1];
        assert_ne!(a, print_of(&padded(0, 100, &gap, 50), 16));
    }

    #[test]
    fn a_channel_that_does_not_move_has_none() {
        assert_eq!(print_of(&[5; 300], 16), None);
        assert_eq!(print_of(&[], 16), None);
        assert_eq!(Capture::default().fingerprint(), None);
    }

    #[test]
    fn the_values_it_rests_on_count() {
        let a = print_of(&padded(0, 100, &SOUND, 50), 16);
        assert_ne!(a, print_of(&padded(40, 100, &SOUND, 50), 16));
        // The same start, another value at the end.
        let mut ends_high = padded(0, 100, &SOUND, 0);
        ends_high.extend([40; 50]);
        assert_ne!(a, print_of(&ends_high, 16));
    }

    #[test]
    fn a_step_to_another_level_is_a_sound() {
        let step = |lead: usize, level: i16| {
            let mut v = vec![0i16; lead];
            v.extend(std::iter::repeat_n(level, 200));
            print_of(&v, 16)
        };
        assert!(step(100, 900).is_some());
        assert_eq!(step(100, 900), step(30, 900));
        assert_ne!(step(100, 900), step(100, 901));
    }

    #[test]
    fn volume_frequency_and_format_count() {
        let samples = padded(0, 100, &SOUND, 50);
        let with = |float, freq, left, right| {
            let mut c = Capture::default();
            c.block(0, bits(&samples), float, freq, left, right);
            c.fingerprint()
        };
        let a = with(false, RATE, UNITY, 0);
        assert_eq!(a, print_of(&samples, 16));
        assert_ne!(a, with(false, RATE, UNITY / 2, 0));
        assert_ne!(a, with(false, RATE, UNITY, UNITY));
        assert_ne!(a, with(false, RATE, 0, UNITY));
        assert_ne!(a, with(false, 44100.0, UNITY, 0));
        assert_ne!(a, with(true, RATE, UNITY, 0));
        // Muted on both sides: it plays nothing.
        assert_eq!(with(false, RATE, 0, 0), None);
    }

    #[test]
    fn a_volume_change_counts_where_something_plays() {
        let samples = padded(0, 100, &SOUND, 50);
        let split = |at: usize, first: i32, second: i32| {
            let mut c = Capture::default();
            c.block(0, bits(&samples[..at]), false, RATE, first, 0);
            c.block(0, bits(&samples[at..]), false, RATE, second, 0);
            c.fingerprint()
        };
        let a = print_of(&samples, 16);
        assert_eq!(a, split(102, UNITY, UNITY));
        // Inside the sound, on the run of -200: one sample later is another sound.
        assert_ne!(a, split(102, UNITY, UNITY / 2));
        assert_ne!(split(102, UNITY, UNITY / 2), split(103, UNITY, UNITY / 2));
        // While the channel rests on zero, and on the zeros inside the sound: a zero plays
        // nothing at any volume.
        assert_eq!(a, split(60, UNITY / 2, UNITY));
        assert_eq!(a, split(120, UNITY, UNITY / 2));
        assert_eq!(split(104, UNITY, UNITY / 2), split(105, UNITY, UNITY / 2));
        assert_ne!(a, split(105, UNITY, UNITY / 2));
    }

    #[test]
    fn minus_zero_is_zero() {
        let wave = [0.25f32, -0.5, 0.0, 0.125];
        let float = |rest: f32, inside: f32| {
            let mut v = vec![rest; 50];
            v.extend(wave.map(|x| if x == 0.0 { inside } else { x }));
            v.extend([rest; 80]);
            let mut c = Capture::default();
            c.block(2, v.iter().map(|x| x.to_bits()), true, 192000.0, 4480, 0);
            c.fingerprint()
        };
        assert!(float(0.0, 0.0).is_some());
        assert_eq!(float(0.0, 0.0), float(-0.0, 0.0));
        assert_eq!(float(0.0, 0.0), float(0.0, -0.0));
        assert_ne!(float(0.0, 0.0), float(0.0, 0.5));
    }

    #[test]
    fn channels_keep_their_place_against_each_other() {
        let other = [9i16, 9, -4, 30];
        let two = |lead0: usize, lead1: usize| {
            capture(
                &[
                    (0, &padded(0, lead0, &SOUND, 200)),
                    (1, &padded(0, lead1, &other, 200)),
                ],
                16,
            )
            .fingerprint()
        };
        let a = two(100, 103);
        assert!(a.is_some());
        // Both later by the same amount: the same sound.
        assert_eq!(a, two(40, 43));
        // One channel a sample later against the other: not the same.
        assert_ne!(a, two(100, 104));
        assert_ne!(a, two(103, 100));
        // A channel that stays at rest adds nothing; the channel number counts.
        let alone = print_of(&padded(0, 100, &SOUND, 50), 16);
        let with_idle = capture(&[(0, &padded(0, 100, &SOUND, 50)), (1, &[7; 150])], 16);
        assert_eq!(alone, with_idle.fingerprint());
        let on_one = capture(&[(1, &padded(0, 100, &SOUND, 50))], 16);
        assert_ne!(alone, on_one.fingerprint());
    }

    #[test]
    fn channels_at_two_frequencies_have_none() {
        let samples = padded(0, 100, &SOUND, 50);
        let two = |freq1: f64, moves: bool| {
            let mut c = Capture::default();
            c.block(0, bits(&samples), false, RATE, UNITY, 0);
            let other = if moves {
                &samples[..]
            } else {
                &[0i16; 150][..]
            };
            c.block(1, bits(other), false, freq1, UNITY, 0);
            c.fingerprint()
        };
        assert!(two(RATE, true).is_some());
        assert_eq!(two(55930.0, true), None);
        // The other chip stays at rest: the sound is on one frequency.
        assert_eq!(two(55930.0, false), print_of(&samples, 16));
    }
}
