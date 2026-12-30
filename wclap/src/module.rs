//! Takes the place of the editor in the plugin's own program, which has no window: it is in the page.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use atomic_float::AtomicF32;
use nih_plug::prelude::Editor;
use nih_plug_egui::create_page_editor;
use wclap_nih::module::{Page, PageExtension};
use wclap_nih::{Writer, FIRST_PLUGIN_TYPE};

use crate::SubhooferParams;

pub(crate) fn create(params: Arc<SubhooferParams>, in_meter: Arc<AtomicF32>, out_meter: Arc<AtomicF32>) -> Option<Box<dyn Editor>> {
    create_page_editor(params.editor_state.clone(), params, None, Meters { levels: [in_meter, out_meter], sent: None })
}

/// The levels of input and output, two f32
struct Meters {
    levels: [Arc<AtomicF32>; 2],
    sent: Option<[f32; 2]>,
}

impl PageExtension for Meters {
    fn opened(&mut self, page: &Page) {
        self.sent = None;
        self.update(page);
    }

    fn update(&mut self, page: &Page) {
        let levels = self.levels.each_ref().map(|level| level.load(Ordering::Relaxed));
        if self.sent != Some(levels) {
            let mut w = Writer::default();
            w.f32(levels[0]).f32(levels[1]);
            page.send(FIRST_PLUGIN_TYPE, &w.0);
            self.sent = Some(levels);
        }
    }
}
