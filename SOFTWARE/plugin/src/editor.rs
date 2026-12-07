// Copyright (c) 2016 Tony Kuzub. All rights reserved. Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). Distribution and reuse, in part or in any form, is strictly frowned upon; usage and permissions: 1@like.audio
//! The M402B front panel after the layout drawing B 402-04-005 (Nov 1971): HF, PRES and LF top to bottom, the LF CUT
//! key and its lamp at the foot, laid out as the M462B plugin lays its bands (176 units across × 620 down, the
//! panel's 41 × 144.5 mm): each band's frequency bar knob on the left (on the module it is the outer ring of the
//! concentric switch), its gain switch on the right, the legends as the drawing prints them ("+ 0 −": boost to the
//! left of 0, cut to the right).

use crate::plugin::Params402B;
use nih_plug::prelude::*;
use std::sync::Arc;
use wbs_panel::egui::{self, Frame};
use wbs_panel::nih_plug_egui::{create_egui_editor, EguiState};
use wbs_panel::{ink, Button, Cap, Face, Led, Size};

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

fn draw(ui: &mut egui::Ui, f: &Face, s: &ParamSetter, p: &Params402B) {
    let at = |a: f32, d: f32| f.at(a, d);
    let text = |ui: &egui::Ui, a: f32, d: f32, t: &str, size: f32| {
        let (x, y) = at(a, d);
        f.text(ui.painter(), x, y, t, size, ink::LABEL)
    };

    text(ui, 88.0, 50.0, "HF", 12.0);
    let (x, y) = at(88.0, 112.0);
    f.knob(ui, s, &p.hf, x, y, Size::Large, Cap::Black, &eleven(&HF_LF), 11);
    text(ui, 88.0, 162.0, "+ 0 −", 9.0);

    text(ui, 88.0, 200.0, "PRES", 12.0);
    let (x, y) = at(44.0, 262.0);
    f.knob(ui, s, &p.pres_f, x, y, Size::Small, Cap::Black, &five(&PRES_F), 5);
    let (x, y) = at(126.0, 262.0);
    f.knob(ui, s, &p.pres, x, y, Size::Large, Cap::Black, &eleven(&PRES), 11);
    text(ui, 44.0, 304.0, "kHz", 8.5);

    text(ui, 88.0, 350.0, "LF", 12.0);
    let (x, y) = at(44.0, 412.0);
    f.knob(ui, s, &p.lf_f, x, y, Size::Small, Cap::Black, &five(&LF_F), 5);
    let (x, y) = at(126.0, 412.0);
    f.knob(ui, s, &p.lf, x, y, Size::Large, Cap::Black, &eleven(&HF_LF), 11);
    text(ui, 44.0, 454.0, "Hz", 8.5);

    text(ui, 88.0, 505.0, "LF CUT", 10.0);
    let (x, y) = at(54.0, 540.0);
    f.led(ui.painter(), x, y, Led::Red, p.lf_cut.value());
    let (x, y) = at(122.0, 540.0);
    f.push(ui, s, &p.lf_cut, x, y, Size::Large, Button::White);
}
