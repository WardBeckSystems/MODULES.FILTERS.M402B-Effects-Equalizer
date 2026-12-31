# M402B Effects Equalizer: plugin

Manual: [MANUAL.md](MANUAL.md) — the panel, every control, signal flow. Tests: [TEST.md](TEST.md).

The Ward-Beck M402B Effects Equalizer (1970|3) as a **VST3 / CLAP plugin** with its front panel, as the DSP the
**Ward-Beck Audio Tap** runs as an insert, and (through Ward-Beck-Plugin-Core `web-dsp`) as WebAssembly in the
XTM's FILTERS rack.

**Download** the VST3 / CLAP for Windows, macOS and Linux from this repo's [releases](https://github.com/WardBeckSystems/MODULES.FILTERS.M402B-Effects-Equalizer/releases/latest). All Ward-Beck plugins: [Ward-Beck Plugin Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core#plugins).

**Check-in with the Audio Tap** (builds after release 26.12.22). Each running instance (VST3, CLAP or standalone)
tells a Ward-Beck Audio Tap on the same computer that it is there, so the Tap can list it: every 30 seconds it posts
an instance id, the module (M402B, EFFECTS EQUALIZER), the host program's name, the format and the version to
`http://127.0.0.1:8467/api/daw`. The post goes to this computer only; with no Tap running it fails and is ignored.

| Section | Frequency | Gain (as printed: `+ 0 −`) |
|---|---|---|
| HF | high shelf, 5 kHz turnover | boost 10 8 6 4 2 · 0 · cut 3 6 9 12 15 dB |
| PRES | bell on the bar knob: 5, 3.4, 2.5, 1.4, 0.7 kHz | boost 10 … 2 · 0 · cut 2 … 10 dB |
| LF | low shelf on the bar knob: 250, 150, 100, 70 Hz, OFF | boost 10 … 2 · 0 · cut 3 … 15 dB |
| LF CUT | key and lamp: 12 dB/oct high pass at the LF bar knob's frequency | |

On the module PRES and LF are concentric switches (the bar knob round the gain knob); the plugin sets the bar
knob beside its gain switch. The LF bar knob at OFF takes the LF section out, LF CUT with it. The output
transformer (WBS 60-7) adds a light, fixed rounding.

```bash
cargo xtask bundle wbs-m402b --release
cargo run --release --features standalone --bin wbs-m402b-standalone
cargo test --locked --no-default-features    # the DSP's tests, as the release runs them (all tests: TEST.md)
```

**Sources.** The panel from the layout drawing B 402-04-005 (Nov 1971, `MECHANICAL/`); the switch values and
response from the curve sheets in `MANUALS/` (docs-2 … docs-7: HF boost, LF boost, LF cut, the M402B high pass
filter at 70 / 100 / 150 / 250 Hz) and the parts list (P2 … P7: SW1 … SW5 concentric switches, SW6 the key, CR1
its lamp, T1 the 60-7). The exact HF turnover and presence Q are not on the papers: 5 kHz and Q 1 follow the
curves' shapes.

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
