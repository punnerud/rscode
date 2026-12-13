//! Webviews in the browser: there is no native web view to lay over the canvas (an iframe over GPUI's canvas is not
//! built), so `supported` is false and a `Webview` made anyway loads nothing, shows nothing and never has the keyboard.

pub use std::rc::Rc as Retained;
use std::rc::Rc;

use gpui::{App, Bounds, Pixels, Window};

use super::{Resources, Webview};

/// Stands in for the native view `place` positions.
#[derive(Clone)]
pub struct View;

pub fn supported() -> bool {
    false
}

pub(super) struct Native {
    /// Kept as the native views keep it; nothing asks it for a resource.
    _resources: Rc<Resources>,
}

impl Native {
    pub(super) fn new(_window: &Window, resources: Rc<Resources>, _url: String) -> Self {
        Native { _resources: resources }
    }

    pub(super) fn view(&self) -> View {
        View
    }

    pub(super) fn hide(&self) {}

    pub(super) fn edit_command(&self, _command: &str) {}

    pub(super) fn take_keyboard(&self) {}

    pub(super) fn release_keyboard(&self) {}

    pub(super) fn has_keyboard(&self) -> bool {
        false
    }

    pub(super) fn open_inspector(&self) {}

    pub(super) fn evaluate(&self, _script: &str) {}
}

pub fn place(_view: &View, _window: &mut Window, _bounds: Bounds<Pixels>, _cx: &mut App) {}

pub struct ClipView;

impl ClipView {
    pub fn hide(&self) {}

    pub fn remove(&self) {}

    pub fn new(_window: &Window, _webview: &Webview) -> Retained<Self> {
        Rc::new(ClipView)
    }

    #[allow(clippy::too_many_arguments, reason = "the signature of the native clip views")]
    pub fn place(&self, _webview: &View, _window: &mut Window, _bounds: Bounds<Pixels>, _webview_frame: Bounds<Pixels>, _hit_rects: Vec<Bounds<Pixels>>, _hole: Option<Bounds<Pixels>>, _cx: &mut App) {}
}
