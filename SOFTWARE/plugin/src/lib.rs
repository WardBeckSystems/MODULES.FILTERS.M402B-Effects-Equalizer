// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Ward-Beck M402B Effects Equalizer (1970|3).
//!
//! `dsp` is the signal path on its own (used by the Ward-Beck Audio Tap and, as WebAssembly, the XTM's FILTERS
//! rack). With the default feature `vst` this crate is also a full VST3 / CLAP plugin whose editor is the M402B
//! front panel.

pub mod dsp;
pub mod eq;

#[cfg(feature = "vst")]
mod editor;
#[cfg(feature = "vst")]
pub use plugin::*;

#[cfg(feature = "vst")]
mod plugin {
    use crate::dsp::{Settings, HF_LF_DB, LF_HZ, M402B, PRES_DB, PRES_HZ};
    use nih_plug::prelude::*;
    use std::sync::Arc;

    fn db(v: f32) -> String {
        if v == 0.0 { "0 dB".into() } else { format!("{v:+} dB") }
    }
    fn hz(v: f32) -> String {
        if v >= 1000.0 { format!("{} kHz", v / 1000.0) } else { format!("{v} Hz") }
    }
    fn switch(name: &str, v: usize, max: i32, say: Arc<dyn Fn(i32) -> String + Send + Sync>) -> IntParam {
        IntParam::new(name, v as i32, IntRange::Linear { min: 0, max }).with_value_to_string(say)
    }

    #[derive(Params)]
    pub struct Params402B {
        #[persist = "editor-state"]
        pub editor_state: Arc<wbs_panel::nih_plug_egui::EguiState>,
        #[id = "hf"]
        pub hf: IntParam,
        #[id = "pres"]
        pub pres: IntParam,
        #[id = "pres_f"]
        pub pres_f: IntParam,
        #[id = "lf"]
        pub lf: IntParam,
        #[id = "lf_f"]
        pub lf_f: IntParam,
        #[id = "lf_cut"]
        pub lf_cut: BoolParam,
    }

    impl Default for Params402B {
        fn default() -> Self {
            let d = Settings::default();
            Params402B {
                editor_state: crate::editor::default_state(),
                hf: switch("HF", d.hf, 10, Arc::new(|i| db(HF_LF_DB[i.clamp(0, 10) as usize]))),
                pres: switch("PRES", d.pres, 10, Arc::new(|i| db(PRES_DB[i.clamp(0, 10) as usize]))),
                pres_f: switch("PRES FREQ", d.pres_f, 4, Arc::new(|i| hz(PRES_HZ[i.clamp(0, 4) as usize]))),
                lf: switch("LF", d.lf, 10, Arc::new(|i| db(HF_LF_DB[i.clamp(0, 10) as usize]))),
                lf_f: switch("LF FREQ", d.lf_f, 4, Arc::new(|i| if i >= 4 { "OFF".into() } else { hz(LF_HZ[i.max(0) as usize]) })),
                lf_cut: BoolParam::new("LF CUT", d.lf_cut),
            }
        }
    }

    impl Params402B {
        pub fn settings(&self) -> Settings {
            Settings {
                hf: self.hf.value() as usize,
                pres: self.pres.value() as usize,
                pres_f: self.pres_f.value() as usize,
                lf: self.lf.value() as usize,
                lf_f: self.lf_f.value() as usize,
                lf_cut: self.lf_cut.value(),
            }
        }

        /// The same settings from plain parameter values looked up by parameter id (bool 0 / 1, int as its index):
        /// how a host outside nih-plug (the Pro Tools build) drives the DSP.
        pub fn settings_from(v: &dyn Fn(&str) -> f32) -> Settings {
            let i = |id: &str| v(id).round().max(0.0) as usize;
            Settings { hf: i("hf"), pres: i("pres"), pres_f: i("pres_f"), lf: i("lf"), lf_f: i("lf_f"), lf_cut: v("lf_cut") > 0.5 }
        }
    }

