// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M402B front panel after the layout drawing B 402-04-005 (Nov 1971): HF, PRES and LF top to bottom, the LF CUT
//! key and its lamp at the foot, laid out as the M462B plugin lays its bands (176 units across × 620 down, the
//! panel's 41 × 144.5 mm), after the 400-series style guide (2026-12-07): PRES and LF each a concentric switch, the
//! frequency the winged outer ring (its legends small round the bottom arc), the gain the small knob on it; HF the
//! gain alone. The gain dial as the drawing prints it: 0 at the bottom, "+ 0 −" (boost up the left to 10 at −30°,
//! cut up the right to 15 at +30°).

use crate::plugin::Params402B;
use nih_plug::prelude::*;
use std::sync::Arc;
use wbs_panel::egui::{self, Frame};
use wbs_panel::nih_plug_egui::{create_egui_editor, EguiState};
use wbs_panel::{ink, Button, Cap, Dial, Face, Led, Size};

const W: f32 = 176.0;
const LEN: f32 = 620.0;

pub fn default_state() -> Arc<EguiState> {
    EguiState::from_size(236, 806)
}

pub fn create(params: Arc<Params402B>) -> Option<Box<dyn Editor>> {
    create_egui_editor(params.editor_state.clone(), (), |_, _| {}, move |ctx, setter, _| {
        egui::CentralPanel::default().frame(Frame::NONE.fill(ink::RACK)).show(ctx, |ui| {
            let f = Face::fit_size(ui.max_rect().shrink(8.0), W, LEN);
            f.panel(ui.painter(), "M402B");
            draw(ui, &f, setter, &params);
        });
    })
}

/// eleven legends evenly over the travel
fn eleven(l: &'static [&'static str; 11]) -> [(f32, &'static str); 11] {
    std::array::from_fn(|i| (i as f32 / 10.0, l[i]))
}
fn five(l: &'static [&'static str; 5]) -> [(f32, &'static str); 5] {
    std::array::from_fn(|i| (i as f32 / 4.0, l[i]))
}

/// HF and LF: boost 10 … 2, 0, cut 3 … 15
pub const HF_LF: [&str; 11] = ["10", "8", "6", "4", "2", "0", "3", "6", "9", "12", "15"];
/// PRES: boost 10 … 2, 0, cut 2 … 10
pub const PRES: [&str; 11] = ["10", "8", "6", "4", "2", "0", "2", "4", "6", "8", "10"];
pub const PRES_F: [&str; 5] = ["5k", "3.4", "2.5", "1.4", ".7"];
pub const LF_F: [&str; 5] = ["250", "150", "100", "70", "OFF"];

/// gain: 10 up the left at −30°, 0 at the bottom, 15 up the right at +30°; frequency: the bottom arc, 22.5° a step
const GAIN_ARC: (f32, f32) = (-30.0, -330.0);
const FREQ_ARC: (f32, f32) = (-135.0, -225.0);
/// the gain legends at 1.5 of the ring's radius (Large: 29), the frequencies a line further out between them
const GAIN_R: f32 = 43.5;
const FREQ_R: f32 = 60.0;

/// a gain scale with "+ 0 −": the signs a third of a step either side of 0
fn with_signs(l: &'static [&'static str; 11]) -> Vec<(f32, &'static str)> {
    let mut v = eleven(l).to_vec();
    v.push((0.5 - 0.036, "+"));
    v.push((0.5 + 0.036, "−"));
    v
}

fn draw(ui: &mut egui::Ui, f: &Face, s: &ParamSetter, p: &Params402B) {
    let at = |a: f32, d: f32| f.at(a, d);
    let text = |ui: &egui::Ui, a: f32, d: f32, t: &str, size: f32| {
        let (x, y) = at(a, d);
        f.text(ui.painter(), x, y, t, size, ink::LABEL)
    };
    let gain = Dial { arc: GAIN_ARC, legend_r: Some(GAIN_R), ..Dial::default() };
    let ring = Dial { arc: FREQ_ARC, wing: true, legend_r: Some(FREQ_R), small: true, ..Dial::default() };
    let on_ring = Dial { on_ring: true, ..gain };

    text(ui, 88.0, 50.0, "HF", 12.0);
    let (x, y) = at(88.0, 112.0);
    f.dial(ui, s, &p.hf, x, y, Size::Small, Cap::Black, &with_signs(&HF_LF), 11, gain);

    text(ui, 88.0, 200.0, "PRES", 12.0);
    let (x, y) = at(88.0, 262.0);
    f.dial(ui, s, &p.pres_f, x, y, Size::Large, Cap::Black, &five(&PRES_F), 0, ring);
    f.dial(ui, s, &p.pres, x, y, Size::Large, Cap::Black, &with_signs(&PRES), 11, on_ring);

    text(ui, 88.0, 350.0, "LF", 12.0);
    let (x, y) = at(88.0, 412.0);
    f.dial(ui, s, &p.lf_f, x, y, Size::Large, Cap::Black, &five(&LF_F), 0, ring);
    f.dial(ui, s, &p.lf, x, y, Size::Large, Cap::Black, &with_signs(&HF_LF), 11, on_ring);

    text(ui, 88.0, 505.0, "LF CUT", 10.0);
    let (x, y) = at(54.0, 540.0);
    f.led(ui.painter(), x, y, Led::Red, p.lf_cut.value());
    let (x, y) = at(122.0, 540.0);
    f.push(ui, s, &p.lf_cut, x, y, Size::Large, Button::White);
}
