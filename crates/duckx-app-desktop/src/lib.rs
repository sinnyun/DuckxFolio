//! Duckx editor view for an existing GPUI host.

mod ai;
mod clip_mask;
mod clipboard;
mod comic;
mod comic_bake;
mod copy_files;
mod copy_files_modal;
mod copy_files_scan;
mod custom_png;
mod custom_svg;
mod editor;
mod emoji_library;
mod file_ops;
mod font_store;
mod images;
mod picker;
mod pip_native;
mod pip_window;
mod platform_host;
mod project;
mod recent_docs;
mod recovery;
mod style_store;
mod tasks;
mod text_edit;
mod theme_host;
mod toolbar;
mod tortoise_svn;
mod updater;

pub use duckx_core as core;
pub use editor::Editor;
pub use gpui_duckx::primitives::icon::install_tabler_icons;

struct EditorKeysBound;
impl gpui::Global for EditorKeysBound {}

/// Register the editor text bindings for the application.
pub fn bind_editor_keys(cx: &mut gpui::App) {
    if cx.try_global::<EditorKeysBound>().is_none() {
        text_edit::bind_text_keys(cx);
        cx.set_global(EditorKeysBound);
    }
}
