// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M402B Effects Equalizer (1970|3) signal path, free of any plugin framework (the Audio Tap and the XTM use this alone).
//!
//! From the module's own papers (MODULES.FILTERS.M402B-Effects-Equalizer): the panel on the layout drawing
//! B 402-04-005 (Nov 1971) and the response curves in MANUALS (docs-2 … docs-7):
//!
//! - **HF**: an eleven-position switch, `+ 0 −`: boost 10 8 6 4 2 to the left of 0, cut 3 6 9 12 15 to the right; a
//!   high shelf (the curves turn up from about 1 kHz and level off past 10 kHz).
//! - **PRES**: a concentric switch. The bar knob picks the presence frequency, clockwise 5, 3.4, 2.5, 1.4, 0.7 kHz;
//!   the inner knob boosts 10 … 2 or cuts 2 … 10 dB, a bell.
//! - **LF**: a concentric switch. The bar knob picks the turnover, clockwise 250, 150, 100, 70 Hz, OFF; the inner
//!   knob boosts 10 … 2 or cuts 3 … 15 dB, a low shelf.
//! - **LF CUT**: a push button with its lamp: a 12 dB/octave high pass at the LF bar knob's frequency (the
//!   "M402B HIGH PASS FILTER" sheet: 70, 100, 150, 250 Hz). The bar knob at OFF switches the LF section out, cut too.
//!
//! Into the output transformer (WBS 60-7): a light, fixed rounding.

use crate::eq::{saturate, Section, Shape, MAX_CH};

/// HF and LF switch positions, left to right: their dB (boost to the left of 0, cut to the right)
pub const HF_LF_DB: [f32; 11] = [10.0, 8.0, 6.0, 4.0, 2.0, 0.0, -3.0, -6.0, -9.0, -12.0, -15.0];
/// PRES switch positions, left to right
pub const PRES_DB: [f32; 11] = [10.0, 8.0, 6.0, 4.0, 2.0, 0.0, -2.0, -4.0, -6.0, -8.0, -10.0];
/// PRES bar knob, clockwise
pub const PRES_HZ: [f32; 5] = [5000.0, 3400.0, 2500.0, 1400.0, 700.0];
/// LF bar knob, clockwise; the fifth position is OFF
pub const LF_HZ: [f32; 4] = [250.0, 150.0, 100.0, 70.0];
pub const LF_OFF: usize = 4;
/// the HF shelf's turnover
pub const HF_HZ: f32 = 5000.0;
pub const PRES_Q: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// HF switch, 0 … 10 (5 = 0 dB)
    pub hf: usize,
    /// PRES gain switch, 0 … 10 (5 = 0 dB)
    pub pres: usize,
    /// PRES bar knob, 0 … 4
    pub pres_f: usize,
    /// LF gain switch, 0 … 10 (5 = 0 dB)
    pub lf: usize,
    /// LF bar knob, 0 … 4 (4 = OFF)
    pub lf_f: usize,
    pub lf_cut: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { hf: 5, pres: 5, pres_f: 2, lf: 5, lf_f: 2, lf_cut: false }
    }
}

impl Settings {
    /// every switch inside its travel
    pub fn clamped(self) -> Self {
        Settings { hf: self.hf.min(10), pres: self.pres.min(10), pres_f: self.pres_f.min(4), lf: self.lf.min(10), lf_f: self.lf_f.min(LF_OFF), ..self }
    }
}

pub struct M402B {
    rate: f32,
    s: Settings,
    /// HF shelf, PRES bell, LF shelf, LF CUT high pass
    bands: [Section; 4],
}

impl M402B {
    pub fn new(sample_rate: f32) -> Self {
        let mut m = M402B { rate: sample_rate, s: Settings::default(), bands: [Section::default(); 4] };
        m.update();
        m
    }
    pub fn set_sample_rate(&mut self, r: f32) {
        self.rate = r;
        self.reset();
        self.update();
    }
    pub fn reset(&mut self) {
        self.bands.iter_mut().for_each(Section::reset);
    }
    pub fn settings(&self) -> Settings {
        self.s
    }
    pub fn set(&mut self, s: Settings) {
        let s = s.clamped();
        if s != self.s {
            self.s = s;
            self.update();
        }
    }
    fn update(&mut self) {
        let (s, r) = (self.s, self.rate);
        self.bands[0].set(Shape::HighShelf, HF_HZ, 0.707, HF_LF_DB[s.hf], r);
        self.bands[1].set(Shape::Bell, PRES_HZ[s.pres_f], PRES_Q, PRES_DB[s.pres], r);
        if s.lf_f == LF_OFF {
            self.bands[2].off();
            self.bands[3].off();
        } else {
            let hz = LF_HZ[s.lf_f];
            self.bands[2].set(Shape::LowShelf, hz, 0.707, HF_LF_DB[s.lf], r);
            if s.lf_cut {
                self.bands[3].set(Shape::HighPass, hz, 0.707, 0.0, r);
            } else {
                self.bands[3].off();
            }
        }
    }
    pub fn process(&mut self, chans: &mut [&mut [f32]]) {
        for (ch, data) in chans.iter_mut().enumerate().take(MAX_CH) {
            for v in data.iter_mut() {
                let mut x = *v;
                for b in self.bands.iter_mut() {
                    x = b.run(ch, x);
                }
                *v = saturate(x, 10.0);
            }
        }
        self.bands.iter_mut().for_each(Section::ok);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eq::response_db;

    #[test]
    fn flat_at_zero() {
        let m = M402B::new(48000.0);
        for hz in [50.0, 1000.0, 10000.0] {
            assert!(m.bands.iter().map(|b| response_db(b, hz, 48000.0)).sum::<f32>().abs() < 0.01);
        }
    }

    #[test]
    fn switches_where_the_panel_says() {
        let mut m = M402B::new(48000.0);
        // PRES +10 at 2.5 kHz; HF cut 15; LF +10 at 100 Hz
        m.set(Settings { pres: 0, pres_f: 2, hf: 10, lf: 0, lf_f: 2, lf_cut: false });
        assert!((response_db(&m.bands[1], 2500.0, 48000.0) - 10.0).abs() < 0.1);
        assert!(response_db(&m.bands[0], 20000.0, 48000.0) < -13.0);
        assert!(response_db(&m.bands[2], 20.0, 48000.0) > 9.0);
    }

    #[test]
    fn lf_cut_and_off() {
        let mut m = M402B::new(48000.0);
        m.set(Settings { lf_f: 0, lf_cut: true, ..Settings::default() });
        assert!(response_db(&m.bands[3], 62.5, 48000.0) < -20.0, "two octaves under 250 Hz");
        assert!(response_db(&m.bands[3], 2000.0, 48000.0).abs() < 0.2);
        m.set(Settings { lf_f: LF_OFF, lf_cut: true, lf: 0, ..Settings::default() });
        assert_eq!(response_db(&m.bands[3], 20.0, 48000.0), 0.0);
        assert_eq!(response_db(&m.bands[2], 20.0, 48000.0), 0.0);
    }
}
