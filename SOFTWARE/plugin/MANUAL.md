# M402B Effects Equalizer — plugin manual

The Ward-Beck M402B (1970|3) is a three-band effects equalizer module of the S400 series: an HF shelf, a presence
bell on five frequencies, an LF shelf on four, and an LF CUT key with its lamp, all on stepped switches, PRES and LF
as concentric switches. Its panel is drawn on layout B 402-04-005 (Nov 1971|4). The plugin is that module as a
VST3 / CLAP plugin and a standalone program, with the front panel as its window. Every control is a switch: it
moves in steps, as the module's did.

## Install

Free. No key, no account, no activation.

| | VST3 | CLAP |
|---|---|---|
| Linux | `~/.vst3/wbs-m402b.vst3` | `~/.clap/wbs-m402b.clap` |
| Windows | `C:\Program Files\Common Files\VST3\` | `C:\Program Files\Common Files\CLAP\` |
| macOS | `/Library/Audio/Plug-Ins/VST3/` or `~/Library/Audio/Plug-Ins/VST3/` | `/Library/Audio/Plug-Ins/CLAP/` or `~/Library/Audio/Plug-Ins/CLAP/` |

Download the bundles from the repo's releases, copy them into the folder, then rescan plug-ins in the host. The
host lists it as **WBS M402B Effects Equalizer** (vendor Ward-Beck Systems).

Standalone, no host needed:

```bash
wbs-m402b-standalone                     # JACK if it is running, else no audio (dummy)
wbs-m402b-standalone --backend alsa      # Linux without JACK (also: coreaudio on macOS, wasapi on Windows)
wbs-m402b-standalone --backend dummy     # the panel only, no audio device
wbs-m402b-standalone --help              # sample rate, period size, devices, JACK connections
```

Build from source (in this folder):

```bash
cargo xtask bundle wbs-m402b --release                              # target/bundled/wbs-m402b.vst3 and .clap
cargo run --release --features standalone --bin wbs-m402b-standalone
```

## The panel

![The M402B panel at its default settings, controls numbered](manual/panel.png)

The panel stands upright as in the console: WBS and M402B at the top, HF, PRES and LF down the panel, LF CUT at the
foot. The WBS logo bottom right opens ward-beck.ca.

## Controls

The gain scales read as the module prints them: `+ 0 −`, 0 at the bottom, boost up the left, cut up the right.

| # | Control | Range | Default | What it does |
|---|---|---|---|---|
| 1 | HF | +10, +8, +6, +4, +2, 0, −3, −6, −9, −12, −15 dB | 0 dB | High shelf turning at 5 kHz. Boost for air and edge; cut to tame hiss or a bright source. |
| 2 | PRES FREQ (outer ring) | 5, 3.4, 2.5, 1.4, 0.7 kHz | 2.5 kHz | Where the presence bell sits. The winged ring round knob 3. |
| 3 | PRES (inner knob) | +10, +8, +6, +4, +2, 0, −2, −4, −6, −8, −10 dB | 0 dB | Bell (Q 1) at the PRES FREQ. Boost to bring a voice forward; cut to take out honk or harshness. |
| 4 | LF FREQ (outer ring) | 250, 150, 100, 70 Hz, OFF | 100 Hz | Turnover of the LF shelf and of LF CUT. OFF takes the whole LF section out, LF CUT with it. |
| 5 | LF (inner knob) | +10, +8, +6, +4, +2, 0, −3, −6, −9, −12, −15 dB | 0 dB | Low shelf at the LF FREQ. Boost for weight; cut for rumble, proximity boom or a muddy mix. |
| 6 | LF CUT lamp (red) | on / off | off | Lit while LF CUT is pressed in (it follows the key, also when LF FREQ is at OFF). |
| 7 | LF CUT | in / out | out | 12 dB/octave high pass at the LF FREQ. Takes out wind, handling noise and hum below the voice. |

## Pressed in

![The M402B panel with LF CUT pressed in](manual/panel-pressed.png)

LF CUT is in: the key sits lower and darker and the red lamp is lit. With LF FREQ at 100 Hz the signal is now
high-passed at 100 Hz.

## Signal flow

```mermaid
flowchart LR
  IN[Input] --> HF[HF shelf 5 kHz]
  HF --> PRES[PRES bell]
  PRES --> LF[LF shelf]
  LF --> CUT[LF CUT high pass]
  CUT --> T[Output transformer rounding]
  T --> OUT[Output]
  LFF{{LF FREQ}} -.sets.-> LF
  LFF -.sets.-> CUT
