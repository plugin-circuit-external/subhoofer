//! The editor's side in the web page. The plugin runs here, too, but without sound: the levels come from the module.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use atomic_float::AtomicF32;
use wclap_nih::{page, Reader, FIRST_PLUGIN_TYPE};

pub(crate) fn connect(in_meter: Arc<AtomicF32>, out_meter: Arc<AtomicF32>) {
    page::on_receive(move |message_type, payload| {
        let mut r = Reader(payload);
        if message_type == FIRST_PLUGIN_TYPE {
            if let (Some(input), Some(output)) = (r.f32(), r.f32()) {
                in_meter.store(input, Ordering::Relaxed);
                out_meter.store(output, Ordering::Relaxed);
            }
        }
    });
}
