# Changelog

## Unreleased

- **No more dither in the recordings.** The sounds are taken from PinMAME's floating point
  mix, before the 16-bit stage where it adds ±1 LSB of noise, and rounded to 16 bits without
  it; the scaling to the factory volume adds none either. Silence is exact, the same
  recording gives the same file on every run, and nothing is added that a later gain would
  raise. Levels do not move (afm_113b: -40.27 LUFS, 576 files, 20 loops as before), and the
  twin test finds more of the copies: 255 on afm_113b, against 212 with the dither.
- **Twins by the board's own samples.** Each sound that ends by itself gets a fingerprint
  (`chip_sha1` in `manifest.json`): a SHA-1 of the samples the sound chips hand to PinMAME's
  mixer, taken before it resamples them. Two sounds with the same fingerprint are twins,
  exactly; the comparison of the two files (the residual test) remains for the others, and
  `manifest.json` says how each twin was found (`twin.by`, `altsound.twins_by`), as the
  summary line does. On afm_113b (DCS) the fingerprint finds 268 twins and the residual
  test none after it; the fingerprints are the same in three full runs. Run on those pairs,
  the residual test passes 255: it cannot compare the 11 that are files under 400 ms, and
  it rejects two pairs whose files were not trimmed at the same sample. On the two other boards measured
  (apollo13's BSMT2000, taf_l5's YM2151, DAC and HC55516) a sound's samples are not the
  same from one play to the next, the fingerprint matches nothing and twins are found by
  the files as before. See "Twins" in docs/how-it-works.md.

## 0.10.2 (2026-12-27)

- **The links of the window work.** A click on a link of the About window, or on the page of a
  new release, did nothing. Text can also be copied from and pasted into the window's fields.
