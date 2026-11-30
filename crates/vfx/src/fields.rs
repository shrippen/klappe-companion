//! Text keys of the plain fields a page shows (inputs, times, notes). Checklist points have
//! theirs beside the type in `model`; both are listed by `all_keys`.

use crate::model::{AfterShoot, Day, Hdri, Lens, Run, Scan, Setup, Take, VfxTask};

impl Day {
    pub const NAME: &'static str = "vfx.day.name";
    pub const DATE: &'static str = "vfx.day.date";
}

impl Run {
    pub const NAME: &'static str = "vfx.run.name";
    pub const ROOM: &'static str = "vfx.run.room";
    pub const NOTES: &'static str = "vfx.run.notes";
}

impl Scan {
    pub const TIME: &'static str = "vfx.scan.time";
    pub const OSMO_CLIPS: &'static str = "vfx.scan.osmo_clips";
    pub const NIKON_COUNT: &'static str = "vfx.scan.nikon_count";
    pub const NIKON_FIRST: &'static str = "vfx.scan.nikon_first";
    pub const NIKON_LAST: &'static str = "vfx.scan.nikon_last";
    pub const COLOR_CARD_CLIP: &'static str = "vfx.scan.color_card_clip";
}

impl Hdri {
    pub const HEIGHT: &'static str = "vfx.hdri.height";
    pub const ISO: &'static str = "vfx.hdri.iso";
    pub const WHITE_BALANCE: &'static str = "vfx.hdri.white_balance";
    pub const EXPOSURE_COUNT: &'static str = "vfx.hdri.exposure_count";
}

impl AfterShoot {
    pub const CLEAN_PLATE_CLIP: &'static str = "vfx.after.clean_plate_clip";
}

impl Setup {
    pub const SCENE: &'static str = "vfx.head.scene";
    pub const NUMBER: &'static str = "vfx.head.number";
    pub const CAMERA: &'static str = "vfx.head.camera";
    pub const TASKS: &'static str = "vfx.head.tasks";
    pub const TASKS_NOTE: &'static str = "vfx.head.tasks_note";
    pub const NOTES: &'static str = "vfx.head.notes";
    pub const SQUEEZE: &'static str = "vfx.rig.squeeze";
    pub const APERTURE: &'static str = "vfx.rig.aperture";
    pub const FPS: &'static str = "vfx.rig.fps";
    pub const SHUTTER: &'static str = "vfx.rig.shutter";
    pub const ISO: &'static str = "vfx.rig.iso";
    pub const WHITE_BALANCE: &'static str = "vfx.rig.white_balance";
    pub const TINT: &'static str = "vfx.rig.tint";
    pub const RESOLUTION: &'static str = "vfx.rig.resolution";
    pub const RING_SWEEP_CLIP: &'static str = "vfx.ring.sweep_clip";
    pub const RING_KLECKS_NAME: &'static str = "vfx.ring.klecks_name";
    pub const RING_NOTE: &'static str = "vfx.ring.note";
}

impl Take {
    pub const NAME: &'static str = "vfx.take.name";
    pub const PATTERN_FROM: &'static str = "vfx.take.pattern_from";
    pub const PATTERN_TO: &'static str = "vfx.take.pattern_to";
    pub const OFFSET: &'static str = "vfx.take.offset";
    pub const VFX: &'static str = "vfx.take.vfx";
    pub const FOCUS_START: &'static str = "vfx.take.focus_start";
    pub const FOCUS_END: &'static str = "vfx.take.focus_end";
    pub const USEFUL: &'static str = "vfx.take.useful";
    pub const NOTES: &'static str = "vfx.take.notes";
    pub const TIME: &'static str = "vfx.take.time";
}

impl VfxTask {
    pub const FROM_FRAME: &'static str = "vfx.task.from_frame";
    pub const TO_FRAME: &'static str = "vfx.task.to_frame";
    pub const TEXT: &'static str = "vfx.task.text";
}

impl Lens {
    pub const NAME: &'static str = "vfx.lens.name";
}
