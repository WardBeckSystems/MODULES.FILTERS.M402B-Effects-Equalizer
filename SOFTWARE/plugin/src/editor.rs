// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M402B front panel: the module's face as the XTM draws it (face.json, written by the XTM's
//! tools/plugin-faces.mjs from Filters.WBSps.ca/web/M402B.ts), its keys and knobs on this plugin's parameters.

use crate::plugin::{Params402B};
use nih_plug::prelude::*;
use std::sync::{Arc, LazyLock};
use wbs_panel::egui::{self, Frame};
use wbs_panel::nih_plug_egui::{create_egui_editor, EguiState};
use wbs_panel::{Bind, Rack, Wiring};

static RACK: LazyLock<Rack> = LazyLock::new(|| Rack::new(include_str!("../face.json")));

pub fn default_state() -> Arc<EguiState> {
    let (w, h) = RACK.size(1.5);
    EguiState::from_size(w, h)
}

struct Wired<'a> {
    p: &'a Params402B,
}

impl Wiring for Wired<'_> {
    fn bind(&self, key: &str) -> Option<Bind> {
        let p = self.p;
        Some(match key {
            "hf" => Bind::parameter(&p.hf),
            "pres" => Bind::parameter(&p.pres),
            "pres_f" => Bind::parameter(&p.pres_f),
            "lf" => Bind::parameter(&p.lf),
            "lf_f" => Bind::parameter(&p.lf_f),
            "lf_cut" => Bind::parameter(&p.lf_cut),
            _ => return None,
        })
    }

    fn meter(&self, name: &str) -> f32 {
        let _ = name;
        0.0
    }
}

pub fn create(params: Arc<Params402B>) -> Option<Box<dyn Editor>> {
    create_egui_editor(params.editor_state.clone(), (), |ctx, _| wbs_panel::setup(ctx), move |ctx, setter, _| {
        egui::CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            RACK.show(ui, setter, &Wired { p: &params });
        });
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every knob and key of the face turns one of this plugin's parameters.
    #[test]
    fn the_face_is_wired() {
        let p = Params402B::default();
        let w = Wired { p: &p };
        for k in RACK.faces[0].keys() {
            assert!(w.bind(k).is_some(), "{k} has no parameter");
        }
    }
}
