//! Whether everything on the screen can be drawn yet. The first seconds go to putting
//! the town on the graphics card and to building its pipelines, and show an empty
//! field; --shots and the like wait for that instead of guessing how long it takes.

use bevy::{
    prelude::*,
    render::{render_resource::PipelineCache, Render, RenderApp, RenderSystems},
};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Frames in a row with no pipeline still being built.
static STEADY: AtomicU32 = AtomicU32::new(0);

pub fn install(app: &mut App) {
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.add_systems(Render, count.in_set(RenderSystems::Cleanup));
    }
}

fn count(cache: Res<PipelineCache>) {
    if cache.waiting_pipelines().next().is_some() {
        STEADY.store(0, Relaxed);
    } else {
        STEADY.fetch_add(1, Relaxed);
    }
}

/// Nothing new has had to be built for this many frames.
pub fn for_frames(n: u32) -> bool {
    STEADY.load(Relaxed) >= n
}
