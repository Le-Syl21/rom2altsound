# Stern SPIKE 1

The Stern SPIKE machines of 2014 to 2018 (WWE WrestleMania, Kiss, Game of Thrones,
Ghostbusters and others), which PinMAME runs with no sound board (driver
`src/wpc/spike1.c`): the "NONE (Stern SPIKE 1)" label. Nothing in
[the common method](common.md) applies: the sounds are read from the set's files, and
PinMAME is not run at all.

## <a name="sndbrd_none_spike1"></a>SNDBRD_NONE (Stern SPIKE 1)

- **Status**: checked on one game only, Ghostbusters Pro 1.17.0 (`gbust_117`). Every other
  title is read by the same rules and its `manifest.json` says `spike1.verified: false`, with
  the list of what was not checked (`spike1.unverified`).
- **Hardware**: one CPU (ARM, Linux). The game program mixes 8 tracks in software, goes
  through a tone stage (bass and treble, an operator setting) and an MCP4631 digital
  potentiometer (the volume).
- **Commands**: none reach PinMAME's sound command path.
- **Files**: the game program (`game`, an ELF) and `image.bin` (up to 1.9 GB); the node
  boards' files are not needed. `image.bin` is never loaded: it is read in place from a folder
  or from a zip that stores it, else inflated to a temporary file that no longer has a name
  (the free space is checked first). Both CRC32 are computed and compared with PinMAME's; a
  zip member whose data does not match its own CRC32 is an error.
- **Finding the tables** (`src/spike1.rs`): by the program's symbols
  (`hook_sound_script_table_flash_offset`, `sound_effect_table_data`...); without symbols, by
  shape (the longest run of locations of valid scripts at the start of `image.bin`, the
  longest run of call records in the program), which gives the same tables on Ghostbusters.
  The opcode lengths are read from the program's own table (`SSCR_OP_*`); the sample rate and
  the language count from the sound configuration.
- **Sounds**: a script that plays one stream once is a sound, one file per distinct (stream,
  attenuation) at the stream's own rate and channels; a script that loops or plays several
  streams is rendered as one continuous file, with a `smpl` loop if it loops (and the
  `-loop.wav` / `-extended.wav` files of an intro + loop, as for SAM). Joins are
  sample-exact; the game starts a stream on its 200-frame buffer grid, up to 199 frames later.
- **Codecs**: 16-bit samples, checked; IMA ADPCM, decoded as the program's code says but
  **not checked**: Ghostbusters has no such stream.
- **Volume**: each script's attenuation (the program's table, 1/3 dB a unit) times the factory
  position of the potentiometer, read in the program (Ghostbusters: 14 of 128, -19.2 dB; the
  DAC output of the game in PinMAME is 0.1089 to 0.1093 of the decoded samples after the tone
  stage, 14/128 is 0.1094). `--volume reference` leaves out the potentiometer. Without symbols
  it is not found, and the files are at full scale. The tone stage is not applied: it takes 2
  to 4 dB off the middle and high range at its default, so the files are a little brighter
  than the game. Nor are the faders (ducking) and the mix.
- **Refused, with a message**: the two ELG titles (Transformers The Pin, Avengers The Pin: no
  `image.bin`, plain WAV files in the set, calls not read), a set without its program or
  image, a program that is no ARM ELF, no script table, streams that look like noise
  (encrypted).
- **Measured**: Ghostbusters, 1605 streams, 1584 files (1512 played alone, 72 sequences, 71 of
  them looping), 542 calls of which 533 have sound and 154 several variants; 24 s, about 1 GB
  of memory. Sixteen sounds and songs played by the game in PinMAME against the pack's files:
  see the [changelog](../../CHANGELOG.md).
- **In VPinball**: no PinMAME reports a SPIKE 1 game's calls, so AltSound has nothing to play
  the pack with. `altsound.csv` and `g-sound.csv` are keyed by the call id.