```

A section at 0 dB (or switched out) passes the signal untouched. The output transformer stage is always in: a
light, fixed rounding: under 0.1 dB at −20 dBFS, about 3.5 dB off a full-scale peak.

## Operating tips

- Knobs: drag up or down to turn; hold Shift for fine travel; the scroll wheel moves a switch one position per
  notch; double-click returns it to its default.
- PRES and LF are concentric: the small knob in the middle is the gain (3, 5), the winged ring round it is the
  frequency (2, 4). Grab the centre for gain, the ring's wings for frequency.
- The push-button latches: click to toggle; pressed in = on, the cap sits lower and darker.
- Boost and cut steps differ: HF and LF boost in 2 dB steps but cut in 3 dB steps, down to −15 dB.
- For a voice: LF CUT in at 100 or 150 Hz, PRES +2 to +4 dB at 2.5 or 3.4 kHz.
- LF CUT and an LF boost share one frequency. LF +4 dB with LF CUT in gives a low bump around that frequency:
  weight without rumble.
- Leave headroom: the transformer stage takes about 1 dB off a −6 dBFS peak and 0.3 dB off a −12 dBFS peak.

## In the Ward-Beck Audio Tap

The same DSP (this crate with `default-features = false`) runs as the **M402B** insert in Ward-Beck-Plugin-Core
`inserts`: the Audio Tap's `/api/inserts` chains and `/api/racks`, and the XTM's FILTERS rack. Its settings are the
switch positions: `hf`, `pres`, `lf` (0 … 10, 5 = 0 dB), `pres_f` (0 … 4), `lf_f` (0 … 4, 4 = OFF) and `lf_cut`;
the dB and Hz each position means are reported read only. In the XTM, the third FILTERS rack holds four M402B, each
beside an M404. The insert chain's on / off switches the whole module in or out.

## Check-in with the Audio Tap

While an instance is loaded in a DAW (Digital Audio Workstation), it tells a Ward-Beck Audio Tap on the same computer
that it is there: every 30 seconds it sends its model, name, format (VST3, CLAP or standalone), version and the name of
the host program to `http://127.0.0.1:8467/api/daw`. The XTM's M5212 DOWNLOADS module then lists it. Nothing leaves the
computer, no audio is sent, and with no Tap running nothing happens.

## Specifications

| | |
|---|---|
| Formats | VST3, CLAP, standalone (Linux, Windows, macOS) |
| Channels | stereo 2 in / 2 out (default), mono 1 in / 1 out; each channel processed alike |
| Sample rates | any the host runs; filter corners are clamped below 0.45 × the sample rate |
| Latency | 0 samples |
| Parameters | 6: HF, PRES, PRES FREQ, LF, LF FREQ, LF CUT (all stepped) |
| Filters | second-order sections: high shelf, bell (Q 1), low shelf, 12 dB/octave high pass |
| Window | 236 × 806 px |
| Version | 26.12.30 |
| IDs | CLAP `ca.ward-beck.m402b`; VST3 class `WBS-M402B-EffEQ1` |

## Troubleshooting

- **The host does not list it.** Check the bundle is in the VST3 or CLAP folder above itself, then rescan.
- **LF CUT does nothing, LF does nothing.** LF FREQ is at OFF: that position takes the LF shelf and LF CUT out. The
  lamp still lights with the key.
- **No bypass key on the panel.** The module has none. Use the host's bypass to compare.
- **Loud material sounds squashed.** The fixed transformer stage rounds peaks near full scale. Lower the input.
- **Standalone runs but is silent.** With no JACK server the default backend falls back to dummy (no audio). Start
  JACK, or run with `--backend alsa` (Linux), `coreaudio` (macOS) or `wasapi` (Windows), and pick devices with
  `--input-device` / `--output-device`.
- **A click when a switch moves.** The settings are not smoothed: each step changes the filter at the next block,
  as a switch does. Move switches between phrases, or automate them in silence.

Anthony Peter Kuzub — Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). Licensed under the Apache License 2.0; maintainer: i@like.audio