    pub struct Plugin {
        params: Arc<Params402B>,
        dsp: M402B,
        /// The check-in with the Audio Tap on this computer (None until the host first initialises the plug-in).
        check_in: Option<wbs_panel::CheckIn>,
    }

    impl Default for Plugin {
        fn default() -> Self {
            Plugin { params: Arc::new(Params402B::default()), dsp: M402B::new(48000.0), check_in: None }
        }
    }

    impl nih_plug::prelude::Plugin for Plugin {
        const NAME: &'static str = "WBS M402B Effects Equalizer";
        const VENDOR: &'static str = "Ward-Beck Systems";
        const URL: &'static str = "https://ward-beck.ca";
        const EMAIL: &'static str = "info@ward-beck.ca";
        const VERSION: &'static str = env!("CARGO_PKG_VERSION");
        const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
            AudioIOLayout { main_input_channels: NonZeroU32::new(2), main_output_channels: NonZeroU32::new(2), ..AudioIOLayout::const_default() },
            AudioIOLayout { main_input_channels: NonZeroU32::new(1), main_output_channels: NonZeroU32::new(1), ..AudioIOLayout::const_default() },
        ];
        type SysExMessage = ();
        type BackgroundTask = ();

        fn params(&self) -> Arc<dyn Params> {
            self.params.clone()
        }
        fn editor(&mut self, _e: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
            crate::editor::create(self.params.clone())
        }
        fn initialize(&mut self, _layout: &AudioIOLayout, configuration: &BufferConfig, context: &mut impl InitContext<Self>) -> bool {
            // once for each instance: a plug-in running in a DAW (Digital Audio Workstation) checks in with the local
            // Audio Tap, so that the Tap can list it (the posts run on their own thread, never the audio thread)
            if self.check_in.is_none() {
                self.check_in = Some(wbs_panel::CheckIn::start("M402B", "Effects Equalizer", wbs_panel::format_of(context.plugin_api()), Self::VERSION));
            }
            self.dsp.set_sample_rate(configuration.sample_rate);
            true
        }
        fn reset(&mut self) {
            self.dsp.reset();
        }
        fn process(&mut self, buffer: &mut Buffer, _a: &mut AuxiliaryBuffers, _c: &mut impl ProcessContext<Self>) -> ProcessStatus {
            self.dsp.set(self.params.settings());
            self.dsp.process(buffer.as_slice());
            ProcessStatus::Normal
        }
    }

    impl ClapPlugin for Plugin {
        const CLAP_ID: &'static str = "ca.ward-beck.m402b";
        const CLAP_DESCRIPTION: Option<&'static str> =
            Some("Ward-Beck M402B Effects Equalizer (1970): HF shelf, presence bell on five frequencies, LF shelf on four, LF CUT high pass");
        const CLAP_MANUAL_URL: Option<&'static str> = Some("https://wardbecksystems.github.io/MODULES.FILTERS.M402B-Effects-Equalizer/");
        const CLAP_SUPPORT_URL: Option<&'static str> = None;
        const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Stereo, ClapFeature::Mono, ClapFeature::Equalizer];
    }

    impl Vst3Plugin for Plugin {
        const VST3_CLASS_ID: [u8; 16] = *b"WBS-M402B-EffEQ1";
        const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx, Vst3SubCategory::Eq];
    }

    #[cfg(test)]
    mod settings_from_tests {
        use super::*;

        #[test]
        fn settings_from_matches_settings() {
            let p = Params402B::default();
            let map = p.param_map();
            let v = |id: &str| {
                let (_, ptr, _) = map.iter().find(|(i, _, _)| i == id).expect(id);
                unsafe { ptr.unmodulated_plain_value() }
            };
            assert_eq!(format!("{:?}", Params402B::settings_from(&v)), format!("{:?}", p.settings()));
        }
    }

    nih_export_clap!(Plugin);
    nih_export_vst3!(Plugin);
}
