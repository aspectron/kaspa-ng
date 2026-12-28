#![allow(dead_code)]

use super::*;

pub struct UtxoManager {
}

impl UtxoManager {
    pub fn new() -> Self {
        Self { }
    }

    pub fn render(&mut self, _core: &mut Core, ui : &mut Ui, _rc : &RenderContext) {

        egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui, |ui| {
            ui.label(i18n("UTXO Manager"));

            ui.label("");
            ui.label("UTXO management is not implemented in this beta release.");
            ui.label("");

        });

    }
}