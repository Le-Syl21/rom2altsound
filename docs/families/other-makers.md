# Other makers' sound boards

The sound boards of the smaller makers: `SNDBRD_SPINB`, `SNDBRD_NUOVA`, `SNDBRD_MRGAME`,
`SNDBRD_JVH`, `SNDBRD_JVH2`, `SNDBRD_TABART`, `SNDBRD_TABART2`, `SNDBRD_TABART3`,
`SNDBRD_HANKIN`, `SNDBRD_GRAND`, `SNDBRD_JEUTEL`, `SNDBRD_BARNI`, `SNDBRD_TECHNO`,
`SNDBRD_TECNOPLAY`, `SNDBRD_JOCTRONIC` and `SNDBRD_ROWAMET`. Each has its own PinMAME
interface, and most of them go through the [common method](common.md) unchanged; where a
family's section says otherwise (its sends, its sweep range, a hook of the shim), that part
replaces the default. That is, unless said otherwise:

- **Sound list**: no sounds.dat section, so the raw sweep `01`..`FF` (`sweep`, default
  range), one byte per `sndbrd_manCmd` call every 4 frames, through the interface's manual
  handler (what that handler does is the family-specific part).
- **Stop**: the interface is not in `BUILTIN_STOPS` and has no sounds.dat family section:
  **the stop is a board reset** after every sound (`stop_sends` → `Send::Reset` →
  `reset_boards` → `shim_reset_audio_cpus`, the reset line of every `CPU_AUDIO_CPU`), then
  4 s of silence (`QUIET_AFTER_RESET_SECS`).
- **Volume**: no master volume command is known (`volume::decode` returns nothing;
  `none_reason`: "no known volume command for this board family"); recorded at the
  board's own level, not scaled; `reference_volume` "none: recorded at the game's own
  volume". No AC coupling by the tool (`ac_couples_dac` is only WPCS and System 11):
  where the board's DAC is unsigned, the WAVs keep its DC; the manifest's levels are
  DC-blocked.
- **Loops**: audio, and sequencer state where the audio CPU has an 8-bit bus and plain
  RAM in its read map (said per family).
- **DUCK / STOP / CHANNEL**: the defaults (DUCK 100, STOP 0, loops and unfinished sounds
  on the music channel).
- **Measured**: only the quick survey of [board support](../board-support.md) (one ROM,
  first 40 commands, 5 s each); no full run is recorded for any of these families.

## <a name="sndbrd_spinb"></a>SNDBRD_SPINB

Spinball / Inder sound board (two Z80, two MSM5205 or MSM6585) · PinMAME interface `SPINB`
(`src/wpc/spinb.c`) · status ✅ · 27 sets, 16 games, 14 sound ROM ids, 1985-1996, Inder
(Spain), Spinball (Spain) · e.g. Bushido (`bushido`), Mach 2, Jolly Park, Verne's World

Three hardware lines share the family. Spinball's (`spinbgames.c`: bushido, mach2,
jolypark, vrnwrld; `bowlgames.c`: gunshot; 8 sets), whose manual command is the
interface's own `spinb_sndCmd_w`; Inder's sound boards (`indergames.c`, `bowlgames.c`:
lapbylap to metalman, 15 sets), whose machine inits replace it (`sndbrd_setManCmd`: `snd_w`,
`snd2_w`, in `src/wpc/inder.c`); and Inder's first two machines (Brave Team, Canasta '86,
4 sets), which name the SPINB board in their game data but start none: their game CPU
writes its sound chip itself. rom2altsound tells them apart at run time (shim.c
`shim_spinb_own`, `shim_spinb_latch_cpus`, `shim_inder_cpu_sound`) and names them
`"SPINB"`, `"INDER"` (a sound CPU polls the latch), `"INDER2"` (Lap By Lap: the latch with
an NMI), `"INDER0"` and `"INDER1"` (no board: the game's SN76489 or AY8910)
(`board_typestr`, `Extractor::end_boot`).

### Spinball (`"SPINB"`)

- **Hardware**: two Z80 sound CPUs at 5 MHz, one for the effects and one for the music
  (`spinbsnd1_readmem`, `spinbsnd2_readmem`, RAM `2000`-`3FFF` each, `MRA_RAM`), each
  feeding its own ADPCM chip from its sample ROMs: MSM5205 on Bushido and Mach 2
  (`SPINB_msm5205Int`), MSM6585 on Jolly Park and Verne's World (`SPINB_msm6585Int`); an
  8051 runs the DMD. A step volume (`digvol_w`, written by the music CPU at `A000`, 0 to
  142 steps, applied to both ADPCM chips; `SPINBlocals.volume` starts at 122). Gun Shot (a
  shooting game, 1996) has one Z80 and one MSM6585, no display and no NVRAM.
- **Commands**: the game's Z80 writes the command byte to a latch at `6C20` or `CC20`
  (`soundbd_w`, in the game CPU's memory map): **not through `sndbrd_data_w`**, so nothing
  is logged at boot. Both sound CPUs poll that latch at `8000` (`sndcmd_r`; no interrupt,
  no strobe) and take a byte **only while its bit 7 is set** (read in the programs:
  bushido's effects loop at `006C`, the music's at `0093`, `AND 80`); the latch keeps the
  byte until the next write. The effects program plays `cmd & 7F`, the music program
  `cmd & 3F` (`0C` starts a music, `0F` stops it; `8F` and, inside a music, any `xF`
  interrupt it).
- **What rom2altsound sends** (`spinb_released`, in `board_sends`): every byte with bit 7
  set, followed by `00`, which releases the latch. A byte left in the latch with bit 7 set
  plays nothing (bushido: `81` alone silent, `81 00` plays): the program takes it, plays,
  and takes it again. Before (0.2.3), the sweep `01`..`FF` sent single bytes: `01`..`7F`
  reach neither program, the 0 of 40 of the survey.
- **Sound list**: `81`..`FF` without `8F` (the stop) and the step volume's `C3`, `C4`,
  `DE`, `DF` (none of which the effects programs take).
- **Stop**: `8F 00` (`BUILTIN_STOPS`, `SPINB_STOP`), the music stop; the effects end by
  themselves. No board reset in the survey runs.
- **Volume** (`spinb_level`): on the MSM6585 boards the music program steps the volume,
  `C3` one step up, `C4` one down (once per release of bit 7), `DF` locks it and `DE`
  unlocks it, and its reset adds 8 steps. The games' boot steps it down to 0 (traced on
  jolypark: 127 steps down from 2.95 s), which left every sound 30 to 40 dB down
  (jolypark -64 to -41 LUFS). Once booted, and after a board reset, the tool sends `DE`,
  142 steps down and 122 up: PinMAME's power-on level, the one Bushido and Mach 2 (no
  step volume) play at. The steps go out within a few frames (`Send::Pairs`, shim.c
  `shim_mancmd_pairs`, 30 timeslices after each byte: with 4, only 24 of 142 steps
  reached `digvol_w`). The level the game itself sets later (its volume setting) is not
  known. **Measured in PinMAME** (0.3, a harness on the tool's libpinmame, jolypark cold
  booted then left in attract mode for 90 s; coins and Start sent, the game did not start
  without its trough switches): the output stays at -60 LUFS, and its background music,
  recognised by its level envelope (`8C`, within 0.5 dB), plays **32.5 dB below** the
  tool's file. So the files are not at the level VPinball plays: the manifest's
  `recorded_volume` says `PinMAME's power-on step volume`, and the catalog gives jolypark
  and vrnwrld no `lufs` (their levels go under `at_reference_volume`, with a caveat).
  Whether a started game steps the volume back up is not known.
- **Factory boot**: Gun Shot keeps no nvram (its driver has no NVRAM handler, the settings
  are DIP switches): the cold boot, which waited for an nvram the game never writes and
  failed the run, is skipped for any such machine (`cold_boot`, shim.c
  `shim_driver_nvram`).
- **Loops**: audio, sequencer state (both Z80s' RAM).
- **Measured** (survey settings, [board support](../board-support.md)): bushido 31 of 40,
  mach2 40 of 40, jolypark 40 of 40 (-32 to -8 LUFS), vrnwrld 40 of 40, gunshot 10 of 40
  (it failed before), all from silence, no board reset. These are every command the
  programs have: Bushido's effects program takes `01`..`20` (`a-sonido.bin`, dispatch
  `008C`..`011F`; `0C` and `0F` are no effect) and its music program only `0C` and `0F`
  (`d-musica.bin` `00B7`), so `81`..`A0` are its 31 sounds and `A1`..`A9` play nothing;
  Gun Shot's program takes `01`..`0A` (`m-177_gun_shot_rom_1`, dispatch `006C`), its 10.
- **In VPinball**: **the pack cannot play with PinMAME as it is**: the game writes its
  latch directly, never through `sndbrd_data_w`, so AltSound receives nothing (bushido: no
  command in 45 s of attract mode with a coin and start). **It plays with the PinMAME
  change [0010](../pinmame-patches/README.md)** (not upstream): `spinb.c` `soundbd_w`
  logs the byte the game writes, once, when the latch changes to a value with bit 7 set
  (the game rewrites the latch every pass, `00` most of the time, and `00` is only the
  release), so the logged id is the pack's id (`81`..`FF`). The volume steps `C3`, `C4`,
  `DE`, `DF` are logged too and have no row (a lookup that finds nothing, jolypark: 127
  `C4` while the game's boot steps the volume down). **Measured** (Docker bench, VPinball
  10.8.1-6577, a table shell with `cGameName` set, a test pack with a row for every id
  `0000`..`01FF`, trough switches, three coins, Start, then the other switches closed one
  at a time; the emulation ran about ten times slower than real time, so each press was
  held for seconds): `jolypark` 132 lookups, 132 found (`85` the coin three times, `8C`
  the attract music, `DE` and 127 `C4`), `bushidoa` (the alternate set: with `bushido`
  the game keeps asking for the ball, its trough switches are not the ones of the other
  sets) 3 of 3 (`85`). Before the change, no lookup at all (stock PinMAME, `jolypark`, 200 s, coins pressed). **Not reached**:
  no game ever started (Start did not take on the machines tried, natively or in
  VPinball), so what a game in play sends (the effects) was not seen; only the coin, the
  attract mode, the volume steps and the stops. The audio itself was not listened to.

