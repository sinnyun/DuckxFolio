//! 原有 Duckx 图标，直接交给 GPUI，避免申请宿主的全局资源路径。

use std::sync::{Arc, LazyLock};

use gpui::{Image, ImageFormat};

pub(crate) fn logo(dark: bool, large: bool) -> Arc<Image> {
    static LIGHT_DOCK: LazyLock<Arc<Image>> = LazyLock::new(|| {
        png(include_bytes!(
            "../../../assets/icons/duckx/duckx_icon_64_b.png"
        ))
    });
    static DARK_DOCK: LazyLock<Arc<Image>> = LazyLock::new(|| {
        png(include_bytes!(
            "../../../assets/icons/duckx/duckx_icon_64_w.png"
        ))
    });
    static LIGHT_ABOUT: LazyLock<Arc<Image>> = LazyLock::new(|| {
        png(include_bytes!(
            "../../../assets/icons/duckx/duckx_icon_128_b.png"
        ))
    });
    static DARK_ABOUT: LazyLock<Arc<Image>> = LazyLock::new(|| {
        png(include_bytes!(
            "../../../assets/icons/duckx/duckx_icon_128_w.png"
        ))
    });
    Arc::clone(match (dark, large) {
        (false, false) => &LIGHT_DOCK,
        (true, false) => &DARK_DOCK,
        (false, true) => &LIGHT_ABOUT,
        (true, true) => &DARK_ABOUT,
    })
}

fn png(bytes: &[u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))
}