- **The macOS window program is a `.tar.gz`**, like every download but the Windows ones
  ([#8](https://github.com/Le-Syl21/rom2altsound/issues/8)). The next releases also carry it as
  a `.zip`, for the windows and packages that look for it.

## 0.10.1 (2026-12-27)

- **`arm64` on every system.** The Linux ARM archives said `aarch64` and the macOS ones
  `arm64`; all of them say `arm64` now ([#7](https://github.com/Le-Syl21/rom2altsound/issues/7)).
  The next releases also carry the Linux archives under their former names, so that installed
  windows and packages still find them.

## 0.10.0 (2026-12-25)

- **The window offers the newer version.** When a release is out, the bottom of the window
  says so; one click downloads it, checks it against GitHub's SHA-256, installs it and
  restarts. The new About window has the project's page and its Discord channel.
- **Long `--only` scenarios.** A scenario built from many sends made a file name longer than the
  file system allows. Its files now get a short, stable name; the manifest keeps the full id.
- **Catalog: three SPIKE 1 games** with their files, calls and loudness: Game of Thrones Pro 1.37,
  KISS LE 1.41 and Whoa Nellie! Big Juicy Melons 1.55. Heavy Metal has no symbol table, and the
  error message says so.

## 0.9.0 (2026-12-04)

- **Stern SPIKE 1.** The sounds of the SPIKE machines of 2014-2018 are read from the set's
  `game` and `image.bin` (zip or folder), without emulation: every stream at its own rate and
  channels, the loops with their points, the game's own call names, the level of the game's
  scripts and the factory volume of its potentiometer. Checked on Ghostbusters Pro 1.17.0:
  sixteen of the pack's files against the game's DAC output in PinMAME, correlation above 0.9999
  and within 0.06 dB on fifteen; the sixteenth (`s0133`) matches too but the game plays it
  1.7 dB lower, not explained (a fader, probably). The other titles, ADPCM and
  programs without symbols are read but flagged in `manifest.json` (`spike1.unverified`).
  VPinball cannot play the pack until a PinMAME reports the calls.
- **Read on three more SPIKE 1 titles**, not yet compared with the game: Game of Thrones Pro
  1.37 (1925 sounds, 18 s), KISS LE 1.41 (855 sounds) and Whoa Nellie! Big Juicy Melons 1.55
  (1526 sounds at 24 kHz). Primus and Pabst Blue Ribbon are not read (their sound data looks
  encrypted), nor Heavy Metal (no script table found); rom2altsound says so.
- A SPIKE 1 set that cannot be read says why, instead of "no sound board on this machine".
- The ROM check reads large files in pieces; a SPIKE 1 image is over 1 GB.

## 0.8.0 (2026-12-02)

- **PinMAME upstream master inside.** The bundled PinMAME follows upstream again: ten of our
  thirteen sound-log changes are merged there now. Upstream brings the ymfm sync with MAME, the
  MC6840 stream and the float mixing option. Our branch keeps the rest: Tabart (L'Hexagone),
  System 3 World Cup and Disco Fever, Stern SAM, the Mr. Game CMOS hard reset, and the BSMT2000
  low-level emulation on by default.
- **Catalog remeasured on that PinMAME.** 745 of the 779 measured sets move by less than 0.5 LU.
  The Alvin G. games (BSMT2000) come up by 6 to 15 LU with the chip's low-level emulation.
  Zankor's German speech set gets the 47 commands the previous run missed. The System 6-7 sets
  write their solenoid-line duplicates as aliases.
- **Inder games extract their own sounds again.** Since a PinMAME change, the Inder machines were
  taken for Spinball's, and all their commands played the background music (Clown: 122 files of
  music instead of its 20 sounds). They are now recognised by their driver.
- The window is on egui 0.38; dependencies updated.

## 0.7.0 (2026-11-24)

- **The extraction engine is a library on crates.io.** `rom2altsound::extract` makes the
  pack of one ROM and returns its sounds (id, name, file, duration, loop points, 16-bit
  samples on demand); a program that embeds it calls `rom2altsound::run_worker_if_requested`
  first thing in `main`, since each extraction runs in copies of the program (PinMAME runs
  one machine per process; the copies carry `ROM2ALTSOUND_WORKER`). The crate ships the
  PinMAME sources it builds. The command line (`cli/`), the window (`gui/`) and the audio
  tagger (`ced/`, its model is too large for crates.io; a library user installs a tagger with
  `rom2altsound::tags::set_tagger`) stay in the repository, and the listening page is the
  `page` feature. The programs, their options and their packs do not change.

## 0.6.0 (2026-11-17)

- **Site: the six games at the reference volume show their level, and sorting puts empty cells last.**
  Godzilla (0.90 prototype), High Roller Casino, Jolly Park, The Lord of the Rings (both) and
  Verne's World were measured but their factory volume could not be, so the catalog keeps their
  figures under `at_reference_volume`; the page now shows them in italics with the reason as a
  tooltip, like the Stern SAM ones and the approximate figures borrowed from another set.
  Sorting by LUFS or by sounds no longer puts the entries without a value first.

- **Catalog: a Pinball 2000 group with no sound flash image of its own takes another revision's
  figures.** The RFM 2.10 r1 to r3 group (`pin2000_50070_0210_sf.rom` not in the collection) is
  given the figures of `rfm_210r4`, the same version, with an "approximate" caveat: the two ship
  different sound flash images.

- **Catalog: a Stern SAM Colored MOD takes its base set's loudness.** A SAM entry is one set, so
  the eight Colored MODs (`avs_170hc`, `mtl_180c`, `smanve_100c`, `st_162c`, `st_162hc`, `twd_156c`,
  `twd_160c`, `xmn_151c`) had no figure although the mod only recolours the DMD. They now carry the
  base set's figures, with a `caveat` saying they are borrowed; a set extracted itself keeps its own.

- **Pinball 2000: the packs get their tracks, with one PinMAME patch (0015, not upstream).** The game's
  PC writes its requests straight to the DCS2 host port, outside the sound command log. Patch 0015
  frames the words (after `ACE1`: track, `FF7F`, channel; the `55xx` commands take one word) and
  logs the track of each request, the pack's id. Seen in the libpinmame harness on Revenge From
  Mars 2.60 and Star Wars Episode I 1.30: 4 and 6 distinct tracks, all in the pack but two silent
  ones. Few requests (attract mode, a few seconds of play), no VPinball table to run AltSound on.
- **Stern SAM: the packs play in VPinball, with one PinMAME patch (0014, not upstream).** SAM
  games play their sounds in their own code, so nothing reached AltSound. Patch 0014 finds, at
  machine init, the routine that plays a sound call (the indexing of the call table, under a
  prologue saving six registers or more: one routine in each of the 393 SAM images of the
  collection), has the AT91 core call back at its first instruction, and logs R0, the call id,
  which is the id of the pack's rows. Measured on real tables in the VPinball bench (coin, start,
  flippers): AC/DC 137 lookups, CSI 91, Big Buck Hunter 82, Family Guy 67, Pirates 83, World Poker
  Tour 29, Wheel of Fortune 222, Shrek 29, Indiana Jones 148, NBA 78, every one found; the four
  firmware generations are covered, and the Simpsons Kooky Carnival (`scarn200`, a ticket
  redemption machine whose left flipper key is the coin) 234 lookups, every one found. `docs/pinmame-patches`:
  0014; the notes of the SAM packs no longer say they cannot play.
- **Simpsons Kooky Carnival (scarn103, scarn105, scarn200, scarn9nj): the call table is found.**
  The sound call table of this firmware points to its sample lists with addresses of the first MB as
  the program copies it to address 0 (`0x000xxxxx`), not `0x04xxxxxx`: `find_call_table` did not
  recognise it, so these four sets had streams but no call, and an empty AltSound pack (the only
  four of the 393 SAM sets in that case). It accepts both now: `scarn200` goes from 0 to 79 calls
  (78 with a row, 148 rows); in the VPinball bench the table looks up calls `0D` and `14`, 234 lookups, all found.
- **Brave Team and Canasta '86 need no patch**: PinMAME master (#813) logs the pointer their
  sound routines store. Measured in the bench with the real tables: 97 and 76 lookups, all found.
- **Mr. Game (dakar, motrshow, macattck, wcup90): the games start and the pack is looked up in
  VPinball, with two PinMAME patches.** Patch 0012 (`mrgame.c`, not upstream): with no nvram file
  the ROM finds a bad CMOS checksum and loops in an error state (display code `1E`, waiting for
  Start) unless the operator switch CPU SW1-1 is read "off" on its first read, the hard reset; the
  first read now answers it, so `dakar` and `motrshow`, which showed no lamp and no solenoid in
  PinMAME 3.6 and in master alike, start from a fresh nvram. Patch 0013 logs the command the 68000
  writes to the sound latch (7 low bits, once, on the edge that fires the NMI). Measured on the
  real "JP's Motor Show" table in the VPinball bench: 56 lookups found in one game, one miss
  (`6F`, no sound in the pack). `docs/vpx_playback.json`: MRGAME has its own reason, the unused
  `unlogged` one is gone.

- **Orbit 1 and Winter Sports measured in VPinball (no code change).** Scripted bench, shell
  tables, 10.8.1-6577 with the patched PinMAME: Orbit 1 (Hankin, patch 0002) 52 lookups found,
  only the row-less nibble `0000` failed, 9 of its 12 rows reached; Winter Sports and its
  free-play set (ZAC1311, patch 0006) 328 and 432 lookups, all found, none failed. Documented in
  the Hankin and Zaccaria family sections and `docs/pinmame-patches/README.md`.


- **Capcom (CAPCOMS): the pack is looked up in VPinball, with a PinMAME patch.** The game's 68306
  sends its sound messages over a serial line straight to the board (`send_data_to_8752`), so the
  sound command log never saw them. Patch 0008 (`capcoms.c`, not upstream) logs the sample number of
  each `DA 04 07 vv nnnn` (`06` loops), which is the pack's id. Measured in VPinball 10.8.1-6577
  with scripted switches: Pinball Magic 64 lookups (33 ids), Big Bang Bar 95 (56), Breakshot 194
  (41), Flipper Football 109 (33), Airborne 98 (46), all found, none failed; Kingpin plays too little
  from switches alone. `docs/vpx_playback.json`: `CAPCOMS` is `raw` (plays only with the patch).
  Not verified: the audio itself. The family notes also record that a table script's coin and
  start are switches `1` and `7`, not `91`/`97`.
- **Playmatic Zira (PLAYZ): logged in PinMAME, measured in VPinball.** The game drives the
  board's three command lines through `sndbrd_ctrl_w`, which never reached AltSound. Patch
  `0009` (`play.c`, not upstream) logs each new non-idle value of the lines (`10`..`70`), the
  pack's ids; the board still gets every write. Measured in 10.8.1-6577 with `zira`: 0 lookups
  before, 301 found (`30` `40` `60`) after, the 343 misses being `10` `20` `50`, which the pack
  has no row for. `docs/vpx_playback.json`: `PLAYZ` is now `raw`.
- **Spinball and Inder: one PinMAME patch (0010) so AltSound receives the sound commands,
  measured in VPinball.** These machines write the sound board's command latch from the game
  program (`spinb.c` `soundbd_w`, `inder.c` `snd_w` and `snd2_w`), never through PinMAME's sound
  command log, so no lookup was ever made. The patch (not upstream) logs the byte the game
  writes to the latch, once, when it changes to a value with bit 7 set (the game rewrites the
  latch every pass and `00` only releases it; Lap By Lap's NMI board logs each write): the pack's
  ids, so no pack change. Measured in VPinball 10.8.1-6577 (scripted table shells, a test pack
  with every id): 0 lookups before; after, `jolypark` 132 of 132 found, `bushidoa`, `metalman`
  3 of 3, `ind250cc` 7 of 7, `lapbylap` 5 of 5. No game ever started (Start did not take), so
  only the coin, attract mode, volume steps and stops were seen; the audio was not listened to.
  Brave Team and Canasta '86 (the game's own code makes the sounds, ids are ROM addresses of
  its routines) have no patch: judged infeasible for now, documented in the family notes.
  `docs/vpx_playback.json`: `SPINB` keeps its own reason, rewritten to say what plays.
- **Tecnoplay Scramble (TECHNO): one PinMAME patch, measured in VPinball.** The game writes each
  sound command as a pair of bytes (`28 A8`, or `FE BE` for a TMS7000 sample) and `3F BF` between
  commands, and PinMAME logged every write: AltSound looked a command up twice, in two forms, plus
  ids with no row. Patch `0011` (`zac.c`, not upstream) logs a pair once, as its first byte, and
  nothing for the idle pair. The pack is unchanged (it already has a row for each byte). Measured in
  VPinball 10.8.1-6577 on `scram_tp`: 43 lookups, 34 found, 9 missed before; 20 of 20 found after.
  `docs/vpx_playback.json`: `TECHNO` is `raw` (it plays only with the patch), and the unused
  `partial` reason is gone.
- **World Cup and Disco Fever (System 3): one PinMAME patch for both, measured in VPinball.**
  Both boards start their sound program on a rising edge of CB1, from the data lines or from
  the control line (solenoid 7 on World Cup raises it with no data write at all), and decide
  from the byte, Sound Dip 2 and a flag in their RAM what to play. PinMAME logged the raw
  data writes, never the control line, so no pack row was ever looked up. Patch 0007
  (`wmssnd.c`, not upstream) logs, at each edge, the id of the sound the program plays: exactly
  the pack's ids, so there are no alias rows and no pack change, and the ids follow the DIP
  (World Cup's `5E` `5D` `5B` are the direct routines with the dip off, the pitches `405E`
  `405D` `405B` with it on; Disco Fever's numbered sounds exist only with it off). Measured in
  VPinball 10.8.1-6577, DIP off then on: World Cup 160 of 160 lookups found, Disco Fever 57 of
  57; the tool's sweep logs each of the 16 and 24 sounds' own id. `docs/vpx_playback.json`: both `raw` (they play only with the patch). Also fixed:
  `pack_aliases` asked the sound board for its sub-type after the board was gone, so the
  solenoid-line rows (`0x2E`, `0x6E`...) were written for every System 3-7 board, World Cup,
  Disco Fever and Thunderball included; it now uses the sub-type read while the board lives.
- **Zaccaria 1311 (Future World, House of Diamonds, Winter Sports): a pack is generated.**
  The board has no command, so board 0 stands for the four tone lines the game raises as
  solenoids 21 to 24 (`gamesound::zac1311`, `Request::Tones`): the 15 combinations of lines are
  recorded with the game CPU halted, ids `0001`..`000F` (the set of lines on), plus a silent row
  `0000` (`Aliases::ToneLines`), all on channel 0. They were "not applicable" before. In
  VPinball the pack plays only with a PinMAME change (`docs/pinmame-patches/0006`, not upstream)
  that logs the set of lines on: measured in 10.8.1-6577, 0 lookups before, 228 (`futurwld`)
  and 212 (`hod`) found, none failed, after.

- **Sahara Love: the sound DIP alias rows are gone.** Measured in a script-driven table:
  the byte PinMAME logs carries no DIP bits (`core_getDip(3) & 0x90` is always 0 on this
  game, whose sound DIPs are bank 3 bits 0-3), so the `0x10|xx`, `0x80|xx` and `0x90|xx` rows
  never matched. **L'Hexagone** gets alias rows for the switches that share a routine and
  the chime lines (`switch_routine_aliases`).

## 0.5.0 (2026-11-06)

- **PinMAME changes for the "raw" families, written and measured (not upstream).** Five small
  patches (`docs/pinmame-patches/`) make PinMAME log one command per command for Hankin, Baby
  Pac-Man/Granny (BY45BP), Game Plan MSU-3, Playmatic Cerberus and Tabart L'Hexagone. With them
  and a table script driving the game in VPinball 10.8.1-6577, the lookups hit the packs'
  ids. These families still do not play in VPinball builds that lack the patches, so
  `docs/vpx_playback.json` is unchanged. Tabart L'Hexagone also gets alias rows, one per
  switch of a sound routine (`Aliases::SwitchRoutines`), as the patched PinMAME logs the
  switch that closed.
- **Hankin in VPinball master: measured, not fixable in the pack.** Played `empsback` in
  10.8.1-6577: every command AltSound looks up is a nibble `00`..`0F`, but PinMAME's `by35.c`
  logs every write of the shared solenoid/sound lines (the HNK board has no `sndCmdMode`), so
  the idle `0F` alone is 9701 of 10385 lookups and solenoid pulses hit real rows. No row or
  alias can separate them; the fix is logging the nibble on the `CA2` strobe in PinMAME.
  Documented in the Hankin section, the family stays `partial`.
- **Playmatic Cerberus (PLAY3) measured in VPinball, and it cannot play.** PinMAME logs the
  3-bit value of every lamp write without the strobe (349 000 lookups in 4 minutes, mostly
  `0000` and `0001`, none matching the pack's two-nibble ids), so no row can cover it: the
  family notes say so (`docs/vpx_playback.json` keeps it `partial`). Nothing in the packs
  changed.
- **Baby Pac-Man and Game Plan MSU-3 packs cannot be made to play by extra rows.** Measured
  in VPinball 10.8.1-6577: PinMAME logs each 4-bit nibble of a command, so AltSound looks up
  `0008`, `0001`... and a one-byte row cannot be keyed on a pair. The family notes now say
  what PinMAME would have to log instead. No change to the packs.
- **System 3 to 7 packs also carry the ids AltSound looks up.** The game writes the
  inverted solenoid byte to the sound board, so what PinMAME logs keeps bits 5-7 as the
  solenoid lines leave them (bk_l4: `2C` for the command `0C`) while the board reads the
  low five bits. Each row `xx` now has seven more rows `0x20|xx` ... `0xE0|xx` with the same
  file (210 rows on bk_l4), as is done for Whitestar and System 11. Played in VPinball
  10.8.1-6577 on Black Knight and Contact.
- **Sahara Love packs carry the ids AltSound looks up.** PinMAME logs the sound lines the
  game writes with the two sound DIPs in bits 4 and 7 (gts1.c `snd_w`), while the pack's
  ids are the lines alone. Each row `xx` now has three more rows, `0x10|xx`, `0x80|xx` and
  `0x90|xx`, with the same file (84 rows on sahalove). Read in the code, not played: no
  Sahara Love table. L'Hexagone's pack still cannot play (VPinball 10.8.1-6577 looks up
  `0050`, `0010` and `0058`: line states, not the switch numbers the pack is keyed by).
- **A small audio tagger names and types the sounds nobody named.** CED (the "tiny" model,
  Apache-2.0, trained on AudioSet, 6 MB in the program, pure Rust with tract, so the same
  file gets the same tags on every machine) gives each sound its most probable classes.
  `manifest.json` keeps the top five and the Music and Speech scores in `ced`; a sound with
  no name is called `Sound 2F ~Speech (1.3 s)` in altsound.csv (the `~` says it is a guess),
  and a sound whose name says nothing about its kind gets its g-sound.csv TYPE from the
  tags: a voice is a `callout`, a sound that loops or lasts 20 s or more is `music`, the
  rest `sfx`. Names from `--names` and the markers in a name (`Music:`, `VOX:`, quotes)
  win over the tagger. The tags are a guess: on Fathom and Sorcerer's Lair the voices are
  found, the short effects are the uncertain ones. The listening page shows what the tagger
  heard (`~Speech`, muted) where a sound has no name, and its Type column is a menu
  (music, voice, effect) set from the pack: choosing a type writes the marker in the
  sound's name (`Music: `, `VOX: `, `SFX: `, the ones `--names` already reads), so Export
  names, Send names and `rom2altsound names` carry it; `SFX:` is new, for an effect the
  tagger would take for something else.
- **PinMAME's sounds.dat is no longer a source of anything.** Its ids can be wrong (Fathom
  and 16 other BYSNT/BY56 sets list `0604` where `06` was meant, which played a spurious
  duplicate of 06 and 04), and playing its section first, the sweep's extras after, made a
  result depend on the board's state carried over between commands. Every board now plays
  its own command space as one list in natural order (DCS: the ROM's track catalog; a
  game-driven board: the game's own sound layer), the commands after which a board plays
  nothing more (`BOARD_KILLERS`) still last. The stops of DCS and WPCS are in
  `BUILTIN_STOPS` (`00 00`). Sounds are named `Sound 06 (loop)` until `--names` says
  otherwise; `sounds_dat_name` stays in the manifest as the previous name (empty). The
  extraction's `--sounds-dat` is accepted and ignored. `rom2altsound sounds-dat` writes
  its file from the measurements alone (PinMAME's file is no longer copied into it; give
  one with `--sounds-dat` to start from it). Reports of earlier versions keep their
  names, which `sounds-dat` does not take.
- **Replacements keep their place against the ROM's sound when its level changes.**
  `replacements.csv` gets two columns: LUFS (the replacement file's loudness at GAIN 100,
  measured by the page, or by `rom2altsound replace --file` for a WAV file) and OFFSET (dB
  above the ROM's sound, 0 when matched). A new extraction whose ROM sound has another
  `level_lufs` (a PinMAME update such as the DAC change b022a0b) sets GAIN again to keep
  that OFFSET, and says which GAINs changed. Older records (four columns) still read;
  without LUFS and OFFSET a row keeps its GAIN. The page also uses the stored LUFS when its
  dialog is opened again: "Match the ROM's loudness" and the loudness comparison work
  without picking the file again.

## 0.4.0 (2026-10-16)

Replacement sounds: the pack made from the ROM stays as it is, and you replace its sounds
one at a time with your own files, from the listening page (⇄), the window or the command
line, at the ROM's loudness, without ever losing the ROM's sound. And the window's log no
longer jumps.

- **Replacement sounds: your own files instead of the ROM's, one sound at a time.** The
  pack made from the ROM stays as extracted; the user's files go in the pack's `replace/`
  folder and `replacements.csv` (`ID,FNAME,GAIN,SOURCE`) says which sound plays which file
  at which GAIN. altsound.csv and g-sound.csv follow it: only FNAME and GAIN of the sound's
  rows change (its copies under other ids included: the Whitestar `0xFDxx` rows, the
  System 11 board 1 rows `0x00xx`), and a sound taken off the list gets the ROM's file back
  at GAIN 100. Checked with libaltsound's own player: `replace/...` plays.
  - **The listening page has a ⇄ button on each row** (key `r`): pick a WAV, OGG, MP3 or
    FLAC file, listen to it against the ROM's sound (A, B, A/B at the same position, looped
    or not), set its volume. The page measures the file as rom2altsound measures the ROM's
    sounds (BS.1770 loudness, a mono file as two channels, true peak) and proposes the same
    loudness: a louder file is lowered by GAIN; a quieter one is first raised to its maximum
    (-1 dBTP) into a 16-bit WAV copy, since AltSound's GAIN only lowers. Ogg Opus (which
    AltSound cannot play) and other formats the browser reads are saved as WAV. ⇄ without a
    file changes only the volume of the ROM's sound. Rows are marked "replaced" or "volume
    N%", and "Changed only" filters them; the main player plays them at their GAIN.
  - **Saving from the page, without a server**: in Chrome and Edge, "Save in the pack
    folder..." (File System Access) writes each change into the folder (the files,
    replacements.csv, both CSVs and the page's own data). Other browsers keep the changes
    in IndexedDB and "Download changes" saves a `<rom>-replacements.zip`, applied by
    `rom2altsound replace <folder> --apply <zip>` or the window's new "Apply page
    changes..." button (which finds the ROM's pack folder from the zip).
  - **`rom2altsound replace <folder>`**: `--id ID --file F [--gain N]`, `--id ID --gain N`
    (volume only), `--revert ID`, `--revert-all`, `--apply ZIP`; alone, it applies
    replacements.csv again after a hand edit. Files no longer listed are removed from
    `replace/`.
  - **A new extraction into the folder keeps the replacements**: `replace/` and
    replacements.csv are applied to the new CSVs; sounds the new pack lacks, and files
    missing from `replace/`, are reported (those rows play the ROM's file) and kept in the
    record.
  - The page test (`tools/html-test`) now also runs WebKit, and replaces a sound with the
    ROM's own file (the page must measure it as loud as the manifest says), with a copy
    20 dB quieter (raised, then lowered to the same loudness), changes a volume and saves:
    into a folder in Chromium, as a zip in Firefox and WebKit.
- **The window's log stays still while ROMs run.** Each log line is one row (long ones
  scroll sideways) of the real row height, in a column of stable width: in "every ROM"
  mode, wrapped `[rom]` lines made the log jump at each new line.

## 0.3.0 (2026-10-15)

Every sound of every supported ROM, from silence, at the game's own volume: a whole-catalog
run (1239 sets, 1210 packs and 29 not applicable, no failure and no file left playing over
another) with every board fix it took, a catalog (`catalog.json`, release asset) with each
sound ROM's status and factory loudness, a `sounds.dat` for PinMAME's sound command mode,
`--progress json` for front ends, and "Send names" on the listening page for a shared
naming of sounds.

- **The listening page can share its names: "Send names".** Next to Export names, it sends
  the same `names.csv` (one function builds both) to the public, write-only drop of the
  shared naming of sounds, as `sound_dat/<rom>/<sound_rom_id>/<YYYY-MM-DD>_<hh-mm-ss>.csv`
  (UTC), by an HTTP PUT that works from a page opened from disk (`file://`). Opt-in only:
  a confirmation says the names are shared publicly under CC0 (public domain) and that
  nothing else is sent. Disabled when the pack has no sound ROM id or no name was typed;
  on failure the page suggests Export names and sending the file another way. The page
  data carries the upload folder (`names_upload`); the README has a "Sharing your names"
  section in both languages.
- **A board still playing after a reset gets a power cycle.** When the wait after a board
  reset does not end in silence, the boards reset by their CPUs' reset line are reset once
  more with every sound chip (`shim_reset_sound_chips`, now with the YM3812 and the
  MSM6295's voices) and with the audio CPUs' RAM put back to its power-on content
  (`shim_power_on_audio_ram`, saved at machine start), then waited for again; only if
  that fails is the next file flagged not clean. The manifest counts them,
  `board_power_cycles`. A CPU reset leaves a chip's registers and the program's RAM as
  they were: Skateball's Sounds Plus program clears its AY-3-8910 when a command comes,
  not at its reset, and its `06` background (entry 2; its stop, entry 1, cannot be
  reached with one byte) played on over the reset; A.G. Soccer-Ball 0.7 kept a hum after
  each reset that cut one of its music loops. Measured on full runs: skatebll 2 not clean
  to 0 (28 sounds as before), agsocc07 12 to 0 (203 commands with sound instead of 206:
  `9E`, `9F`, `A0` were only the hum), and the System 80B generation 1 sets rock 4 to 0
  (`7F` was a music left over), arena 1 to 0, sprbreak 1 to 0 (`30` was the music of `2F`
  left over). Runs where every reset ended in silence are unchanged (viking, frontier,
  raven, agsoccer: the same files).
- **`mbossy` is not applicable.** Mike Bossy's game ROMs were never dumped, and its
  sound program takes its command on the upper four lines of the MSU-1's PIA port B
  (`3D53`: the byte `AND F0` looked up in its table at `3011`), which PinMAME's board holds
  high (`gpsm_data_w`: `F0 | nibble`): every command it can be sent is the table's no-op.
  The catalog run wrote 1 file of 15, not from silence.
- **Road Kings (`rdkng_l4`) extracts from silence: its System 11C stop is `00`.** On its
  11C program (`road_u4.l1`, no other game has it) `20`, the 11C stop, starts a music that
  never ends, and the board reset after each failed stop left the YM2151 playing: all 510
  files of the catalog run started over it (566 board resets). A sweep of all 256 bytes as
  the stop after the music `0x0120` found `00` (what the game sends the board at
  power-up) and `03` silent within 0.5 s; the stop is now `00` there
  (`WMSS11C_GAME_STOPS`). The other System 11 sets keep `20`.
- **Scramble (`scram_tp`): every sound from silence, with PinMAME's fix.** The board
  asserts the TMS7000's INT1 for each command with bit 6 clear and never released it;
  since INT1 became level sensitive (vpinball/pinmame#721) the TMS7000 took the command
  again after every RETI, so from `0x42` on its sample played for good, under every later
  file, and a board reset did not stop it (120 of 239 files flagged not clean, several
  cut at 120 s). PinMAME now releases the line when the TMS7000 takes it (`HOLD_LINE`,
  `gts80s.c`): `0x42` is a 3.6 s sample instead of 120 s, and the full run writes 237
  files, none flagged not clean (24 cut at 120 s instead of 66).
- **`s80tst` is not applicable.** The System 80 test fixture's sound ROMs hold a test
  program that plays the same sequence from power-on and after every reset, whatever the
  command: its 63 files were all the same 120 s, none from silence.
- **Surf 'n Safari (`surfnsaf`) extracts: the board reset puts back a ROM with a latch
  inside it.** The reset restores the audio CPUs' program ROM as loaded, since PinMAME
  stores a write to an unmapped address into the ROM, but it left out every ROM range a
  write handler overlaps, so Gottlieb's System 3 and System 80B (generations 2 and 3)
  Y-CPU, whose control latch at `A000` sits in its `8000`-`FFFF` ROM, was never guarded.
  surfnsaf's program wrote 112 bytes over it during the swept `FA`; `FB` to `FE` then
  played from the damaged program, and by the retried `03` its YM2151 write routine sent
  every register write to the address port (`9100`, the `ORA #$80` that selects the data
  port, had become `AND #$80`): the reset no longer silenced the notes it had left on, and
  the run gave up after 3 board resets. A ROM range is now guarded in pieces around the
  handlers inside it (`shim_save_audio_roms`): surfnsaf runs through (160 files, 0 not
  clean, 1 reset that put back the ROM), `FB`, `FC` and `FE` 3.2 to 4.7 LU louder and `FD`
  a 120 s music where it stopped at 3.6 s. cactjack and smb (`--limit 40`) and rock
  (`--limit 4`) give byte-identical files.

- **Rolling Stones (`rollston`) extracts: its Sounds Plus -51 stop is `1D`.** On its
  program `1E`, the -51 stop, runs entry 1, which turns the background sound on ($12F8):
  every stop started a background that never ends, each command needed a board reset, and
  the retry pass gave up after 3 in a row. Its background off is entry 2 (`1D`, $1304).
  The -51 stop is now the game's own where its program has another one
  (`BY51_GAME_STOPS`, read in the six programs): rollston `1D` (30 sounds of 32, 0 board
  resets), mystic `1B`, ngndshkr, futurspa and hotdoggn `19`, slbmania `10`, with their
  clones. Those five gave the same sounds, without the one board reset their background
  needed; mystic's `1B`, a 0.07 s blip before, is now the stop. vikingb, frontier (`1E`),
  xenon and eballdlx are unchanged.
- **`--progress json`: every ROM's progress for a front end (VPin Studio).** One JSON
  object per line on stdout, flushed per line and never mixed between ROMs running side by
  side (`--jobs`): `start`, `cold-boot`, `boot`, `sam`, `record` (`pass`, `done` of
  `total`, the command's `id` and `name`), `pack`, then `done` with `status` (`ok`,
  `failed` with `error`, `not_applicable` with `reason`), `written`, `out`, `secs`
  (`skipped` under `--skip-done`), and a last `{"stage":"all_done","ok":N,"failed":N,
  "not_applicable":N}`. The steps are the window program's own (each ROM's process writes
  them to a file the parent reads back); the other messages go to stderr and each ROM's
  log to its `rom2altsound.log`, also with `--jobs 1`. The format: README, "Usage".
- **`rctycnl` is not applicable instead of a crash.** PinMAME's definition of the Spanish
  RollerCoaster Tycoon 7.02 lists no sound ROM (segames.c leaves out the `RCT_SND` its
  sibling sets list), so its sound 6809 has no region and the cold boot died of a SIGSEGV
  at the CPU's reset. A set whose machine has a sound CPU and no sound ROM at all is now
  `not_applicable` (`catalog::driver_not_applicable`); its sounds are rctycn's.
- **`rom2altsound sounds-dat`: a PinMAME sounds.dat from the extraction reports.**
  `--manifests <runs>` (repeatable, as `catalog`), `--names <file|dir>` (names files),
  `--sounds-dat` (the file to start from, PinMAME's by default), `--out`. PinMAME's file is
  written unchanged (every line kept), then one section per game measured, sorted, with
  one entry per command that produced a sound: the bytes PinMAME's commander sends one
  every 4 frames through `sndbrd_manCmd` (snd_cmd.c `playCmd`), framed as the extraction
  frames them (System 3-7 between idle `FF`, Gottlieb followed by `00`, Zaccaria strobed,
  (board, byte) pairs on two-board machines), and WPCS single bytes as `00 xx` (the board
  takes pairs, `SNDBRD_DOUBLECMD`; on cftbl_l4, `00 30` and `30` record the same sound
  within 0.01 LU). A clone gets a section only for what its parent's does not give it,
  since the commander reads every heading that starts with the game's name or its
  parent's; for the same reason an entry another game would read too, without listing it,
  is held back (`amazonh2:` is also read by `amazonh`). Names: sounds.dat's, else the names
  files', else `Sound 2A (3.2 s)` / `(loop)` / `(120+ s)`. The output is read back as
  PinMAME reads it (lowercase hex only, 100-byte lines, an empty line ends a section), which
  also writes again, in a form it reads, the upstream entries it never loaded for a
  command that played (uppercase hex as in lotr's section, elvis's 247 entries
  after its 113-character line). Left out: game-driven boards,
  Stern SAM, Pinball 2000 (16-bit words), Tabart, Baby Pac-Man's board, the Sounds Plus
  -56 / -51N nibbles, World Cup's and Disco Fever's control line.
- **The catalog becomes the loudness reference: every entry's average loudness at the
  factory volume, and its coverage.** `rom2altsound catalog --manifests <runs>` reads the
  `manifest.json` of extraction runs (and the `factory-boot.json` of `--boot-only` runs):
  each entry gets `loudness` (`lufs`, the R128 integrated loudness of every written file
  back to back, the main figure; `lufs_excluding_loops`, `median_file_lufs`,
  `true_peak_dbtp`, seconds, files, the factory volume the files are at and where it comes
  from, the run's tool version and settings, `current`) and `coverage` (where the command
  list came from, how many commands, written, and the reason for every one not written);
  each set gets its factory volume, and a set whose factory volume differs from its
  entry's measured set gets its own figures, or a null `lufs` saying it was not extracted.
  `--plan <dir>` writes the set lists of a whole-catalog run (`measure.txt`, `boot.txt`,
  `differs.txt`). The site shows a LUFS column. The format: [docs/catalog.md](docs/catalog.md).
- **Stern SAM is not given a loudness.** Measured in a started game in PinMAME (acd_168h:
  coins, Start, the ball in the shooter lane), the output is a music bed at -13.1 LUFS where
  the pack's files read -11.3 LUFS together at the same factory attenuation, and a coin
  sound plays 6.6 dB below its file: the static decode leaves out the game's bus levels and
  mix. The catalog keeps the static figures apart (`static_decode`) and leaves `lufs` null,
  with a caveat; the SAM manifest says so too (`loudness.in_game`).
- **Every command of the board, also where sounds.dat has a section.** The sweep now runs
  after the section's named commands on every board but DCS (which already adds its ROM
  track catalog): Funhouse gets its `7A xx` bank, Twilight Zone, Creature and Doctor Who the
  commands their sections leave out, Earthshaker and Firepower their whole command space
  (Firepower's `001F` is the swept `00`: played once), the DE3S games (155 sets) the
  two-byte space. **DE3S**: the sweep is `FC xx`, `FD xx` and `FE 30`..`FF` (717
  commands; `FC FC`, `FD FD`, `FE FE` never reach the board, whose queue drops a repeated
  byte; measured on lotr: `FD xx`, `FF xx` and `xx` alone play the same sound, `FE 00`..`0F`
  nothing). **Whitestar**: `FE 30`..`FB` is a second bank of sounds (monopoly: 121 of
  them play, none a twin of its single byte), now swept after `01`..`FB` (`FE FC`..`FF`
  left the board silent for good in the pilot).
- **Coverage in every manifest**: `coverage` (`sources` with their sizes, `expected`,
  `tried`, `with_sound`, `written`, and `not_written` by reason: `silent`, `blip`,
  `stop_command`, `volume_command`, `undumped_sample_rom`, `empty_after_trimming`,
  `not_tried`; Stern SAM: the calls of its call table), and `measurement` (the tool, its
  version, the measurement method number and the settings the figures depend on).
- **A board that dies in emulation no longer passes for silence.** lotr's AT91 plays
  nothing more after `FC85` ("thunk sound") or `FC96` ("thwak"), board reset or not: the
  first full DE3S run wrote 108 sounds, none after `FC85`. Such commands now go last, after
  every other pass, and a board whose files all come out silent when played again at the
  factory volume is reported (`coverage.board_dead`, its later commands counted
  `board_dead`); its files stay at the reference volume, and the catalog gives no `lufs` to
  a set whose files are not at the factory volume (`at_reference_volume`).
- **Spinball (jolypark, vrnwrld): not the game's level.** The tool steps the volume back up
  to PinMAME's power-on level after the game's boot steps it down; in attract mode PinMAME
  plays jolypark's music 32.5 dB below the file. The manifest says so (`recorded_volume`)
  and the catalog gives them no `lufs`. GTS80B (badgirls) and GTS3 (cueball), checked the
  same way in a game, play at their files' level.
- **Not applicable instead of FAILED**: `sam_iv`, `mideartp`, `tts_l1`, `tts_l2`,
  `bstrk_l1`, `tstrk_l1`, `xforce` (without `--sound-rom-from`) and the `sam1_flashb_*`
  boot flashes end with a manifest saying why there is nothing to extract, and exit 0; the
  catalog marks them, and the entries without a sound board, `not_applicable`.
- **Whole-catalog runs**: `--drop-audio` deletes each ROM's WAV files once it is done
  (keeping the manifest, the CSVs and the boot reports), `--skip-done` skips the ROMs whose
  folder holds a current result (resumable runs), `--boot-only` reads a set's factory
  volume (cold boot, warm boot, stop before the first sound; `factory-boot.json`).
  `rom2altsound loudness <wav>` measures a recording as the manifests do.

- **Stern SAM: the older firmware's sounds (246 sets gave none).** The script interpreter
  is an array of handlers indexed by the opcode, and the older firmware numbers the same
  handlers differently: read in each generation's program, there are four (17 handlers,
  the latest; 15: `08` starts a stream instead of `0a`, `07` ramps instead of `09`; 14: no
  marker either; and an early 14 with the routing at `0b` and a script header `04`). Each
  image's numbering is found from its scripts (the one under which they read cleanly), and
  on all 375 images with sound data it is the one of the handler array in the program. 217
  sets (World Poker Tour 1.11 on, Pirates, Family Guy, Wheel of Fortune, Indiana Jones,
  Batman, CSI, NBA, Shrek, 24, Big Buck Hunter and the older Spider-Man, TRON,
  Transformers and Iron Man) decoded 0 streams and reported OK, Avatar 1.x and Rolling
  Stones (9 sets) only a few music scripts misread as loops with no stream in them; World
  Poker Tour 1.03-1.09 and Simpsons Kooky Carnival 9nj / 1.03 (20 sets) failed with "no SAM
  sample directory found". Sets read right: 129 to 375 of 375 (the 5 boot flashes have no
  sound data); call
  tables read: 179,536 to 190,277 calls. trn_150: 1100 files (0 before), 1097 identical to
  trn_174's, 265 of its 270 calls play the same audio in 1.74; fg_1200af 1529; wpt_106a
  1110. A directory whose scripts start no stream is now an error, and fewer than half of
  the scripts reading cleanly a warning. The operand counts are now the program's own
  (from AC/DC 1.68 on the handler array holds them): `03` has none, `0b` stops the voices
  of its mask (1 operand, it no longer ends the parse), `0c` has 2; acd_168h's files are
  byte-identical. The catalog gives each SAM entry its `streams` and `opcodes` layout.

- **Spinball / Inder (SPINB, 27 sets): every set now extracts, each sound from silence.**
  Read in the sound programs (and in Corsario's game program for how it sends): Inder's
  MSM5205 boards poll their latch as Spinball's do (a byte counts while its bit 7 is set,
  then `00`), but the single-CPU programs (Moon Light, Clown, Corsario, Mundial 90, Atleta,
  250 c.c.) play their background music whenever bit 7 is clear: every file was that music
  (40 of 40, none from silence). Commands now go out as `8x 00`, `80`..`BF`, stop `CF` (the
  music stop of every program, no effect anywhere; `8F` is Metal Man's effect `0F`), and a
  hook on the sound CPU's latch read answers `CF` when the program has nothing to play, so
  each effect ends in silence (`8C` still records the background music). moonlght 18,
  pinclown 20, corsario 22, mundial 19, atleta 25, ind250cc 19, larana 12 (0 before),
  metalman 38 (0 before) of 40: every command each program has. Lap By Lap: `00`..`1E`
  (its program reads 5 bits), stop `1F` instead of `00` (an effect): 20 of 31. Brave Team
  and Canasta '86, which start no sound board (the game CPU writes its SN76489 or AY8910),
  are game-driven: their start routines are read in the program, brvteam 16 of 16, canasta
  15 of 16 (both failed before). Gun Shot, which keeps no nvram, failed its factory boot
  (waiting for an nvram it never writes): a machine without an NVRAM handler now skips the
  cold boot (10 of 40, its 10 commands). Bushido's 31 of 40 are all its commands (its
  programs take `81`..`A0` only). The packs still cannot play in VPinball: neither line
  goes through PinMAME's sound command log (the docs said the Inder ones did).
- **Stern SB-300 with speech (ST300V: Flight 2000, Free Fall, Lightning, Split Second,
  Catacomb, Orbitor 1): the effects and the game's own speech.** These games are now
  game-driven like the SB-300: the scripts of their interrupt's interpreter (F on Flight
  2000, E on the others) are the sounds, and the same scripts say the words (one-byte ops
  `80`..`BF` a word, `40`..`7F` speed and volume, after a speech frame op). Every speech op
  tests the game's speech switch, S17 (its RAM copy, `$28` bit 0), which PinMAME's default
  DIPs leave off: with them these games say nothing. The tool sets it for each speech script
  only (with it on all the time, Orbitor 1's attract mode speaks without end) and clears it
  once the script pointer leaves the script. The thread instruction `59` that asks for a
  speech script is read too, and the speech ROM's words that no script says go out alone,
  after the scripts' speed and volume. The old sweep `40`..`7F` sent all 64 word numbers:
  past the end of the speech ROM's word table they said noise (the clipped words, up to
  +2.6 dBFS); the table is now read and only its words are sent. 296 of 312 sounds on the
  six games, every file from silence (0.2.6: Flight 2000 and Free Fall's words only).
- **Williams World Cup and Disco Fever (System 3): every sound once.** Their sound programs
  were read: Disco Fever has 15 numbered sounds, a priority decoder of five (the repeats
  of the old sweep) and four more after its control line (`s67s_ctrl_w`, solenoid 5);
  World Cup one sound on data bit 6, four routines, ten pitches after a prefix byte (`40`)
  and one on its control line (solenoid 7). In a command for these boards, `80` is now a
  pulse of the control line (data bit 7 never reaches them), and their Sound Dip 2 is
  turned off after the boot: with it on (PinMAME's default) Disco Fever's numbered sounds
  and World Cup's four routines cannot play. disco_l1 24 of 24, wldcp_l1 16 of 16, all
  different, all from silence (0.2.6: few distinct, all alike).
- **Tabart's L'Hexagone: its switch sounds.** Its board takes no command: its program plays
  on the playfield switches it reads itself and on the chime lines. The tool now leaves
  the game running, turns both sound DIPs off (no tune), and closes each switch of its
  table, and the 10's chime line with the outhole closed: 14 of 15 sounds, from silence
  (0.2.6: a raw sweep, mostly the same held sound). PinMAME returned the switch returns
  as they are where the board reads them inverted, so every open switch looked closed:
  fixed in rom2altsound's PinMAME (the fork's `bsmt2000-lle`, branch
  `tabart-switch-returns`); with it the board is silent at boot.
- `rom2altsound`'s game-driven layer can now set DIP switches, close playfield switches,
  write the sound lines and set bits in the game's RAM (`gamesound::Request`).

## 0.2.6 (2026-10-10)

- **Tecnoplay (Space Team, X Force): the tunes have their melody and the effects play.**
  Disassembling Space Team's whole sound program found three wrong instructions in PinMAME's
  TMS7000 core (`SUB`/`SBB` operands reversed and the borrow inverted, `XCHB Rn`, `DJNZ`
  changing the flags): the `80`..`FF` effects went to the wrong Y8950 registers (and often
  wedged the board) and no tune keyed a melodic note (drums only); the game never sent a
  command, since PinMAME returned 0 for the board's READY bit at `0x15800`; and `40`..`7F`
  played the sound program's own code as audio (the sample ROMs sit in a banked window and
  were never dumped). rom2altsound's PinMAME (the fork's `bsmt2000-lle` branch, 6987a2a:
  upstream ea68ca7, the BSMT2000 LLE, and merges of our open pull requests
  [vpinball/pinmame#729](https://github.com/vpinball/pinmame/pull/729) (banked sample ROMs,
  silent without a dump), [#730](https://github.com/vpinball/pinmame/pull/730) (the core) and
  [#731](https://github.com/vpinball/pinmame/pull/731) (READY)) carries the fixes until they
  are merged. Space Team, full sweep: 173 of 255 commands with sound, 172 files, all from
  silence (0.2.5: 109, drums-only tunes, no effects, `40`..`7F` wrong); survey settings 38 of
  40. The 0.2.5 Space Team pack has all three faults: extract it again. The "60 Hz square
  wave after a sample" reported on #721 was our test harness reading PinMAME's mono output
  as stereo, not PinMAME.
- **Tecnoplay stop**: a board reset now also resets the Y8950. With the corrected core the
  program can leave channel 1 holding its last level (a one-voice instrument loaded after a
  key-off: release rate 0), an 80 Hz drone that neither the stop `4F 00` nor a CPU reset
  ends; the sweep used to give up at `A0`. Each recording now starts from a silent chip
  (29 resets in Space Team's sweep). Whether the real TKY2016 holds the note too is not
  known; a command that leaves the drone itself keeps it in its file (`09`).
- **X Force without its sound ROM: `--sound-rom-from spcteam`.** X Force's sound ROM was
  never dumped. Its game program (disassembled for its sound layer) talks to the board
  exactly like Space Team's, and Space Team's sound program holds content only X Force uses
  (tunes `36`/`37`, sample entries for `40`/`4C`/`4D`) and an entry for every byte X Force
  sends: very likely the same program. With `spcteam.zip` next to `xforce.zip`,
  `rom2altsound xforce --sound-rom-from spcteam` builds the combined set in rom2altsound's
  own PinMAME folder (never in your ROM folders) and marks the pack approximate
  (`manifest.json` `sound_rom_borrowed`, the listening page, a `README.txt`); its sounds are
  named from the game program (coin, start, ball and multiball music, bonus count, the
  playfield effects with MAME's switch names). Same audio as Space Team's pack (173 of 255);
  X Force's samples (`40`, `4C`, `4D`) stay silent, their ROMs were not dumped either. Only
  known pairs are accepted (`--force-sound-rom` for another). The window program offers it
  as a tick box when X Force is ticked and `spcteam.zip` sits next to it.
- The Bally 6803, Whirlwind, Scramble (the other TMS7000 board) and regression ROMs
  (afm_113b, taf_l5, bk2k_l4, jupk_513) give the same results with the new PinMAME as with
  0.2.5's.

## 0.2.5 (2026-10-10)

- **Older Macs**: the macOS binaries (command line and `rom2altsound.app`) now run on
  macOS 10.15 Catalina and later on Intel, 11 Big Sur and later on Apple Silicon; 0.2.4
  required macOS 14. `MACOSX_DEPLOYMENT_TARGET` is set per architecture for rustc, the C
  shim and PinMAME's CMake build (whose hard-coded 14.0 build.rs now replaces), C/C++
  calls to newer APIs without an availability check fail the build
  (`-Werror=unguarded-availability`), the bundle's `LSMinimumSystemVersion` follows, and
  the verify jobs fail if a binary's `minos` is above the announced minimum or if it
  imports libc++ symbols that only newer macOS versions export. libpinmame.cpp's only
  `std::format` call (whose libc++ instantiation needs the floating point `to_chars` of
  macOS 13.3) is answered on macOS by a plain overload from a generated wrapper; the
  PinMAME source stays untouched.

- **Upstream merges (2026-10-10)**: toxie merged rom2altsound's PinMAME pull requests
  #719 (Tecnoplay: every sound command delivered, `00` included), #720 (Y8950: BRDY no
  longer drives the IRQ output), #721 (TMS7000: interrupts taken as the chip flags them),
  #722 (Bally 6803: one logged byte per sound command) and #723 (Whirlwind: the solenoid
  overlay's bytes no longer logged as sound commands), plus his follow-ups (a missing
  include, whatsnew), and libaltsound #20 (one byte per command for the generations
  without a case) and #21 (`AltSoundProcessBoardCommand`: a two-board System 11's board 1
  looked up as `0x01xx`, else `0x00xx`). VPinball master pins both since commit 3abe805.
- PinMAME submodule moved to upstream master f45e404 (the fork's `bsmt2000-lle` branch
  now is upstream plus the BSMT2000 low level emulation only).
- **Tecnoplay**: the shim tick and port A hook that worked around PinMAME's TMS7000 and
  Y8950 are removed; commands go through `sndbrd_manCmd` as on every other board. Same
  results: spcteam 38 of 40, full sweep 109 of 255, all from silence, no board reset.
  Bally 6803 (beatclck, blackblt, atlantis), Whirlwind and the regression ROMs give the
  same results as before the bump.
- **VPinball playback, per family**: `docs/vpx_playback.json` now tells three cases
  apart: packs that play in VPinball builds from master 3abe805 on (not in 10.8.1-5436
  and older: 36 families whose bytes the game logs as the pack's ids, the Bally 6803
  ones included), packs that do not play in any VPinball (the game's logged bytes are
  not the pack's ids, in whole or in part: System 3 to 7, Baby Pac-Man, Game Plan MSU-3,
  Tabart, Hankin, Taito Sintetizador, Scramble, Playmatic 3, Stern's Vocalizer; no
  command at all: SAM, Pinball 2000, Capcom, Mr. Game, Playmatic's last board, Spinball,
  Zaccaria 1311, and the game-driven Stern SB-300, Atari, Astro and Romstar). The site
  shows a softer badge, "pack plays in VPX after 10.8.1-5436", for the first case; the
  window program says "newer VPX". Each family's "In VPinball" notes say which.
- Two-board System 11 packs keep their board 1 rows as `0x01xx` (what libaltsound #21
  looks up) and the `0x00xx` alias rows for the VPinball builds whose plugin still drops
  the board number (all so far).
- **A window program, `rom2altsound-gui`** (a separate download, `rom2altsound-gui-<system>`,
  so that the command line one stays small; on macOS an application, `rom2altsound.app`):
  drop ROM zips or a ROM folder on it, see what each zip holds (complete, with its
  parent, damaged, misnamed, fixable), its sound board, rom2altsound's support level and
  whether VPinball plays the pack; pick the output folder and the options in plain words
  (every other command line option under "Advanced options", read from the command
  line's own definitions); then follow each ROM's progress, cancel, open the listening
  pages and folders. English and French. It drives the same extraction engine (each ROM
  in a process of its own), and with arguments it is the command line.
- The crate is now a library plus the two programs (a workspace with `gui/`); a plain
  `cargo build` builds the command line only, whose output is unchanged. A ROM's process
  writes machine-readable progress (JSON lines) when `ROM2ALTSOUND_PROGRESS` names a file;
  a cancelled run kills each ROM's processes (its factory cold boot included).
- `cargo install --git …` now names the program: `rom2altsound` or `rom2altsound-gui`.
- **Test rigs** (Docker, for machines without a display): `tools/gui-test/` runs the
  window under Xvfb with software OpenGL and drives it through egui_mcp (add ROMs,
  start, cancel, run to the end, screenshots); `tools/html-test/` opens the listening
  pages and the catalog site in headless Chromium and Firefox (official Playwright image)
  and reports JavaScript errors, failed requests and WAV files the browser cannot decode.
- Release workflow: GUI archives for every system, signed like the command line
  (Authenticode on Windows; Developer ID, notarized and stapled on macOS).
- **Boards with no sound command, game-driven** (`src/gamesound.rs`): on Stern's SB-300
  (ST300) and its Astro board tester the game CPU plays every sound itself, programming the
  timers from scripts its interrupt runs, and sends no command, so the sweep had nothing
  to send (meteor, sam_iii: 0 of 40). The game's own sound layer is now read in its
  program (six script formats among the 15 programs, MOD sets included), the game is left
  running in attract mode, and every script the program starts is asked for as its code
  does (the script pointer and the delay byte in RAM, written between two frames:
  `shim_game_pokes`); the stop is the game's own silencing op. meteor 16 of 16, the 15
  programs 308 of 317, sam_iii 6 of 6, all from silence. The ids in `altsound.csv` are the
  scripts' addresses, not commands: the packs cannot play in VPinball (no command reaches
  AltSound there); `manifest.json` (`game_sound`) says what the layer is and where the
  program refers to each sound. ST300V's effects (the same scripts) are not done: the
  speech sweep halts the game CPU.
- **Atari, game-driven**: generation 1 and 2 boards take no command either (the game
  writes the tone latches step by step). The game's per-sound RAM bytes are read in its
  program and set as its code does: one down-counter per sound and the lengths the game
  stores in it (The Atarians, Time 2000, Airborne Avenger), a table of slots (Space
  Riders), sound descriptors (Middle Earth), one pending count per sound number with the
  driver's descriptor table (Superman, Hercules, Road Runner). atarians 6 of 6, time2000
  7 of 7, aavenger 10 of 10, midearth 8 of 8, spcrider 13 of 13, superman 18 of 18,
  hercules 20 of 20, roadrunr 16 of 16, all from silence (0 of 40 before). Ids: a counter
  and its length, a slot or a sound number.
- **Romstar's Goofy Hoops, game-driven**: its 68306 drives the QSound chip itself; the
  sweep only reached PinMAME's test handler (slices of the sample ROM, none from silence).
  The game's own `play_sfx` and `play_song` are now called, as its sound test does (a few
  instructions entered on the 68306 as an exception, when it is out of its interrupts and
  sound code: `shim_m68k_call`), with every effect sequence and song the program passes
  them; the stop is its sound system reset. ghv101 72 of 72 (63 effects, 9 songs), all
  from silence; ids are the sequences' addresses.
- **Every released binary extracts sounds on its own system before a release**: a
  synthetic test ROM set (`tests/fixtures/s67s/flash_l1.zip`, a sound program written
  for the tests by `make_testrom.py`, no original ROM code) is extracted by each archive,
  command line and window program, on Linux x86_64 and aarch64, Windows and macOS arm64
  and Intel (a real Intel runner), after signing at a tag, and the pack is checked
  (`tests/check_pack.py`: files, rows, every WAV's length and frequency). On macOS the
  binaries are also run with the quarantine attribute a browser sets, on Windows with the
  Mark of the Web. A manual run can test a published release's archives
  (`release_tag` input). `cargo test` runs the same check on the built binary.

## 0.2.4 (2026-10-10)

- **VPinball playback, measured**: what VPinball's AltSound looks up was read in the code
  VPinball master builds (its AltSound plugin, libaltsound f908262, libPinMAME at PinMAME
  2150eab) and measured family by family: one ROM per family in libPinMAME, 45 s of
  attract mode with coins and start, every command fed to libaltsound as the plugin does
  (docs/families/common.md, In VPinball; every family's "In VPinball" item rewritten).
  The plugin drops the board number, and libaltsound pairs the bytes of every hardware
  generation it has no case for (System 3 to 9, Bally 6803, Stern, Gottlieb 80B/3,
  Zaccaria, Hankin, Alvin G., Mr. Game and the many generation-0 machines): 59 families
  are now listed as not playable in `docs/vpx_playback.json` (paired bytes, or commands
  that never reach AltSound). Fixes proposed upstream as drafts: vpinball/libaltsound#20
  (one byte per command by default), #21 (board-aware lookup), vpinball/pinmame#722
  (Bally 6803 command log), #723 (Whirlwind's overlay bytes).
- **Whitestar packs** (Sega/Stern BSMT2000 and AT91): the games send their sounds as
  `FD xx` (monopoly, simpprty), which AltSound looks up as `0xFDxx`, and the board plays
  `FD xx` as `xx` (monopoly `FD 60` = `60`): each one-byte row also gets a row `0xFDxx`
  with the same file (`whitestar_aliases`). With it, monopoly's `FD 94` finds its file.
- **System 11 with two sound boards**: AltSound looks a board 1 command up as `0x00xx`,
  board 0's id: each board 1 row `0x01xx` also gets a row `0x00xx` where board 0 has no
  row for that byte (`system11_board1_aliases`); bk2k_l4's `98` now finds its file.
- **Tecnoplay** (TECNOPLAY, Space Team): the TMS7000 sound program (read with PinMAME's
  own disassembler) runs from interrupts that PinMAME's TMS7000 core and Y8950 lose
  (lines looked at only after a change, never acknowledged, Timer 1 not waking the CPU
  from IDLE, the Y8950's IRQ held by its BRDY flag). A shim tick drives the lines as the
  chip's flags would, a command is held until the program reads it, and the stop is
  `4F 00` (`00` delivered through the shim; a board reset leaks a PinMAME timer and
  crashed a full sweep): spcteam 38 of 40, all from silence (first notes only before);
  full sweep 109 of 255, no board reset. X Force has no sound ROM.
- **Tabart's L'Hexagone** (TABART): documented: its program plays on the playfield
  switches it reads itself, the chime lines and the outhole, not on commands.
- **Joctronic** (JOCTRONIC): the sweep is the range each sound program plays (read in
  the three programs): Punky Willy's `40`..`9F` (it ignores everything else, and `01`
  restarts it), Walkyria's and Pin Ball's `01`..`3C` (`80` restarts them): punkywil 29 of
  40 (0 before), walkyria 39 of 40, jpinball 28 of 40. The board was documented as waiting
  on a CTC interrupt PinMAME never delivers: the interrupt does arrive once the game has
  set up its CTC; the range was the problem.
- **Rowamet** (ROWAMET): stop `00`, which the game sends after each command: Heavy Metal
  38 of 40 from silence (5 of 40 before).
- **Jac Van Ham** (JVH): each command is followed by the idle `3F`: Ice Mania 17 of 40 (1
  before), Escape 40 of 40, all from silence.
- **Inder** (SPINB machines with Inder's own handler): stop `00`; Lap By Lap 28 of 40 from
  silence with no board reset. The MSM5205 machines still play their background music
  under every command (documented).
- **Bell Games' -51N** (BY51N, Super Bowl): commands are two nibbles, as on the -56
  (read in its sound program), sent through the same hook: 26 of 40, all from silence,
  distinct (6 of 32 before).
- **Bally Sounds Deluxe** (BYSD): stop `00` instead of a board reset; a full sweep gives
  75 of 255 commands, all from silence (the survey's 12 of 40 were not a protocol problem).
- **Tabart's Sahara Love and Le Grand 8** (TABART2, TABART3): the commands go out through
  the game's own path (the sound lines, then idle), not the manual command, which stored
  them unconverted: 28 of 31 and 26 of 31, all from silence (one held tone before).
- **Zaccaria 1346** (ZAC1346): each command is followed by `00`, as the games send it, and
  `00` is the stop: locomotn 33 of 40 all from silence (39 of 40 over the last sound
  before), ewf and sshtlzac 38 of 40.
- **Williams shuffle alleys** (SNDBRD_S11S), first run: Alley Cats 32 of 40, Gold Mine,
  Top Dawg and Shuffle Inn 40 of 40, all from silence; Tic-Tac-Strike has no sound (its
  sound ROMs are not dumped).
- **Gottlieb System 80 sound and speech boards** (GTS80S, GTS80SP, GTS80SS and its Votrax
  variants: 105 sets): each command is followed by `00`, as the games send it (the board
  replayed a command left on its lines, and the speech board's strobe made no edge for
  the next one), `00` is the stop, and the sweep is the lines the boards read. Survey runs:
  spidermn 15 of 15, hh 38 of 40, blckhole 38 of 40 (5 before), marsp 31 of 40, all from
  silence.
- **Whitestar II (AT91, DE3S: 156 sets) and the Data East alphanumeric board (DE1S, 38
  sets)**: a real stop, `00`, which the games send; on DE1S followed by the board reset.
  The files no longer start over the last sound: lotr 39 of 40, elvis, sopranos, nascar,
  bttf_a28, simp_a27 40 of 40, all from silence (before: up to 38 of 40 over the last
  sound).
- **Playmatic Zira** (PLAYZ): the board reads three lines; the sweep is their 7 values,
  each between two idle `00`: 4 of 7 (0 of 40 before).
- **Baby Pac-Man's Cheap Squeak** (BY45BP: 4 sets, 0 sounds before): commands go out
  as the video CPU sends them, two nibbles with the PIA's CB2 as the strobe (read in the
  sound program); Baby Pac-Man 32 of 40, Granny and the Gators 28 of 40, all from silence.
- **Game Plan boards** (GPMSU1, GPMSU3, GPSSU1..4: 20 sets): the sweep is only the
  nibbles the boards read; the MSU-3 takes a byte as two nibbles then the idle `F` (read
  in its program), the MSU-1 one nibble between idle ones, and the SSU tone boards stop on
  `0F` (SSU-4: `00`). Survey runs: andromed 39 of 40 (0 before), cyclopes 39, attila 15
  of 15, sshooter 15 of 15, all from silence (the tones used to play on).
- **Williams System 3 to 7** (S67S, S7S_ND, S3S, S3DFS, S3WCS: 113 sets, 0 to 3 of 40
  before): the board starts a sound on the change from its idle value, so every command
  now goes out between two idle bytes (`FF cmd FF`), as the games send it, and the sweep
  is only the bits the board reads (`00`..`1E`, Thunderball `00`..`7E`). Survey runs:
  Black Knight, Gorgar, Jungle Lord, Firepower 30 of 31, Thunderball 34 of 40, Phoenix 15
  numbered sounds, all from silence; Disco Fever and World Cup give few distinct sounds.
- **Capcom boards** (SNDBRD_CAPCOMS, 17 sets, 0 sounds before): a command is a serial
  message, `DA 04 07 0F nnnn` (play sample `nnnn`), and `DA 02 03 01` stops; the sweep
  is the sample number `0000`..`03FF`, after sounds.dat's commands where it has some.
  Survey runs: Breakshot, Pinball Magic, Kingpin, Flipper Football 40 of 40, all from
  silence.
- **Stern SB-100 tones** (ST100, ST100B: 26 sets): the stop is now `00`, the empty tone
  mask; a held tone no longer plays under the next command (trident, dracula: 40 of 40,
  all from silence, 38 not before). **SB-300 with speech** (ST300V, 21 sets): the sweep
  is the speech chip's 64 words (`40`..`7F`), 0 sounds before; the effects stay out of
  reach (the game programs the timers itself).
- **Spinball boards** (SNDBRD_SPINB on bushido, mach2, jolypark, vrnwrld: 7 sets, 0
  sounds before): both sound CPUs poll the command latch and take a byte only while its
  bit 7 is set, so the sweep is `81`..`FF`, each command followed by `00`, and `8F`
  (music stop) is the stop. On Jolly Park and Verne's World the game's boot steps the
  board's volume down to 0; the tool steps it back to PinMAME's power-on level once booted.
  Survey runs: bushido 31 of 40, mach2, jolypark and vrnwrld 40 of 40, all from silence.
  Inder's machines, which PinMAME runs on the same interface with a handler of their own,
  are now reported as `INDER` and keep the common method.
- **Taito Sintetizador boards** (TAITO_SINTETIZADOR, TAITO_SINTETIZADORPP: 26 sets, 0
  sounds before): the stop is now `00`, the games' idle value. The board's strobe (CB1)
  only falls on a `00`, and these programs never lower it themselves, so a command sent
  after any other byte made no edge and was never read. Survey runs: shock 35 of 40,
  football 36, snake 35, mrblack 36, all from silence; the Sintevox boards keep their
  counts with fewer board resets.
- **Diagnostics**: the boot line says how long the board played during the boot, and
  `R2A_TRACE=<audio cpu>:<start>-<end>` writes every access the sound CPU makes in that
  range (time, PC, value) to `trace.txt`, next to the game's and the tool's sends.
- **Zaccaria Sounds & Speech boards** (ZAC1370, ZAC13136, ZAC11178, ZAC11178_13181,
  ZAC13181x3: 108 sets, 0 sounds before): bit 7 of the byte is the board's strobe, so
  each command now goes out framed as the games send it (low bits, then with bit 7, then
  without: `7E FE 7E`), the sweep is `FE` down to `80` (commands 01..7F, which the board
  reads inverted), and `FF` (command 00) is the stop. Survey runs: socrking 25 of 40,
  tmachzac 35, clown 40, spooky 38, strsphnx 21, all from silence.
- **Sound ROM catalog site** (https://le-syl21.github.io/rom2altsound/, English and French):
  every sound ROM id of the PinMAME built in (673) and every set without one (Stern SAM,
  games with no sound ROM), 1473 entries for 2961 sets: the sets sharing it and whether
  they were complete in the reference ROM set, the board family with a link to its notes
  and rom2altsound's support level for it (docs/board-support.md), the sound ROM files
  (names, sizes, CRC32, SHA-1), the tracks or calls read statically from the ROMs (DCS and
  Pinball 2000 track catalogs, Stern SAM call tables) and how many commands sounds.dat
  names. Search, filters, sortable columns, one link per entry (`#<sound ROM id>`). Data
  only: no ROM content, no sound, and no sounds.dat name (only their count).
- **`rom2altsound catalog <roms> --out catalog.json`** writes that catalog (one entry per
  line); `python3 docs/build_site.py` writes the pages around it.
- Fixed: Williams' shuffle alleys (alcat_l7, tts_l1/l2, gmine_l2, tdawg_l1, shfin_l1) were
  given no sound board: `GEN_S11` was read as 0x8000000 instead of gen.h's 0x80000000. They
  are SNDBRD_S11S (the System 11 CPU board's sound); a test now checks every generation
  value against gen.h.

## 0.2.3 (2026-10-08)

- **Listening page: a table, and names you can type.** The sounds are now a table (play
  buttons, ID, Name, Type, Duration, LUFS, True peak, Loop, Pack, Flags): click a column
  title to sort by it, again to reverse (`aria-sort`; the page remembers the sort); the
  sort menu is gone. The table scrolls sideways in its own box on a phone. A sound's name
  can be typed in place (✎, F2 or a double-click; Enter keeps, Escape cancels, empty is no
  name): kept by the browser for this ROM, marked "edited", searchable and sortable.
  **Export names** saves a `names.csv` (rom, sound ROM id, version, then `ID,NAME`),
  **Import names** loads one back, **Clear my edits** forgets them.
- **`rom2altsound names <folder> <names.csv>`** puts those names in a pack: the NAME
  column of altsound.csv (cleaned like every name), the names in manifest.json (the
  previous one kept as `sounds_dat_name`) and index.html; the files and the channels,
  DUCK and STOP do not change. Ids not in the pack are reported, an id given twice with
  two names is refused, and so is a file made for another sound ROM (`--force`). Also at
  extraction: `--names <names.csv>` (one ROM; `--force-names`), checked before the boot.
  `rom2altsound names <folder>` alone prints the pack's names as a names.csv.
- `manifest.json` carries the ROM's `sound_rom_id` (as `rom2altsound roms` computes it).

- **Pinball 2000 (Revenge From Mars, Star Wars Episode I: `SNDBRD_DCSP2K`, 52 PinMAME
  sets).** The game is a PC that writes 16-bit words to its DCS2 board without going
  through PinMAME's sound command path, so the boot logged nothing and the tool's 8-bit
  commands did not reach the board. The board's DSP latches are now hooked (shim, PinMAME
  unchanged): the game's words are logged at boot, and the tool sends the game's own
  protocol, read in its code: a request is the track, `FF7F` (volume, pan in the middle),
  `8000` (board channel 0); the master volume `55AA vv~vv` (level 12, `609F`, is the
  factory volume of both games); the stop `55AE 3F00`; after a board reset, the game's
  boot block upload and `ACE1`, which opens the DCS2 protocol. The track catalog is the
  WPC DCS one, in the board's 16-bit words (at $10000 of the sound flash): the sweep plays
  its populated tracks (swep1_130: 690, rfm_120: 1557) and the loops come from the track
  programs. rfm_120's warm boot never sets its board up (XINA 1.12): the tool does it.
  Full runs (factory volume level 12, `55AA 609F`, recorded at the new reference level 20,
  `55AA A05F`, and scaled -10.6 dB): swep1_130 683 sounds from its 690 tracks, 26 loops (24
  exact from the track programs, 2 from the audio); rfm_120 1538 from 1557, 34 loops, all
  exact; no file clipped, loudest true peak -16.4 dBTP on both. No sounds.dat section: the
  files are named by track number, and the pack has the default DUCK/STOP/CHANNEL (a
  program's channels are relative to the one the game picks). The packs do not play in
  VPinball yet: the game's requests do not reach AltSound. `--dcs-volume` also sets the
  Pinball 2000 volume (default `A0`, also with `--no-factory`, where FF would clip).
- `rom2altsound roms`: a set whose missing files are all in other zips of the same folder
  is reported `completable`, and `--fix-names` writes it whole: a Pinball 2000 version zip
  (its four update files) with MAME's `rfmpb.zip` / `swe1pb.zip` (the shared sound and
  Prism ROMs, under other names) gives a complete set.
- Listening page: the A/B "Compare with folder" box takes an absolute path too
  (`C:\packs\taf_l5-edit`, `/home/…/taf_l5-edit`, a `\\server\share` path), not only one
  relative to the page; 0.2.2 turned a drive path into a broken link (reported by goodtwist).
- **`rom2altsound roms <dir|zip>...`: ROM verification.** Identifies every ROM zip (and
  folder of unzipped ROMs) by its content, against the ROM tables of the PinMAME linked
  in, read from the library itself (every driver's `ROM_START` block: name, size, CRC32,
  SHA-1, region). It reports the set(s) a zip holds, good / bad dump (wrong CRC) / missing
  files, files under another name, files that are no ROM (a `.vpx`, a readme, a nested
  zip), zips named after another set, merged zips (clones at the root or in subfolders),
  split clones that need their parent's zip; `--deep` also checks every file's SHA-1.
  Text and `--json` output; `--fix-names <dir>` writes correctly named standalone zips (or
  links) elsewhere, never touching the originals; `--dump-table` writes PinMAME's whole
  table (2971 sets).
- `rom2altsound roms`: the shared **system ROM sets** PinMAME flags `NOT_A_DRIVER` (Gottlieb
  `gts1`, `gts1s`, `gts80`, `gts80s`, `gts80a`, `gts80as`, `allied`, `gp_110`, `recel`,
  `pinheck`: the CPU board ROMs a generation's games load from them, like MAME's BIOS sets)
  are reported as `SUPPORT`, no longer as incomplete or misnamed games; a game whose only
  missing files are in its system set's zip, in the same folder, is complete. Files
  PinMAME knows no dump of (`NO_DUMP`: the 26 Stern SAM colour mods, `acd_168hc`...) are
  matched by name, as the loader does, instead of `NOT PINMAME`. On the full VPinMAME set
  (2804 zips): 2796 OK, 8 support, nothing else.
- **Sound board family and sound ROM id per game**: the board PinMAME's machine init
  starts (`SNDBRD_*`, both boards on System 11), and the SHA-1 of the sorted SHA-1s of
  the game's sound ROMs, the same for every revision that kept its sound ROMs (all 24
  Twilight Zone sets share one): the key of a future pack catalog. See
  [how it works](docs/how-it-works.md#rom-verification).
- **[docs/board-support.md](docs/board-support.md)**: every sound board family of PinMAME
  with its number of games, and a quick survey (first 40 commands, 5 s each) on the full
  VPinMAME set, one ROM per family: of the 85 families tried, 40 give
  sounds (pre-WPC95 DCS and the separate System 11C board among them), 23 partial or
  doubtful (Whitestar's AT91 board: the sounds come out but the board is not silenced
  between commands), 22 none (each with what the game sends, where known), and the
  cheapest fixes by sets gained; only Pinball 2000 is not in the set. Bally -32 (Lost
  World) and -61B (Fathom) now verified.

## 0.2.2 (2026-10-08)

- **Every file is now at its board's factory volume**, the master volume the game itself
  sets at boot from its factory settings, for every family and whatever the table (was
  the per-family reference volume in 0.2.1): DCS `55 AA 67 98` (level 12/31 on Attack from
  Mars; the board's reset default `67` when a game sends none), WPCS `79 0C F3` (level 12,
  read from the boot, which was already the reference), Whitestar `FE 2C FD` (level 3/31 on
  Apollo 13 and Monopoly, instead of `FE 11 FD`), Stern SAM the DAC attenuation the game
  writes, the operator's volume setting (AC/DC `E8`), as PinMAME plays it (see below).
  Boards without a volume stage (System 11, Data East's pot, Bally) stay at full scale,
  their only level; on Data East the music volume is the game's own at boot, else the
  board's default `20`. The files are as loud as the game plays them out of the box, so
  quieter than before: DCS by about 22 dB (afm_113b: peaks -38.9 to -25.8 dBFS, -43.4 LUFS
  in all), Whitestar by 25 to 33 dB.
  - **Recorded at the reference volume, written at the factory volume.** A board with a
    master volume is recorded at its reference volume, and every analysis runs on those
    recordings, as in 0.2.1: silence trimming, end of sound, loops, twins, the volume check,
    the chips pass, the AltSound pack. Then its files (recording, loop body, extended file,
    loop points) are written again scaled by its factory offset, measured on up to 5 files
    played again at the factory volume (afm_113b -22.44 dB, spread 0.001 dB). The gain is
    applied in floating point, then one rounding to 16 bits with a ±1 LSB TPDF dither, as
    PinMAME's mixer rounds its own output. Recorded straight at the factory volume (the
    previous commit), the dither weighed 22 dB more against a DCS file's signal: the loop
    checks' residuals rose (afm_113b `0x0001` -35.5 dB instead of -47.3), the audio loop of
    `0x0013` changed (0.461 s at -1.3 dB) and no twin passed the twin test. Now `0x0001` is
    at -48.0 dB, `0x0013` at -15.6 dB, and the twin test is 0.2.1's again (1 sample of
    length, lags up to 3, -60 dB; which pairs pass still varies a little from run to run,
    at either volume: 6 to 8 of afm_113b's 8 pairs with `--limit 40`). The files are at the factory level all the same: each
    replayed afm_113b file is within 0.02 dB of what PinMAME plays at the factory volume
    (`scaled_minus_replay_db`), and afm_113b's scaled one-shots are within 0.02 dB of a
    recording made at the factory volume. A board the game leaves at its power-on level
    (no volume sent at boot) is recorded there and not scaled; if the offset cannot be
    measured, the files stay at the reference volume and the manifest says so. Fewer than 5
    files of at least 1 s (a short run): topped up with the other written files. A file
    flagged `ignores_master_volume` is played again at the factory volume and scaled by its
    own move (`factory_gain.own_gains`), not by its board's, and so is a replayed file
    whose move is more than 3 dB from its board's median. Whitestar sounds follow the
    master volume less tightly: monopole's replays are within 0.25 dB of the gain.
  - `manifest.json`: `volume_mode` (`factory` or `reference`), `recorded_volume` (per
    board, the volume and where it comes from, including "the game sent none: the board's
    power-on level", and `gain_db`), `factory_gain` (per board the volume recorded at and
    written at, `gain_db`, `gain`, the spread, how the files were rounded, and how many were
    written again), `clipped_files`; `reference_volume`, `factory_offset_db` and
    `factory_offset` are kept (each replayed file now with `scaled_minus_replay_db`). The
    per-sound levels are those of the files as written.
  - A file that clipped in the recording (in PinMAME's own mix) is listed in
    `clipped_files` and on a `CLIPPED` line of the summary; the volume is never lowered.
  - `--volume reference` writes the files at the reference volume, as 0.2.1 did (DCS `55 AA
    EF 10`, WPCS `79 0C F3`, Whitestar `FE 11 FD`, SAM at full scale); `--dcs-volume`,
    `--wpcs-volume` and `--whitestar-volume` imply it unless `--volume factory` is given.
    `--factory-volume` is kept as a hidden alias of the new default.
  - WPCS master volume levels are reported on their 0..31 scale (was /255).
- **Stern SAM: the DAC attenuation as PinMAME plays it.** PinMAME turns the PCM1755's
  attenuation register into a linear mixer level, `(v & 7F) * 100 / 7F` percent (sam.c):
  AC/DC's factory `E8` plays at 81 %, -1.83 dB, where the DAC's datasheet says -11.5 dB
  (0.5 dB per step). The files follow PinMAME, so that a pack sounds like the game in VPX
  today (acd_168h: -11.3 LUFS in all, loudest true peak +0.3 dBTP, no sample at full scale);
  the datasheet's value is in the manifest (`datasheet_offset_db`), and the discrepancy is
  described in docs/how-it-works.md.
- **Listening page: A/B test** (goodtwist's idea). A "Compare with folder" box takes a
  folder relative to the page (`../taf_l5-edit/`, a copy of the pack with some sounds
  swapped; remembered in the browser). Each sound then gets an **A/B** button, and the `b`
  key, that switch the player between this folder's file and the file of the same name in
  the other folder, at the same position and play state; the player shows which side is
  playing, and a file that does not load from the other folder is marked "missing in B".
  No fetch, so it works from `file://`. Hidden rows are now really hidden in browsers (the
  rows' `display: grid` overrode `hidden`).
- **WPCS and System 11: the DAC is AC-coupled, as on the real boards.** PinMAME maps
  their 8-bit DAC unsigned (code 0 = output 0) while the sound programs play around its
  middle code and leave it on the last value a sound wrote: a DC level in the mix that the
  real boards' AC-coupled outputs never passed on. Every file of The Addams Family started
  on one (up to 14216 LSB), and so did 187 of Whirlwind's 189 (up to 10251), a click in
  AltSound; and under a playing effect that DC (about 8750 LSB at level 20) ate the
  headroom, so `C7` clipped 4857 samples at level 20. Once booted, the DAC now goes through
  the 10 Hz DC correction PinMAME already has (`DAC_DC_offset_correction_data_16_w`, same
  scale, set from our shim; PinMAME is not changed), which replaces the parking at code 0
  of the previous commit: 0 files of taf_l5, tz_94h or whirl_l3 start more than 256 LSB
  away from 0 (50, 55 and 157 at most), and `C7` clips 2 samples at level 20.
- **WPCS reference volume: level 12, `79 0C F3`, the game's own factory volume** (was 22,
  `79 16 E9`, in 0.2.1), so the factory offset is 0 dB. With the DAC AC-coupled no WPCS
  source clips on its own, even at level 31 (taf_l5's peaks: DAC 19308, YM2151 10196,
  HC55536 speech 26530 LSB), but their sum in PinMAME's mixer still clips on five effects
  of The Addams Family that play speech, FM and DAC together (`C6`, `C7`, `CD`, `D3`,
  `D4`: 945 samples in all at 31, 43 at 20, 2 at 13), tz_94h at none. Level 12 is the
  loudest at which no file of either ROM clips in full sweeps. `--wpcs-volume 16` gives
  the level of 0.2.1 back.
- **Raw sweeps say what each range gave** (issue #1, suggested by dekay): when a game has
  no sounds.dat section, one line per board and range before the run (what will be tried)
  and in the final summary (what came out of it), e.g.
  `sweep board 0 (WPCS): bank 7A00..7AFF: 137 with sound, 119 silent (last sound 7A88)`,
  for every board family; `manifest.json` has the same in `sweep`.

## 0.2.1 (2026-10-07)

- **The early Bally sound boards** (0 sounds before): Sounds Plus -51 (Viking: 30 sounds
  from its 32 commands, 3 exact loops), Sounds Plus -56 with speech (Xenon: 49 sounds, 20
  of them speech) and Squawk & Talk -61 (Eight Ball Deluxe: 85 sounds, 53 of them speech
  on the TMS5200). Each board's stop was found in its sound program (`1E`, `05`, `05`),
  and after a reset the tool waits for the program's power-up delay (7 s on Sounds Plus,
  4 s of self-test on Squawk & Talk), which swallowed every command before. The -56 takes a
  byte as two nibbles: the C glue hands the board the high one after it read the low one
  (PinMAME is not changed). Squawk & Talk: its background (`06`) is started with the
  command the game would send next, its files are DC-blocked (its DAC holds DC levels up to
  -14 dBFS, which clicked), and its volume lines, which PinMAME does not emulate, are
  reported as such. The -32/-50 is swept too, untested (no ROM). These packs do not play in
  VPinball as they are: PinMAME hands AltSound the raw writes of the lines the game shares
  with its solenoids, not its commands. The fix is proposed upstream:
  [vpinball/pinmame#717](https://github.com/vpinball/pinmame/pull/717) and
  [vpinball/libaltsound#16](https://github.com/vpinball/libaltsound/pull/16).
- **A run that writes no sound now fails** (`FAILED: no sound was recorded`, exit status 1,
  no pack) instead of reporting OK.
- **WPCS games without a sounds.dat section** (The Addams Family, issue #1): the raw sweep
  now also plays the second bank, `7A00`..`7AFF` (keyed `0x7Axx`), where most of their
  voices and effects are.
- WPCS: a command of several bytes (`79 vv ~vv`, `7A xx`) is written to the board back to
  back, as the game writes it. The Addams Family's sound program took the volume's level
  byte, sent a frame later, for a music of its own, which no stop silenced: 0.2.0 reset its
  board after every command and never got anywhere.
- A board that stays loud after 3 stops and resets in a row, with no command played in
  between, now ends the run with an error instead of being reset forever.
- README: PinMAME's sound commander opens with F4, not F6.

## 0.2.0 (2026-10-07)

- **A page to listen to the pack**: `index.html` in each ROM folder plays every sound
  from disk, in any browser, offline, with what the manifest says about it (name, length,
  loudness, loop, channel, DUCK, STOP, twin, flags), a search box, filters and sorting; a
  batch also gets an `index.html` linking each ROM's page. `--no-html` skips them.
- **Reference volume** on the boards without a volume stage (System 11, Cheap Squeak and
  Turbo Cheap Squeak, Data East's hardware pot): full scale, reported as such
  (`reference_volume` in `manifest.json`); WPCS boards are recorded at `79 16 E9`, the
  loudest level at which no Twilight Zone file clips (`--wpcs-volume`).
- **Stern SAM**: the factory volume read in the DAC is now shown to be the operator's volume
  setting (the coin door's volume buttons move it, `factory_offset.verified`).
- **Loops on the boards older than DCS**: found in the state of the board's processor (the
  music's sequencer), checked on the audio and cut where two cycles differ least
  (`method: "sequencer-state"`): Twilight Zone 26 of its 45 musics, Whirlwind 14 of 22,
  Spy Hunter 2 of 2, City Slicker 7 of 10.
- **WPCS and System 11 mix**: a chips pass plays each sound again with only one chip
  heard, and fills CHANNEL, TYPE, DUCK and STOP from what it measures (`mix` in
  `manifest.json`; `--no-chip-check` skips it).
- WPCS: the sounds of Twilight Zone's second bank are sent as the game sends them, `7A xx`,
  without the filler byte sounds.dat puts in front (which faded the music out), and keyed
  `0x7Axx` in the pack, as libaltsound sees them.

## 0.1.0 (first release)

rom2altsound turns a pinball ROM's sounds into an AltSound pack for Visual Pinball: one WAV
file per sound at one reference volume, exact loops, `altsound.csv`, `g-sound.csv`,
`altsound.ini` and a `manifest.json` with every measure.

- **Boards**: Williams/Bally WPC DCS, WPCS, System 11, Data East and Sega/Stern Whitestar
  (BSMT2000, with the chip's own program when `bsmt2000.zip` is found), Bally Cheap Squeak
  and Turbo Cheap Squeak, driven in PinMAME without a window, many times faster than real
  time.
- **Stern SAM** (new in 0.1.0): no sound board to drive, so the sounds are read from the
  ROM image, after Ashram56's reverse engineering of Tron LE: every sound, every version of
  every song as one continuous file, loops from the game's own music scripts, at full
  scale, and the factory volume read in the DAC. The AltSound files are keyed by the game's
  sound calls; PinMAME cannot play them today (SAM sends no sound command). Checked on
  AC/DC LE 1.68.
- **Factory settings**: each ROM boots cold then warm in a private PinMAME folder; the
  game's own volume is reported, with the dB offset to the reference volume.
- **Loops**: intro + one exact cycle with its `smpl` loop points; a loop with an intro of
  its own also gets a 5-minute extended file (the intro, then whole cycles), played once,
  as AltSound loops whole files only.
- **DCS**: channels, ducking (DUCK) and stops read from the ROM's track programs, checked
  with `--check-ducking`.
- Several ROMs per command, `--jobs` at a time; signed Windows and macOS binaries.

The 0.1.0 betas (0.1.0-beta.1 to beta.4) led up to this release; their notes are on the
releases page.