### Inder's sound boards (`"INDER"`, `"INDER2"`)

- **Hardware** (`inder.c`): the MSM5205 boards, a Z80 at 2.5 MHz feeding an MSM5205 from
  four 64 KB sample ROMs through an 8255 (ports A and B: the sample address, port C: the
  MSM5205's reset and strobe; `INDERS0`: Moon Light; `INDERS1`: Clown, Corsario, Mundial
  90, Atleta, 250 c.c.; `INDERS1RANA`: La Rana), and Metal Man's two of them (`INDERS2`:
  an effects CPU and a music CPU, as Spinball's, their successors). Lap By Lap
  (`INDER2`): a Z80 at 2 MHz with two AY8910s.
- **Commands** (`"INDER"`): the game writes the latch (`snd_w`, at `6C20`, not through
  `sndbrd_data_w`); the sound CPUs poll it at `8000` (`sndcmd_r`) and take a byte while its
  bit 7 is set, as Spinball's do. The game sends a command as `8x` and, 4 interrupts
  later, `00` (corsario's game program: `1D46` writes `cmd | 80`, `173B` writes `00`).
  The music programs take `cmd & 3F`, the effect programs of La Rana and Metal Man
  `cmd & 7F` (lists ending at `0D` and `27`).
- **The background music** of the single-CPU programs (Moon Light, Clown, Corsario,
  Mundial 90, Atleta, 250 c.c.; read in corsario's `a-corsar.bin`): the main loop
  (`008D`) reads the latch at `009D`; bit 7 set dispatches the command (`00AB`), bit 7
  clear plays the background music (`0268`, the same routine as command `0C`), from where
  it was cut (the position is saved at `0440` when an effect interrupts it): on the
  machine the music comes back after every effect. A playing sample reads the latch once
  per byte (`03C2`) and any byte with bit 7 interrupts it; between two samples the program
  holds the MSM5205 in reset and reads the latch 32 times (`050E`), keeping a byte with
  bit 7 as the next command. Before, the sweep sent single bytes (`01`..`FF`, stop `00`):
  every file was the background music (40 of 40, all at one level, none from silence),
  and `8F` as the stop silenced it only until the `00` that releases the latch.
- **What rom2altsound sends** (`"INDER"`): as Spinball, every byte with bit 7 set
  followed by `00` (`spinb_released`). On the single-CPU boards, a hook on the sound
  CPU's latch read and on its 8255 writes (shim.c `shim_inder_idle_hook`) answers the
  read the program makes when it has nothing to play with `CF` (`INDER_STOP`: the program
  takes it as its music stop, `0F`, and stays silent) instead of `00`, so that an effect
  ends in silence: the program is "playing" from its first sample address write (8255
  port A or B) until the MSM5205 goes into reset (port C bit 6), and the reads it makes
  while playing or in reset see the latch as it is. After `8C`, the background music
  itself, the hook lets the latch be (`INDER_BACKGROUND`), so `8C` records the music as it
  plays. La Rana's and Metal Man's programs wait for bit 7 when idle, as Spinball's
  (La Rana gets the hook too, harmless: `CF & 7F` is no effect of its program).
- **Sound list** (`"INDER"`): `80`..`BF` (64 commands: the low 6 bits; `C0`..`FF` repeat
  them; `80` is a sound on Moon Light and Clown, their command `00`).
- **Stop** (`"INDER"`): `CF 00`. `& 3F` = `0F`, the music stop of every program (corsario
  `02A7`, metalman's `sound_m1.bin` `00EE`), and `& 7F` = `4F`, no effect. `8F` would also
  play Metal Man's effect `0F`, and `BF` (`& 3F` = `3F`) interrupts its music, which then
  starts again: its idle loop (`009E`) replays it while the flag `2231` is set, which only
  `0F` clears.
- **Lap By Lap** (`"INDER2"`): `snd2_w` stores the byte and pulses the sound CPU's NMI
  (`0066` -> `0256`); the main loop then takes `cmd & 1F` (`0263`: commands `00`..`15`;
  `16`..`1F` do nothing). `00`..`0A`, `0D` and `15` are effects (on either AY; those of the
  first, `0451`, are skipped during a tune or within 5 interrupts of the last one), `0B`,
  `0C`, `0E`..`14` tunes (`0130`), which end at their end mark (`01E3`); while a tune plays
  only `0B`..`15` are taken (`028C`). There is no stop command: the sweep is `00`..`1E`,
  the stop `1F` (`INDER2_IDLE`, taken and ignored), and the board reset that follows a stop
  that leaves sound playing cuts the rest. Before, the sweep `01`..`FF` with the stop
  `00` (itself an effect) went past `1F` into repeats of the first commands.
- **Loops**: audio, sequencer state (the sound CPU's RAM).
- **Measured** (survey settings): moonlght 18 of 40, pinclown 20, corsario 22, mundial
  19, atleta 25, ind250cc 19, larana 12, metalman 38, all from silence, no board reset,
  each the count of commands its program has (dispatch lists read in each sound ROM:
  corsario `01`..`17` without `0F`; moonlght `00`..`14` without `08`, `0A`, `0F`; Metal
  Man's `9F` is an effect one sample byte long). lapbylap 20 of 31 (`09` and `0A` play a
  script that sets the volumes to 0, `16`..`1E` nothing), all from silence. The clones
  (`*fp`) give the same.
- **In VPinball**: **the pack cannot play with PinMAME as it is**: as on Spinball's, the
  game writes its latch directly (`snd_w`, `snd2_w`), never through PinMAME's sound command
  log, so AltSound receives nothing (`ind250cc`: no command in 45 s of attract mode with a
  coin and start). **It plays with the PinMAME change [0010](../pinmame-patches/README.md)**
  (not upstream): `inder.c` `snd_w` logs the byte, once, when the latch changes to a value
  with bit 7 set (as Spinball's; some games park the latch on `8F`, the music stop, between
  sounds, `ind250cc` writes it more than ten thousand times in 70 s), and `snd2_w`
  (Lap By Lap, one NMI per write) logs each write: `00`..`1E`, the pack's ids. **Measured**
  (same bench): `metalman` 3 of 3 lookups found (`85`, the coin), `lapbylap` 5 of 5 (`09`,
  `0A`, `0C` three times: its attract tune), `ind250cc` 7 of 7 (`85` three times, `8F` four
  times). Before the change, no lookup at all (stock PinMAME, `metalman` and `lapbylap`, 200 s each, coins pressed). **Not reached**: as on Spinball's,
  no game started (Start did not take), only the coin, the attract mode and the stops;
  the audio itself was not listened to.

### Inder's first machines (`"INDER0"`, `"INDER1"`): game-driven

- **Hardware**: no sound CPU; the game's Z80 writes an SN76489 at `4B00` (Brave Team,
  `INDER0`, through `core_revbyte`) or an AY8910 at `4B00`/`4B02` (Canasta '86, `INDER1`).
  The machine starts no sound board (`sndbrd_0_init` is never called), so the run used to
  end with "no sound board on this machine".
- **The sound layer** (`gamesound::inder`, [game-driven boards](common.md#game-driven-boards)):
  Brave Team's timer interrupt plays three voices, each a pointer to its next note (3
  chip bytes), a count and a delay; a sound is a 12-byte descriptor (three note lists, the
  first right after it, and three counts), started by `LD HL,desc; CALL 1617`, which
  silences the chip (`174D`: 4 bytes from `1613`) and sets the voices
  (`4010`..`4015`, `400A`..`400F`, `4001`..`4003` on, `4004`/`4006`/`4008` delays). The
  catalog is every valid descriptor a `LD HL` or `LD DE` names (16; `13D8` reaches some
  through a table). Canasta's has an effect channel (`CALL 16FB`: tone and volume
  registers cleared, pointer `4004`, on `4001`) and a music channel (`CALL 173A`: pointer
  `4011`, on `4002`, delay `4013`), each a script of AY register writes (Lap By Lap's
  sound program has the same two routines): 13 effect scripts and 3 musics, the operands
  of `LD HL` before the calls.
- **Requests and stop**: the routines' own writes, as pokes into the game's memory map
  (RAM and chip, `Send::Pokes`); the stop turns every voice or channel off and silences
  the chip as the routines do (SN76489: the 4 bytes of `1613`; AY: mixer off, volumes 0).
  The ids are the descriptor and script addresses.
- **Measured** (survey settings): brvteam 16 of 16 (15 files, 1 blip; `1C8C` is a sound
  whose notes are volume-off bytes), canasta 15 of 16 (`1D30` is the game's silencing
  script: volumes 0), all from silence; the free play clones the same.
- **In VPinball**: **the pack plays with PinMAME master** (vpinball/pinmame#813, merged
  2026-11-05; no patch needed). No command exists on these machines, so `inder.c`
  (`inder_findSounds`) finds the sound routines in the program by their code (Brave Team:
  `PUSH HL; PUSH BC; CALL silence; ... LD (voice pointer),DE` at `1617`; Canasta '86: the
  effect routine at `16FB` and the music routine at `173A`, each ending with the store of
  `HL`) and puts a write handler on the pointer they store. A write made by code inside one
  of those routines is a command and is logged as the pack's id (Brave Team: the descriptor
  address, the pointer plus 11; Canasta: the script address); the timer interrupt advancing
  the same pointer is not. **Measured** (Docker bench, VPinball 10.8.1-6577 with libpinmame
  built from PinMAME master 1e0703dd, the real tables with the pack made by rom2altsound,
  coins, Start and a ball played): `canasta` 76 lookups, 76 found, 0 failed, on 11 ids
  (`1E8D` 22 times, `1EA6` 16, `1C02` 10, `1BD8` 8, `1B10` 5, `1C2C` 4, `1B67` 4, `1B3D` 3,
  `1BB5` 2, `1EB3`, `1D3D`); `brvteam` 97 lookups, 97 found, 0 failed, on 10 ids (`17B8` 25,
  `1FB6` 22, `18E4` 22, `1F0A` 13, `1E5E` 7, `198C` 3, `1938` 2, `1DDA`, `1B6C`, `1A34`). The
  audio itself was not listened to. The detection is by code pattern, so a set whose routines
  differ from these (only the sets in the driver were tried: `brvteam`, `canasta`) is not
  found and logs nothing.

## <a name="sndbrd_nuova"></a>SNDBRD_NUOVA

Nuova Bell sound board (6803 + DAC) · PinMAME interface `NUOVA` (`src/wpc/nuova.c`) ·
status ✅ · 6 sets, 6 games, 6 sound ROM ids, 1986-1988, Nuova Bell Games · e.g. F1 Grand
Prix (`f1gp`), Skill Flight (`skflight`), Cobra (`cobra`), Top Pin (`toppin`)

- **Hardware**: Bally -35 game hardware (`MDRV_IMPORT_FROM(by35)`), a 6803 at 3.58/4 MHz
  (`snd_readmem`, RAM `0080`-`00FF`, `MRA_RAM`), an unsigned DAC on port 1 (`dac_w`,
  `DAC_0_data_w`), banked sample ROMs (`bank_w`); F1 Grand Prix has a second 6803, U-Boat
  65 an 8752 and a TMS5220.
- **Commands**: the game writes nibbles on the Bally lines (`by35.c`,
  `sndbrd_0_data_w(0, data & 0x0f)`) and the strobe with `sndbrd_0_ctrl_w`;
  `nuova_ctrl_w` pulses the 6803's timer input. The manual handler `nuova_man_w`
  ("needs two nybbles sent in perfect sync"): the strobe, the high nibble, 50
  timeslices, the low nibble. One byte = one command.
- **Stop, boot, volume**: as the common part; the DAC's DC stays in the WAVs.
- **Loops**: audio, sequencer state (6803 RAM).
- **Measured**: `f1gp`, 15 of 40, all from silence ([board support](../board-support.md)).
- **Limits**: only the quick survey.
- **In VPinball**: **plays as written**: `nuova.c` runs on `by35.c`, which since
  vpinball/pinmame#717 logs one byte per command, and the generation is `GEN_BY35`, which
  libaltsound takes one byte at a time ([In VPinball](common.md#in-vpinball)): measured on
  `cobra`, `01 70 01 60` looked up as `0001 0070 0001 0060`. VPinball builds before
  2026-10-07 (libaltsound before f908262) pair them. Not played in VPinball itself.

## <a name="sndbrd_mrgame"></a>SNDBRD_MRGAME

Mr. Game sound board (two Z80, DAC, M114S, TMS5220) · PinMAME interface `MRGAME`
(`src/wpc/mrgame.c`) · status ✅ · 5 sets, 4 games, 4 sound ROM ids, 1988-1990, Mr. Game
(Italy) · e.g. Dakar (`dakar`), Motor Show (`motrshow`), Mac Attack (`macattck`), World
Cup '90 (`wcup90`)

- **Hardware**: a 68000 game CPU; two Z80 sound CPUs at 4 MHz (RAM `FC00`-`FFFF`, and
  `7C00`-`7FFF` on the second CPU of generation 2, `MRA_RAM`), two DACs written through
  `DAC_DC_offset_correction_data_16_w` (PinMAME already AC-couples them), an M114S
  wavetable chip, a TMS5220 on generation 1.
- **Commands**: the 68000 writes the latch directly (`sound_w`, a 16-bit handler in its
  memory map): three writes per command, bit 7 set, cleared, set; the cleared-to-set
  transition fires the sound CPUs' NMI. **Not through `sndbrd_data_w`**: the interface has
  no data handler. The manual handler `mrgame_sndcmd` reproduces the three writes
  (`data | 0x80`, `data`, `data | 0x80`), so one byte of the sweep is one command (its low
  7 bits).
- **Sound list**: raw sweep `01`..`FF`: `80`..`FF` are the same commands as `00`..`7F`
  (bit 7 is the strobe): the twin test pairs them.
- **Loops**: audio, sequencer state (Z80 RAM).
- **Measured**: `dakar`, 26 of 40 ([board support](../board-support.md)); full extractions: `dakar` 47 sounds, 4 loops,
  `wcup90` 42 sounds, 6 loops, `motrshow` 77 sounds, 7 loops, `macattck` 72 sounds, 5 loops, 2 twins (13 to 18 minutes
  each). Every id the games sent in a played game (`dakar` `72` `12` `08` `73`, `macattck` `13`, `wcup90` `13`, `motrshow`
  eleven ids) has its file; `6F` (`macattck`, `motrshow`) has none. `wcsoccer` is not a Mr. Game: it is Gottlieb's World
  Challenge Soccer (GTS3).
- **Limits**: the sweep could stop at `7F`. A pack file is named after the 7 low bits.
- **First start**: with no nvram file the game does not leave its error loop (no lamp, no solenoid, in PinMAME 3.6
  as in master) unless the operator switch CPU SW1-1 is read "off" on its first read, to hard-reset the CMOS;
  [patch 0012](../pinmame-patches/README.md) answers it. `dakar`, `motrshow`, `macattck` and `wcup90` then start
  from a fresh nvram.
- **In VPinball**: **the pack plays with patch 0013** (and 0012 on a fresh nvram), not in a PinMAME without them: the game's writes go to `sound_w`, never through
  `sndbrd_data_w`, so AltSound received nothing; the patch logs the command (7 low bits, once, on the edge
  that fires the NMI). Measured on `motrshow` in the VPinball bench (real table, 10.8.1-6577): 56 lookups found,
  1 miss (`6F`, no sound in the pack); the ids are looked up as one byte per command (`0015`, `0055`...).

## <a name="sndbrd_jvh"></a>SNDBRD_JVH

Jac Van Ham sound board (6802 + AY-3-8912) · PinMAME interface `JVH` (`src/wpc/jvh.c`) ·
status ✅ · 3 sets, 3 games, 2 sound ROM ids, 1986-1987, Jac Van Ham (Royal) · e.g. Ice
Mania (`icemania`), Escape (`escape`), Movie Masters (`movmastr`)

- **Hardware**: a TMS9980 game CPU; a 6802 at 1 MHz (`snd_readmem`, RAM `0000`-`007F`,
  `MRA_RAM`) with a 6522 VIA and an AY-3-8912 written through the VIA (`jvh_via_a_w`).
- **Commands**: the game sets the command bit by bit (`snd_w`) and writes it with
  `sndbrd_0_data_w` when bit 5 is written. `jvhIntf`'s manual handler is the data handler
  `jvh_data_w`: only bits 0-5 are kept, inverted, put on the VIA's port A as a level, with
  no interrupt; a command that would read `00` is replaced by `FF` ("avoid passing in 0x00
  as a command because it stops all sound forever").
- **What rom2altsound sends** (`board_sends`, `"JVH"` sub-type 0): each command, then
  `3F`, which the handler turns into "no line" (`FF` on the port): the program acts on a
  change of the level. Before (0.2.3), one byte per command, the level left on.
- **Sound list**: `01`..`3E`, the six lines (`sweep`).
- **Loops**: audio, sequencer state (6802 RAM).
- **Measured** (survey settings, [board support](../board-support.md)): `icemania` 17 of
  40, `escape` 40 of 40, all from silence (icemania 1 of 40 before). The game's boot sends
  no byte, so the idle value was found by trying: `3F` and `00` after a command both work.
- **Limits and what is missing**: no stop command known (a board reset after each sound).
- **In VPinball**: **the pack plays from VPinball master 3abe805 on**, not in 10.8.1-5436 and older:
  their libaltsound has no case for `GEN_ZAC1` and joins the bytes two by two ([In VPinball](common.md#in-vpinball)).
  Measured on `escape`: the game sent `01 00 02 00 01 02 00`, AltSound looked up `0100
  0200 0102`; with one byte per command
  ([vpinball/libaltsound#20](https://github.com/vpinball/libaltsound/pull/20), in VPinball master from 3abe805) it
  looks up `0001 0000 0002 0000 0001`.

## <a name="sndbrd_jvh2"></a>SNDBRD_JVH2

Jac Van Ham Formula 1 sound board (two 6809, YM2203, YM3812, DAC) · PinMAME interface
`JVH` (`src/wpc/jvh.c`, sub-type 1) · status ✅ · 1 set, 1 game, 1 sound ROM id, 1988, Jac
Van Ham (Royal) · e.g. Formula 1 (`formula1`)

- **Hardware**: a TMS9995 game CPU; two 6809 at 2 MHz (RAM `6000`-`63FF` and
  `0000`-`00FF`, `MRA_RAM`), a YM2203, a YM3812, a DAC (on the second VIA, whose port B
  sets a mixer volume, `vol2_w`).
- **Commands**: the game writes the byte with `sndbrd_0_data_w` (output `0x85` of its
  CRU map); `jvh_data_w` on sub-type 1 latches the whole byte and pulses the first 6809's
  IRQ. One byte = one command.
- **Loops**: audio, sequencer state (6809 RAM).
- **Measured**: `formula1`, 27 of 40, all from silence ([board support](../board-support.md)).
- **Limits**: only the quick survey.
- **In VPinball**: **the pack plays from VPinball master 3abe805 on**, not in 10.8.1-5436 and older:
  their libaltsound has no case for `GEN_ZAC1` and joins the bytes two by two ([In VPinball](common.md#in-vpinball)).
  Measured on `formula1`: the game sent `00 23 23 23 1D`, AltSound looked up `0023 2323`;
  with one byte per command
  ([vpinball/libaltsound#20](https://github.com/vpinball/libaltsound/pull/20), in VPinball master from 3abe805) it
  looks up `0000 0023 0023 0023 001D`.

## <a name="sndbrd_tabart"></a>SNDBRD_TABART

> **PinMAME change available, not upstream:** a patch logs the switch the sound program sees close (and the chime lines), and the pack carries one alias row per switch of a routine; 27 of 27 scripted switches found in VPinball, chimes not yet played. See `docs/pinmame-patches/README.md`; until a VPinball build carries it the pack does not play.

Christian Tabart L'Hexagone board (Z80 + YM2203 + YM3526) · PinMAME interface `TABART`
(`src/wpc/tabart.c`) · status ✅ (switch-driven) · 1 set, 1 game, 1 sound ROM id, 1986,
Christian Tabart (France) · e.g. L'Hexagone (`hexagone`)

- **Hardware**: Gottlieb System 1 game hardware (`gts1.c`); a Z80 at 3.58 MHz
  (`tabart1_readmem`, RAM `4000`-`407F`, `MRA_RAM`), a YM2203 (its ports read the
  game's lines and the switch returns) and a YM3526.
- **Not a command board.** The game writes its lines with `sndbrd_0_data_w` (`gts1.c`
  `snd_w`, on a lamp change: game over, tilt, the three chime solenoids and the sound DIPs;
  `tabart_data_w`: `data ^ 0xC7`) and its switch strobe with `sndbrd_0_ctrl_w`, which on
  strobe 1 raises the Z80's NMI. The sound program (`hexagone.bin`, read with a Z80
  disassembler) plays on what it sees of the playfield: its NMI (`0066`) reads YM2203
  port B, the switch returns of the strobed row, and port A, the game's lines (`$4022`);
  the next four YM2203 timer interrupts (`01BD`) read rows 2 to 5 as the game's strobe
  moves on. The main loop (`0381`) finds a newly closed switch (`0209`: each row XOR its
  last state, AND the new one) and, with the outhole open (port A bit 4: tabart.c
  `core_getSw(66)`), plays the routine of the table at `1083` for it (`044D`: row × `12`,
  bit × 2; `1080` is "none"). Eleven of them (table `02E7`: drop targets) play once until
  their bank opens again. With the outhole closed (the bonus count), each chime line plays
  the chimes' routine (`03D3` → `04B6`). The two sound DIPs (port A bits 5 and 6, `snd_w`:
  `core_getDip(3) & 0x90`, "Sound 1" and "Sound 2" in `gts1games.c`) choose the mode: both
  giving `00` the program plays its tune over and over (`04CE`: every sound in turn), `20`
  a background tune after each sound (`0422`), `40` a call about every minute (`03E8`),
  `60` both. The manual handler (`tabart_manCmd_w`, sub-type 0) alternates a byte for port
  B and a pulse of the NMI: no command reaches the program that way.
- **PinMAME's switch returns**: `ym2203_port_b_r` returned `swMatrix` as is, while the
  returns are active low (the game CPU reads a closed switch as 0, `gts1.c` `port_w`) and
  the program inverts what it reads (`00AE`, `012C`: `CPL`), as it inverts the manual
  command (which `ym2203_port_b_r` already returns inverted). Every open switch looked
  closed: after each sound CPU reset all of them made an edge at once, which played a
  switch's sound and, with PinMAME's default DIPs (mode `60`), the background tunes after
  it (the "tune" heard from 1 s into the boot before), a switch played its sound when it
  opened, and the drop target banks never reset. Fixed in the fork (`tabart-switch-returns`, merged into
  `bsmt2000-lle`): `~swMatrix[swStrobe]`. With it, the boot is silent and a switch plays
  when it closes.
- **What rom2altsound sends** (`src/gamesound.rs`, `tabart`; the game-driven method, the
  game left running in attract mode for its strobe): both sound DIPs off (DIP bank 3 bits
  4 and 7 cleared: mode `40`, no tune, no background), then the lines the game writes in
  attract mode with them (`00`, through `sndbrd_data_w`, once: the game writes them only on
  a lamp change). A sound is a switch closed for 100 ms, then opened (`PinmameSetSwitch`):
  one per routine of the table (the first switch that plays it); the chimes are the 10's
  chime line on, then off (`sndbrd_data_w` `04`, then `00`) with the outhole (switch 66)
  held closed around it. **Stop**: the board reset (the program has no stop; a routine
  plays to its end, and the reset also restarts the minute's call).
- **Ids**: PinMAME's switch number, its decimal digits as hex digits (`0x41` is switch
  41: `m2sw`, bit × 10 + row), and `0xC4` for the chimes. They are not sound commands:
  AltSound never receives them.
- **Measured** (`--max-secs 5`): hexagone 14 of 15, all from silence, all different (0.8
  to 4.9 s; 10 run to the 5 s cap, their tunes are longer); before: a raw sweep, 31 of 40,
  22 not from silence, 5 distinct levels.
- **Limits**: switch 1's routine (`05FB`, notes on the YM2203 from the data at `0EF4`)
  writes its instrument and keys its notes (traced on the YM2203's ports) but PinMAME's
  output stays at the idle level: no file, not explained. The background tunes of mode
  `20` (`0879`, `088F`, `08A5`, `08BB`, chosen by the timer count) and the tune of mode
  `00` (every routine in turn) are not recorded; the minute's call is switch 70's routine
  (`05D2`).
- **In VPinball**: **the pack does not play, in any VPinball so far**, and no row can make it: what is logged is
  the line and chime state (`gts1.c` `snd_w`: bit 6 game on, bit 3 tilt, bits 0-2 the chimes, bits 4 and 7 the sound DIPs), and the pack's ids are switch numbers;
  up to 10.8.1-5436 libaltsound has no case for generation 0 (none) and joins the bytes two by two
  ([In VPinball](common.md#in-vpinball)). Measured on `hexagone`: the game sent `50 50 50...`, AltSound looked up `5050`; with one byte per command
  ([vpinball/libaltsound#20](https://github.com/vpinball/libaltsound/pull/20), in VPinball
  master from 3abe805) it looks up `0050`. Played in VPinball 10.8.1-6577 on the
  L'Hexagone table (240 s, coin and start): AltSound looked up `0050` 29 714 times, `0010`
  803 times and `0058` (no row) 11 times: those are the line states (game on with a DIP,
  the DIP alone, tilt with a DIP), and the first two are the ids of the switch 50 and 10
  sounds only by chance, so the pack plays them over and over for nothing. The sounds the
  game makes (a closed switch, found by the sound CPU in its own switch matrix) never reach AltSound: only an
  upstream change (PinMAME logging the switch returns the sound program reads, or VPinball
  sending them) could, not rows.

- **Played in VPinball with the patched PinMAME** (the fork's `altsound-tabart` branch: it logs, as a sound command, the number of each switch the sound program finds newly closed with the outhole open, and `C4`/`C2`/`C1` for a chime line raised with the outhole closed). The switch that closes is not always the sweep's: several switches play one routine, so the pack carries alias rows with the same file (`switch_routine_aliases`: `33` as `50`; `21`, `23`, `24` as `20`; `64` as `73`; `11`, `13`, `14` as `10`; `44` as `51`; `71`, `74` as `70`; `31`, `60`, `61` as `30`; `C2`, `C1` as `C4`: the program calls the same routine `04B6` for the three chime lines). Measured in the Docker bench (VPX 10.8.1-6577, the table's script extended with a timer that closes and opens each switch, `tools/vbs/switch_sequencer.vbs`): the 27 switches `41 10 54 02 03 73 50 20 30 40 51 70 43 33 21 23 24 64 11 13 14 44 71 74 31 60 61` each gave one `Found 1 sample(s)` with the right file (without the aliases the 14 alias switches gave `FAILED No sample(s)`); with the outhole closed no switch gives a lookup. The chime rows are never played, and cannot be: with the patched lib traced on every write of the game's lines and solenoids (scripted switches, a ball drained through the table's own `Drain_Hit` several times, and about ten balls of real play, scores moving, thousands of writes with the outhole closed), L'Hexagone's game ROM never switches its chime solenoids 3 to 5 (the lines' bits 0 to 2 stay 0), so `C4`, `C2` and `C1` are never logged; the patch's chime branch (`0xC0 | line` with the outhole closed, the sound program's `03D3` loop) is dead code for this game. Two ids are looked up without a row, both legitimate: `0001` is switch 01 (coin 1: the program's routine `05FB` exists but the sweep recorded no sound for it, see Limits) and `0063` is switch 63 (the rollovers `Sw63A`/`Sw63B`: the program's table maps it to "none", `1080`, so it is silent by design); AltSound only warns about them.

## <a name="sndbrd_tabart2"></a>SNDBRD_TABART2

Christian Tabart Sahara Love board (Z80 + AY-3-8912) · PinMAME interface `TABART`
(`src/wpc/tabart.c`, sub-type 1) · status ✅ · 1 set, 1 game, 1 sound ROM id, 1984,
Christian Tabart (France) · e.g. Sahara Love (`sahalove`)

- **Hardware**: Gottlieb System 1 game hardware; a Z80 at 19.6608/8 MHz
  (`MACHINE_DRIVER_START(TABART2)`, RAM `4000`-`407F`, `MRA_RAM`), an AY-3-8912 whose port
  A reads the command (`ay8912a_r`); a periodic NMI at about 150 Hz.
- **Commands**: the game writes its lines with `sndbrd_0_data_w`; `tabart_data_w` builds
  the command from them and DIP bank 3 (sub-type 1). The manual handler (sub-type
  non-zero) only stores the byte as the command: no strobe, the program reads the latch
  at every NMI.
- **What rom2altsound sends** (`tabart_sends`): the game's path, `sndbrd_data_w` with the
  lines, then `00`, the idle lines (sahalove's boot: `48`, then `00`). Until 0.2.3 the
  manual command stored the byte as the command itself, unconverted, and nothing put the
  lines back to idle.
- **Sound list**: `01`..`0F` and `40`..`4F`, the lines `tabart_data_w` reads (bits 0-3
  and 6).
- **Stop, boot and resets**: board reset after each sound (the lines are already idle).
- **Loops**: audio, sequencer state (Z80 RAM).
- **Measured** (survey settings, [board support](../board-support.md)): `sahalove` 28 of
  31, all from silence, 17 levels (before: 40 of 40, 39 not from silence, all at -17.0
  LUFS).
- **Limits and what is missing**: no stop command known (the board reset is enough).
- **In VPinball**: **the pack plays from VPinball master 3abe805 on, on its plain rows**. What PinMAME logs is the byte gts1.c `snd_w` writes through `sndbrd_0_data_w`: the game-over line (`0x40`), the tilt (`0x08`) and the three chime lines (bits 0-2), plus `core_getDip(3) & 0x90`. That last term is always 0 on Sahara Love: its sound DIPs are bank 3 bits 0-3 (`Sound 1`..`Sound 4`, read by `tabart_data_w` into the command's high nibble), and bits 4 and 7 are not DIPs of this game (`Controller.Dip(3)` set to `10` or `90` from the script: `core_getDip(3)` stays at its defined bits, and 386 lookups after the last change were still `0040`; set to `0F` it reads `0F` and the logged byte is unchanged). So the pack's ids (`01`..`0F`, `40`..`4F`, the lines alone) are what the game logs for any DIP setting, and the rows `0x10|xx`, `0x80|xx`, `0x90|xx` that earlier packs carried (`sound_dip_aliases`, 84 rows) are gone. Up to 10.8.1-5436 libaltsound has no case for generation 0 (none) and joins the bytes two by two ([In VPinball](common.md#in-vpinball)). **Played in VPinball** (Docker bench, VPX 10.8.1-6577, the Hexagone table shell with `cGameName = "sahalove"`, stock PinMAME, `sahalove` and `gts1` ROM sets, coin and start, 56 switches `10`..`77` closed from the table script, plunger and flippers, 6 minutes): the game started and ran. AltSound looked up `0040` (game on, no chime, no tilt) 1393 times and `0000` (game over) 41 times, both without a row (the idle line states: only a warning), and `0048` (game on and tilt), `0044`, `0042` and `0041` (a run of chime lines about a second after switch 62 closed) once each, all four found with the pack's `0x4x` files. The DIP bits did not appear: with the sound DIPs left at their default the lines carry none, and setting `Controller.Dip(3)` from the script (`10`, `80`, `90`) did not change the logged ids (still `0040`), so the `0x10|xx`, `0x80|xx` and `0x90|xx` rows were not exercised.

## <a name="sndbrd_tabart3"></a>SNDBRD_TABART3

Christian Tabart Le Grand 8 board (Z80 + AY-3-8912) · PinMAME interface `TABART`
(`src/wpc/tabart.c`, sub-type 2) · status ✅ · 1 set, 1 game, 1 sound ROM id, 1985,
Christian Tabart (France) · e.g. Le Grand 8 (`grand8`)

- **Hardware**: Gottlieb System 80 game hardware (`gts80games.c`, `INIT_S80(grand8, ...)`),
  the same Z80 + AY-3-8912 board as Sahara Love.
- **Commands**: as Sahara Love; `tabart_data_w` builds the command with DIP bank 4
  (sub-type 2) instead of 3.
- **What rom2altsound sends**, **sound list**, **stop**: as Sahara Love.
- **Measured**: `grand8` 26 of 31, all from silence (before: as sahalove, one tone)
  ([board support](../board-support.md)).
- **Limits and what is missing**: as Sahara Love.
- **In VPinball**: the machine runs as `GEN_GTS80`, so libaltsound drops `00` and takes
  every other byte as an id (grand8: `05 05 05 04 07` among 2350 `00`, looked up as such)
  ([In VPinball](common.md#in-vpinball)); these are the game's raw line writes, not the
  converted command, and whether they equal the pack's ids was not determined. Not played
  in VPinball itself. **Played in VPinball** (same bench as Sahara Love, `cGameName = "grand8"`,
  `sys80.vbs`, `grand8` and `gts80` ROM sets, coin 17 and start 47 from the script, then the
  switches `10`..`77`, 5 minutes, with PinMAME traced on every write of the sound latch):
  **the game plays no sound at all with PinMAME's default DIPs.** Its System 80 operating
  system writes the sound code (`E0 | ~n`) to RIOT U6 port A (`$0300`) only if the first byte
  `$28` of its DIP copy has bit 7 set, and `$28` is the byte of DIP bank 3 as `riot6532_0a_r`
  returns it reversed, so DIP S25 (bank 3, bit 0: `Controller.Dip(3) = 1`) is the game's sound
  switch (a stock run logged `00` 13 422 times and the power-up `0F`). With it on, the game
  logs, as `gts80.c` `riot6532_2a_w` inverts and filters the write (`~data & 0x10` strobe,
  nibble `~data & 0x0F`, Q from lamp matrix row 1 bit 1, which stayed 0), the plain nibbles:
  `07` every 1.7 s (from the game program, `13E5`, also during play), the scoring tones `0B`,
  `0C`, `0D`, `0A`, `08` (the operating system's score routine, `3E9E`, one per scoring switch:
  switches 10 to 12 `0B`, 13 `0C`, 15 `0A`, 16 `0D`...) and a burst of `06` (about 20 s, at
  switches 35 to 40 and 67, from `13E5`), and `0F` at power-up (the operating system's
  initialisation write). AltSound looked them up as `0006` 66, `000B` 43, `000C` 42, `000D` 36,
  `0008` 4, `000A` 2 and `000F` once, all found with the pack's `0x0n` files, and `0007` 72
  times without a row (the sweep records `07` as "no sound": silent). The pack's `0x4n` rows are
  not reachable by the game: `tabart_data_w` reads bit 6 for the command's top bit and the game
  never sets it. `01` to `05`, `09` and `0E` were not seen in 5 minutes.

## <a name="sndbrd_hankin"></a>SNDBRD_HANKIN

> **PinMAME change available, not upstream:** a patch logs the sound nibble on the CA2 strobe; measured on four Hankin games. See `docs/pinmame-patches/README.md`; until a VPinball build carries it the pack does not play.

Hankin sound board (6802 + wavetable) · PinMAME interface `HNK` (`src/wpc/hnks.c`) ·
status ✅ · 5 sets, 5 games, 5 sound ROM ids, 1978-1981, Hankin · e.g. FJ Holden
(`fjholden`), Orbit 1 (`orbit1`), Howzat (`howzat`), The Empire Strikes Back (`empsback`)

- **Hardware**: a 6802 at 900 kHz (`hnks_readmem`, RAM `0000`-`007F`, `MRA_RAM`) with a
  6821 PIA; the sound is a 32-step waveform from a wavetable ROM, played by PinMAME's
  mixer at a rate set by the program (`start_samples`; the file header says the waveform
  and the 16000 Hz base frequency are guesses).
- **Commands**: the game (Bally -35 style CPU board, `by35.c`) writes a nibble with
  `sndbrd_0_data_w(0, data & 0x0f)` and the strobe with `sndbrd_0_ctrl_w` (PIA CA1). The
  manual handler `hnks_manCmd_w`: strobe low, the data, strobe high. Only PA0-PA3 are read
  (`hnks_data_w`: `data & 0x0f`): **16 commands**.
- **Sound list**: raw sweep `01`..`FF`: the 15 non-zero nibbles, each repeated for every
  high nibble (twins).
- **Loops**: audio, sequencer state (6802 RAM).
- **Measured**: `fjholden`, 38 of 40 ([board support](../board-support.md)).
- **Limits**: only the quick survey; the sweep could stop at `0F`.
- **In VPinball**: **the pack does not play as written, in any VPinball so far**: the command nibbles match, but `by35.c` `pia1b_w` logs every write of the shared lines, so solenoid writes hit pack ids too; and up to 10.8.1-5436 libaltsound has no case for
  `GEN_HNK` and joins the bytes two by two ([In VPinball](common.md#in-vpinball)).
  Measured on `empsback`: the game sent `00 ... 01 02 03 04 05`, AltSound looked up `0000
  ... 0102 0304`; with one byte per command
  ([vpinball/libaltsound#20](https://github.com/vpinball/libaltsound/pull/20), in VPinball master from 3abe805) it
  looks up `0001 0002 0003 0004`.
  **Played in VPinball 10.8.1-6577 (master, one byte per command) on `empsback`** with the
  pack as written (223 rows `01`..`FF`; `0D` and `0E` are silent and have no row): in 240 s
  of attract and a credit, AltSound's log shows 10385 lookups, every one a nibble `00`..`0F`.
  `0F` (the idle value of the lines) 9701 times, `02` 108, `04` 37, and so on, `00` 271 times
  (no row, nothing to play), `0D` 18 and `0E` 16 (no row). So **no row or alias can fix this
  family**: PinMAME's `by35.c` `pia1b_w` still calls `sndbrd_0_data_w(0, data & 0x0f)` on
  every write of the shared solenoid/sound lines, and the HNK board is not in the `sndCmdMode`
  switch of `by35_init` (only BY32, BY51, BY56, BY61, BY45, 51N, 61N and Nuova have it), so
  solenoid pulses and the idle `0F` are looked up as if they were commands, and a real
  command cannot be told from them. The strobe that makes a write a command is `CA2`
  (`pia1ca2_w` → `sndbrd_0_ctrl_w`, `BY35HW_SCTRL`); logging the nibble when it rises, like
  `by35_sndCmd` does for the other boards, is a change in PinMAME, not in the pack (not
  proposed upstream, not tested). Until then the pack plays the wrong sounds at the wrong times
  in VPinball, which is why the family stays `partial`.
  **Orbit 1 (`orbit1`) with the patch**, on a shell of the FJ Holden table with `cGameName`
  changed (VPinball 10.8.1-6577, Docker bench, script closing switches 1 to 64 one at a time,
  twice over 330 s): 52 lookups found, ids `0001` 10, `0002` 17, `0003` 5, `0004` 5, `0005` 1,
  `0009` 4, `000A` 4, `000C` 3, `000F` 3; the only lookup that failed is `0000` (5 times, the
  nibble 0 has no row by design). Rows never reached: `0006` `0007` `0008` `000B` (`000D` and
  `000E` have no row). No idle-`0F` flood any more (3 `0F` in 330 s). Not listened to.

## <a name="sndbrd_grand"></a>SNDBRD_GRAND

Grand Products 301/Bullseye board (6802 + DAC) · PinMAME interface `GRAND`
(`src/wpc/by35games.c`) · status ✅ · 4 sets, 1 game, 1 sound ROM id, 1986-2021, Grand
Products Inc. · e.g. 301/Bullseye (`bullseye`)

- **Hardware**: Bally -17 game hardware; a 6802 at 3.58/4 MHz (`gpsnd_readmem`, RAM
  `0000`-`007F`, `MRA_RAM`), a PIA whose port A is an unsigned DAC (`DAC_0_data_w`).
- **Commands**: the game writes a whole byte at `0080` with `sndbrd_0_data_w` (`by35.c`,
  `install_mem_write_handler(..., sndbrd_0_data_w)` for `SNDBRD_GRAND`); `grand_data_w`
  adds bit 7 from DIP 4 ("Sound mode": chimes or effects) and calls `grand_man_w`, which
  latches the byte and raises the 6802's IRQ. The manual handler is `grand_man_w` itself:
  the sweep's bit 7 replaces the DIP's.
- **Loops**: audio, sequencer state (6802 RAM).
- **Measured**: `bullseye`, 39 of 40 ([board support](../board-support.md)).
- **Limits**: only the quick survey.
- **In VPinball**: **plays as written**: the machine runs as `GEN_BY17`, which libaltsound
  takes one byte at a time ([In VPinball](common.md#in-vpinball)); AltSound gets the
  game's byte before the DIP bit is added: with the DIP off, the same as the pack's ids
  `01`..`7F` (bullseye: `13` looked up as `0013`). Not played in VPinball itself.

## <a name="sndbrd_jeutel"></a>SNDBRD_JEUTEL

Jeutel sound board (Z80 + AY-3-8910 + TMS5110) · PinMAME interface `JEUTEL`
(`src/wpc/jeutel.c`) · status ✅ · 3 sets, 3 games, 2 sound ROM ids, 1983-1984, Jeutel ·
e.g. Le King (`leking`), Olympic Games (`olympic`), Papillon (`jpapillon`)

- **Hardware**: two Z80 game CPUs; a Z80 sound CPU at 4 MHz (RAM `4000`-`43FF`,
  `MRA_RAM`), an AY-3-8910 and a TMS5110 speech chip.
- **Commands**: the game writes the byte on a PPI port with `sndbrd_data_w`
  (`ppi2_portc_w`) and the control lines with `sndbrd_ctrl_w` (`ppi2_porta_w`, bits 6-7):
  `jeutel_ctrl_w` resets the sound CPU on bit 0 low and drives its NMI with bit 1. The
  manual handler `jeutel_manCmd_w`: the byte, then control `3` (NMI on), then `1` (NMI
  off).
- **Loops**: audio, sequencer state (Z80 RAM).
- **Measured**: `leking`, 40 of 40 ([board support](../board-support.md)).
- **Limits**: only the quick survey.
- **In VPinball**: **the pack plays from VPinball master 3abe805 on**, not in 10.8.1-5436 and older:
  their libaltsound has no case for generation 0 (none) and joins the bytes two by two ([In
  VPinball](common.md#in-vpinball)); `leking` sent no sound command in 45 s of attract
  mode with a coin and start, so nothing was measured. AltSound gets every write of the
  PPI port.

## <a name="sndbrd_barni"></a>SNDBRD_BARNI

Barni sound board (6802 + TMS5220 + DAC) · PinMAME interface `BARNI` (`src/wpc/barni.c`)
· status ✅ · 2 sets, 2 games, 2 sound ROM ids, 1985, Barni · e.g. Red Baron (`redbaron`),
Champion (`champion`)

- **Hardware**: two 6809 game CPUs; a 6802 at 3.58/4 MHz (`snd_readmem`, RAM
  `0000`-`007F`, `MRA_RAM`), two PIAs, a TMS5220 (as 5220C) and a DAC.
- **Commands**: the game writes the inverted byte with `sndbrd_0_data_w(0, ~data)`.
  `barniIntf`'s manual handler is the data handler `snd_data_w`: the byte in the latch
  (read at `2000`), CB1 pulsed high then low on the first PIA. One byte = one command.
- **Loops**: audio, sequencer state (6802 RAM).
- **Measured**: `redbaron`, 26 of 40, all from silence ([board support](../board-support.md)).
- **Limits**: only the quick survey.
- **In VPinball**: **the pack plays from VPinball master 3abe805 on**, not in 10.8.1-5436 and older:
  their libaltsound has no case for generation 0 (none) and joins the bytes two by two ([In
  VPinball](common.md#in-vpinball)); `champion` sent no sound command in 45 s of attract
  mode with a coin and start, so nothing was measured. AltSound gets the byte as the board
  receives it (already inverted), the same byte the sweep sends.

## <a name="sndbrd_techno"></a>SNDBRD_TECHNO

Tecnoplay Scramble board (two 6502 + TMS7000, System 80B-like) · PinMAME interface
`TECHNO` (`src/wpc/gts80s.c`, `technoIntf`) · status ✅ · 1 set, 1 game, 1 sound ROM id,
1987, Tecnoplay · e.g. Scramble (`scram_tp`)

- **Hardware**: a Zaccaria-type game CPU (S2650, `zac.c`); the board copies Gottlieb's
  System 80B generation 1 sound board (two 6502, RAM `0000`-`07FF`, `MRA_RAM`; AY-3-8913s,
  an SP0250 speech chip, a DAC) and adds a TMS7000 with its own DAC (comment above
  `techno_locals`; Scramble uses Raven's D and Y ROMs).
- **Commands**: the game writes the byte on its S2650 data port with `sndbrd_0_data_w`
  (`zac.c`, `data_port_w`). `tsns_data_w` (data and manual handler) inverts it ("Data is inverted
  from main cpu") and calls `techno_sh_w`: the latch, both 6502s' IRQ, and the TMS7000's
  IRQ1 when bit 6 is clear. Bit 7 is the game's strobe, sent set then cleared; the
  handler does not filter it ("Doesn't seem to matter much").
- **Loops**: audio, sequencer state (6502 RAM).
- **Stop**: none known: a board reset after each sound (`stop_sends`).
- **TMS7000 interrupt**: `techno_sh_w` asserts the TMS7000's INT1 for each command with
  bit 6 clear (the game's byte `40`..`7F` or `C0`..`FF`, before the inversion). Since
  INT1 is level sensitive ([vpinball/pinmame#721](https://github.com/vpinball/pinmame/pull/721),
  as in MAME's core), a line left asserted made the TMS7000 take the command again after
  every RETI: from `0x42` on its sample played for good, under every later file, and a
  board reset did not stop it, as the line stays held through a reset (catalog run: 120
  of 239 files not clean, 66 cut at 120 s). The fork's `gts80s.c` releases it when the
  TMS7000 takes it (`HOLD_LINE`, as `techno.c` does with INT3): `0x42` is a 3.6 s sample,
  and the full run gives 237 files, none over another sound (24 cut at 120 s, 292 board
  resets, 1690 s wall instead of 6686).
- **Measured**: `scram_tp`, 37 of 40 ([board support](../board-support.md)); the full
  sweep as above.
- **Limits**: only the quick survey; a byte and the same byte with bit 7 changed may be
  the same command.
- **In VPinball**: **the pack plays with PinMAME patch `0011`** ([PinMAME changes](../pinmame-patches/README.md),
  not upstream); without it, as written, no VPinball plays it. The game (`zac.c` `data_port_w`)
  writes every command as a pair of bytes about 0.1 ms apart with the same low five bits, `28 A8`,
  or `FE BE` for a TMS7000 sample, and `3F BF` between commands as an idle frame; the board takes
  both writes (both 6502s read the latch at each, the TMS7000 reads it once, after the first, which
  alone raises its INT1). PinMAME logged every write, so AltSound looked up each command in two
  forms and the idle ids `003F` `00BF` (no row). Measured on `scram_tp` in 10.8.1-6577 (table
  script closing the switches 9 to 64, coin, start, plunger, flippers): 43 lookups, 34 found, 9
  missed (`003F` `00BF`); and, as before, up to 10.8.1-5436 libaltsound has no case for `GEN_ZAC2`
  and joins the bytes two by two ([In VPinball](common.md#in-vpinball)). The patch logs a pair
  once, as its first byte, and nothing for the idle pair: 20 lookups, 20 found, none missed, ids
  `0028` `002D` `00FE` `0027` `001D` `0036` `0038` `0031` `002C` `0029` (a command the game
  sends twice, as `28 A8 28 A8` at boot, is two lookups: the board takes it twice). The pack needs
  no alias row: it has a row for each byte the tool swept (237), and the first byte of a pair has
  the row of what the board plays (`00FE` is the TMS7000 sample with the 6502 sound, `00BE` alone
  would miss the sample). Not checked: the audio itself.

## <a name="sndbrd_tecnoplay"></a>SNDBRD_TECNOPLAY

Tecnoplay X Force board (TMS7000 + Y8950 + DAC) · PinMAME interface `TECNOPLAY`
(`src/wpc/techno.c`) · status ✅ · 2 sets, 2 games, 1 sound ROM id, 1987-1988, Tecnoplay ·
e.g. X Force (`xforce`), Space Team (`spcteam`)

- **Hardware**: a 68000 game CPU; a TMS7000 at 4 MHz (`MACHINE_DRIVER_START(tecno)`), a
  Y8950 (OPL with ADPCM; its sample region `REGION_USER1` has no ROM) and a DAC. X Force's
  sound ROM is not dumped (`sound.bin`, `NO_DUMP`): only Space Team has a sound program,
  which X Force can borrow (`--sound-rom-from spcteam`, [X Force](#tecnoplay-xforce) below).
- **Commands**: the game's 68000 writes a 16-bit word to `016000` (`sound_w`): D0-D7 the
  sound data, D8 the strobe, D9 a reset, D10 the display data clock, D11-D15 auxiliary
  outputs. Read in Space Team's game program: a request (`1D70`) puts the byte on D0-D7
  with the strobe low, then high, and the byte stays on the lines (the display writes of
  the interrupt routine, `0510`, carry it); a "reset" request lowers D9 instead. The
  game's bytes are whole bytes (`35`, `95`, `E3`, `8C`, `F1`, `FF`, `00`...). `sound_w`
  passes the low byte of **every** write to `sndbrd_data_w`, display clocking included
  (the boot's 170413 bytes, all `00`); the handler `tecsnd_data_w` latches a non-zero
  byte and **asserts** IRQ3, a zero byte only clears it. The strobe bit D8 never reaches
  the board.
- **The sound program** (Space Team's `sound.bin`, read with PinMAME's own TMS7000
  disassembler, `cpu/tms7000/7000dasm.c` compiled on its own): everything runs from
  interrupts; between them the CPU sleeps in `IDLE` (`DB4A`). INT3 (`E049`) reads the
  command on port A: `00` back to the silent sound 0 (`E0EB`), `01`..`3F` the effects
  (low nibble the sound, bits 4-5 its variants: repeated or held), `40`..`7F` the DAC
  samples (low nibble, `E26D`; `4F` stops the sample, `DC38`; bits 4-5 ignored),
  `80`..`FF` the effects (`E101`): `81`/`82` switch an output latch bit, `80` ends the
  effect, `83`..`DF` play instrument `cmd & 7F` on channels 0 and 1 together (two layered
  voices) with a note from the table at `E1A4`, `E0`..`FF` play a sequence of notes
  (pointers at `FEDA`, stepped by Timer 1). The tunes are `31`..`38` (`35` the attract
  tune), on channels 0 and 2-5 plus the Y8950's rhythm mode on 6-8. INT2 is the CPU's
  Timer 1 (`E688`, the voice update, about 1.45 kHz), INT1 the Y8950 (`DBB8`: timer B
  steps the tunes, timer A plays the samples at 6.25 kHz). The program drives the
  TKY2016 exactly as a Y8950/OPL (operators, `A0`-`C8`, `BD`, timers); it never touches
  the ADPCM, keyboard or I/O registers, so nothing in it tells the two apart.
- **What PinMAME lost** (why the board played only the first notes of a command before
  the PinMAME of 2026-10-10): `cpu/tms7000/tms7000.c` only looked at the interrupt lines
  at the start of a timeslice that followed a `tms7000_set_irq_line` call, kept a line
  asserted after its interrupt was taken, and its Timer 1 did not wake a CPU in `IDLE`;
  a reset left the CPU asleep and allocated a new timer every time (a crash after about
  250 board resets); the Y8950 (`sound/fmopl.c`) kept its BRDY flag on its IRQ output
  from reset, so the timer flags made no edge; and `tecsnd_data_w` could not deliver the
  command `00`. rom2altsound worked around it with a 50 kHz shim tick and a port A hook.
  All of it is fixed upstream, by rom2altsound's PRs merged on 2026-10-10:
  [vpinball/pinmame#719](https://github.com/vpinball/pinmame/pull/719) (every command
  delivered, `00` included, INT3 held until taken),
  [#720](https://github.com/vpinball/pinmame/pull/720) (BRDY no longer drives the Y8950's
  IRQ output) and [#721](https://github.com/vpinball/pinmame/pull/721) (TMS7000
  interrupts taken from IOCNT0's flags, Timer 1 wakes the CPU, a reset leaves `IDLE`, one
  timer). The shim is gone: rom2altsound sends the commands with `sndbrd_manCmd` as on
  every other board, and gets the same results.
- **What PinMAME still got wrong** (found 2026-10-10, by disassembling the whole sound
  program and logging every Y8950 write): three instructions of the TMS7000 core
  (`cpu/tms7000/tms70op.c`). `SUB`/`SBB` computed source - destination (and `SBB`
  subtracted the carry, not the borrow), `XCHB Rn` wrote A instead of Rn, and `DJNZ`
  changed the status bits. The instrument loader (`E348`, `SUB %>9,B`) wrote every
  `80`..`FF` effect into the wrong registers (the test register `01`, `06`, `58`...), and the
  tune player's channel test (`RRC` in a `DJNZ` loop, then `JL`, `DDED`) never keyed a
  melodic note: **the tunes played only their drums**, and after an `80`..`FF` the board
  often stopped answering. And the game never sent anything: it waits for the board's
  READY bit (TMS7000 port B bit 1) on D0 of `0x15800` (the send routine `1D62`), which
  PinMAME returned as 0 (it had the status, inverted, at `0x14800`, where the schematic
  wrongly puts it; MAME's `techno.cpp` has it at `0x15800`). Fixed by rom2altsound's
  [vpinball/pinmame#730](https://github.com/vpinball/pinmame/pull/730) (the core,
  as MAME's) and [#731](https://github.com/vpinball/pinmame/pull/731) (the ready
  bit), both open, carried by rom2altsound's PinMAME (the fork's `bsmt2000-lle` branch,
  6987a2a: upstream ea68ca7, the BSMT2000 LLE and merges of the #729, #730 and #731
  branches) until they are merged: with them the game plays by itself, in the harness a whole game sends
  74 commands in 36 s (`35`, `95`, `31`, `86`, `9F`, `F1`, `92`, `BF`, `ED`, `85`, `8A`,
  `F9`, `A3`, `AD`, `FB`, `84`), all heard, and the tunes have their melody back.
- **Sound list**: raw sweep `01`..`FF`.
- **Stop**: `4F` (stops the sample) then `00` (`BUILTIN_STOPS`); a board reset when the
  stop fails, which on this board also resets the Y8950 (`CHIP_RESET`, shim
  `shim_reset_sound_chips`: the CPU reset alone leaves the chip as it is).
- **Channel 1 left sounding** (with the corrected core): a tune note or an effect on channel
  0 also plays its second voice on channel 1, and the next instrument loaded there (`E348`,
  after the key-off) can be a one-voice instrument whose second voice is all zeros:
  attack, decay and release rates 0, total level 0 (loudest). PinMAME's Y8950 then holds
  channel 1 at the level it had at the key-off, for good: an 80 Hz drone (F-number 1A4,
  block 3, multiple 0), after the attract tune of the boot already. The stop `4F 00` keys
  nothing off there (everything is already off), nor does a TMS7000 reset; without the chip
  reset, the sweep stopped at `A0` after 33 commands that left the board sounding (tunes
  `01`, `02`, `09`, `19`, `29`, `31`, `35`; 26 effects, some of them a sustained note of their
  own, which only `80` ends). A real OPL does the same with rates of 0; whether the TKY2016
  does is not known (no recording). With the chip reset each recording starts from a silent
  chip; inside a recording the drone stays when the command itself leaves it (`09`).
- **Loops**: audio only: the TMS7000's read map (`snd_readmem`) has no `MRA_RAM` range
  (its RAM is internal), so there is no state to read.
- **Measured** (rom2altsound 0.2.6, PinMAME 6987a2a, default settings): `spcteam` 173
  of 255 commands with sound, 172 files (1 blip: `40`, a 20 ms click), all from silence, 29
  board resets (the drone above); `01`..`3F` 53 files (34 of the music variants `1x`..`3x`
  run to the 120 s cap: their melody no longer repeats exactly within the 240 s of the loop
  search; `35` loops at 71 s), `40`..`7F` none (no sample ROM), `80`..`FF` 119 files (17
  loops: the `83`..`DF` instruments with a sustained envelope hold their note until the next
  command; 8 run to the cap, `E3` to `E6` and `F4` among them). Survey settings
  (`--max-secs 5 --limit 40`): 38 of 40, all from silence, 2 board resets. In 0.2.5
  (PinMAME f45e404): 109 of 255 (105 files), drums only for the tunes, nothing from
  `80`..`FF`, `40`..`7F` playing code.
- **`40`..`7F` were wrong** in that sweep and in the 0.2.5 packs: they were counted as
  sounds because the DAC was written (about 25000 writes per command), not because
  anyone checked what they played. The sample start routine (`E26D`) selects one of
  four 32K sample ROMs (ic8-ic11) at `4000`-`BFFF` through port B bits 2-3 (table `E338`:
  `01 05 09 0D`), and the program ROM (ic12, the only sound dump, first half all `FF`)
  answers at `C000`-`FFFF` only; MAME's `techno.cpp` has the same map from the schematic
  and notes that no machine has those ROMs. PinMAME mapped `sound.bin` flat, so these
  commands played the sound program's own code as audio, then `FF`. Space Team's game
  program never sends `40`..`7F` (every byte it writes to the sound latch, `$43FE`, is
  read in its code), so its sockets were probably empty. X Force's game program does send
  `40`, `4C` and `4D`, and the shared sound program has sample entries cut for exactly those
  (`E2B8`/`E2D8`: `4800`-`B800`, `4A00`-`98FF`, `9C00`-`BA00`), so X Force had sample ROMs,
  undumped like its sound ROM.
  [vpinball/pinmame#729](https://github.com/vpinball/pinmame/pull/729) (open) maps the
  banks; with no dump they read `FF` and `40`..`7F` are silent (rms 0.5 LSB when measured,
  which was the mixer's dither; `40` a click under 0.5 ms), carried by rom2altsound's PinMAME until it is
  merged.
- **Limits and what is missing**: the sample ROMs (`40`..`7F` silent, counted as
  `undumped_sample_rom` in the manifest's `coverage`, not as silent commands); the music variants
  without a found loop are cut at `--max-secs`; the channel 1 drone above. VPinball plays
  with the PinMAME it is built with: until #729-#731 are merged and pinned there, the game
  plays the drums-only tunes and no effects (and on a PinMAME without #731, nothing).
- <a name="tecnoplay-xforce"></a>**X Force** (`xforce`, `--sound-rom-from spcteam`): its
  sound ROM (ic12) and sample ROMs (ic8-ic11) were never dumped. Its game program (ic15/ic17,
  disassembled for its sound layer like Space Team's) uses the same send routine (`1D84`:
  READY on D0 of `0x15801`, the byte in `$43FE`, `$4400` = 1), the same switch table and
  timer dispatch and the same RAM layout; only the events differ. Space Team's sound program
  has content only X Force uses: tunes `36` and `37` (X Force's multiball and ball music;
  Space Team's game never sends them) and the DAC sample entries cut for `40`, `4C` and `4D`
  (`E2B8`/`E2D8`), and every byte X Force sends (`00 08 32`..`37 40 4C 4D 95 E2 E3 E4 E9 ED
  F1 F5 F6 F7 FA FB FC FD FF`) has an entry there, among them the effect sequences `E9`,
  `F5`, `F6`, `FA`, `FC`, `FD` that Space Team never sends. So it is very likely X Force's
  own program, or a superset of it. `3F`, which both game programs store as a second byte
  (`$43FF`), is never sent: it goes out only when `$4400` = 2, and neither program sets it.
  Run in PinMAME with Space Team's `sound.bin` (no READY forcing), X Force's game sends 45
  commands in 50 s of attract, coins, start and playfield switches, and every one but the
  samples `4C`/`4D` keys Y8950 notes. `--sound-rom-from spcteam` builds that combined set
  in rom2altsound's private PinMAME folder (`vpm-factory/xforce.sound-from-spcteam`; your
  ROM folders are only read), marks the pack (`manifest.json` `sound_rom_borrowed`, the
  listening page, `README.txt`: "approximate") and names its sounds from the game program:
  `95` coin and spinning target, `E3` start, `33` ball music (`32`/`37` with other values
  of the setting `$41AC`), `36` multiball (four balls on the bridge, switches 51-54), `34`
  the three barrier targets, `35` attract, `08` game over, `E4`/`E2` bonus count and
  chopper, and the playfield effects (switch names from MAME's `techno.cpp`, whose input
  rows map to the game's switch numbers). `00` (tilt) is not in the pack: the sweep starts
  at `01`. Since the sweep drives the sound board alone, the X Force pack has the same audio
  as Space Team's (173 of 255, 172 files; survey settings 38 of 40); only the names and the
  marks differ. Missing: the samples, and any difference between X Force's real sound ROM
  and Space Team's.
- **In VPinball**: **the pack plays from VPinball master 3abe805 on**, not in 10.8.1-5436
  and older: their libaltsound has no case for generation 0 (none) and joins the bytes two
  by two ([In VPinball](common.md#in-vpinball)), and their PinMAME logged every write of
  `sound_w` (measured on `spcteam` with PinMAME 2150eab: `00 00 00...`, 236083 in 45 s,
  the display clocking). Since [vpinball/pinmame#719](https://github.com/vpinball/pinmame/pull/719)
  `sound_w` forwards (and logs) the byte on the strobe's falling edge only, the command the
  sweep sends, and libaltsound#20 looks it up alone (rom2altsound's boot now records 1
  byte instead of 170413).

## <a name="sndbrd_joctronic"></a>SNDBRD_JOCTRONIC

Joctronic sound board (Z80 + AY-3-8910, DAC; YM2203 on some) · PinMAME interface
`JOCTRONIC` (`src/wpc/joctronic.c`) · status ✅ · 3 sets, 3 games, 3 sound ROM ids, 1986,
Joctronic · e.g. Punky Willy (`punkywil`), Walkyria (`walkyria`), Pin Ball (`jpinball`)

- **Hardware**: a Z80 game CPU with a Z80 CTC; a Z80 sound CPU at 6 MHz (`snd_readmem`,
  RAM `8000`-`87FF`, `MRA_RAM`, the command at `C000`); `joctronicS1` (Walkyria, Pin
  Ball): two AY-3-8910 whose ports feed two DACs; `joctronicS2` (Punky Willy): an
  AY-3-8910, a YM2203 and the DACs.
- **Commands**: the game writes the byte at `E000` (`sndbrd_0_data_w` in its memory map).
  `snd_data_w` (data and manual): latch, then an NMI pulse to the sound CPU. One byte =
  one command.
- **The sound program** (read with a Z80 disassembler, the three programs): interrupt mode
  1. The NMI handler (`0066`) queues every non-zero byte in a 16-byte ring at `8010`
  (write pointer `800C`, read pointer `800E`). The IRQ (`RST 38`, through the vector at
  `8000`, normally `003E`) counts at `8002` and writes `E000` (its acknowledge, `MWA_NOP`
  in PinMAME); the main loop (`00B6`/`00AF`) takes one queued byte per pass, runs the
  voices, then waits for `28` (Punky Willy) or `10` (the others) IRQs. The IRQ is the main
  CPU's CTC channel 0 (`joctronic.c` `to0_w`, `cpu_set_irq_line(1, ...)`): the game
  programs it 0.52 s into its boot (control `07`, time constant `13`: timer, prescaler 16,
  no interrupt), 3 MHz / 16 / 19 = 9868 Hz, and from then on the sound CPU gets its IRQs,
  game CPU halted or not (the CTC runs on PinMAME timers).
  - Walkyria's and Pin Ball's programs restart on `80` in the NMI handler (`0071`:
    `CP 80h`, `JP Z,0000h`) and play `01`..`3C` (`070A`: `CP 3Dh`, then a table of 60
    scripts at `10CF` / `14E4`).
  - Punky Willy's restarts on `01` (`0D00`) and plays `40`..`9F` in six groups of sixteen
    (`40`-`4F` the four-voice tunes, table `16D2`; `50`-`5F` effects, `1E4E`; `60`-`6F`
    `1E6E`; `70`-`7F` a tune and an effect together, `1752`; `80`-`8F` and `90`-`9F` two
    more effect voices, `2264`, `2284`); every other byte is ignored.
- **Sound list** (`sweep`, `joctronic_resets_on_80`, from the program in the sound CPU's
  region: the `CP 80h`, `JP Z,0` of the first two): `01`..`3C` on Walkyria and Pin Ball,
  `40`..`9F` on Punky Willy.
- **Stop**: the board reset (the common one); the programs' own restart bytes do the
  same (`JP 0000h`).
- **Loops**: audio, sequencer state (Z80 RAM).
- **Measured** (survey settings, [board support](../board-support.md)): `punkywil` 29 of
  40 (0 of 40 before: the sweep's `01`..`28` are all ignored or the restart),
  `walkyria` 39 of 40, `jpinball` 28 of 40 (unchanged: their range starts at `01`).
- **Limits and what is missing**: the earlier note here said the CTC interrupt never came
  in PinMAME: it does, once the game has programmed the CTC; what failed was the range.
  No stop command beyond the restart.
- **In VPinball**: **the pack plays from VPinball master 3abe805 on**, not in 10.8.1-5436 and older:
  their libaltsound has no case for generation 0 (none) and joins the bytes two by two ([In
  VPinball](common.md#in-vpinball)); `jpinball` sent no sound command in 45 s of attract
  mode with a coin and start, so nothing was measured.

## <a name="sndbrd_rowamet"></a>SNDBRD_ROWAMET

Rowamet sound board (Z80 + DAC) · PinMAME interface `ROWAMET` (`src/wpc/rowamet.c`) ·
status ✅ · 1 set, 1 game, 1 sound ROM id, year unknown, Rowamet · e.g. Heavy Metal
(`heavymtl`)

- **Hardware**: Taito game hardware with a Z80 (`MDRV_IMPORT_FROM(taito)`); a Z80 sound
  CPU at 1.89 MHz (`snd_readmem`, RAM `1000`-`17FF`, `MRA_RAM`), a DAC on port 1.
- **Commands**: the game writes through Taito's `taito_sndCmd_w` (a byte assembled from
  two output nibbles, sent when it changes, see [Taito](taito.md)). `rowamet_data_w`
  (data and manual): latch, mixer volume back to 100, NMI pulse.
- **Loops**: audio, sequencer state (Z80 RAM).
- **Stop**: `00` (`BUILTIN_STOPS`), what the game sends after each command (heavymtl's
  boot: `12 00 12 00`...). Until 0.2.3 a board reset, which left the latch on the last
  command.
- **Measured**: `heavymtl` 38 of 40, all from silence, no board reset (5 of 40 before,
  [board support](../board-support.md)).
- **Limits and what is missing**: no full run.
- **In VPinball**: **the pack plays from VPinball master 3abe805 on**, not in 10.8.1-5436 and older:
  their libaltsound has no case for `GEN_ZAC2` and joins the bytes two by two ([In VPinball](common.md#in-vpinball)).
  Measured on `heavymtl`: the game sent `00 12 00 12 00 1D`, AltSound looked up `0012 0012
  001D`; with one byte per command
  ([vpinball/libaltsound#20](https://github.com/vpinball/libaltsound/pull/20), in VPinball master from 3abe805) it
  looks up `0000 0012 0000 0012`. This run matched only because each pair started on
  the idle `00`: one byte earlier or later and every lookup is `0x1200`.
