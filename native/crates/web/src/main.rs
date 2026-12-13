//! The browser build's entry: step 0, a GPUI window on gpui_web without threads.
#![cfg_attr(target_family = "wasm", no_main)]

#[cfg(target_family = "wasm")]
mod libc_shim;

use gpui::prelude::*;
use gpui::{App, Context, Window, WindowOptions, div, px, rgb};
use gpui_platform::application;

struct Hello;

impl Render for Hello {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().gap_2().items_center().justify_center().bg(rgb(0x181818)).text_color(rgb(0xcccccc)).font_family("IBM Plex Sans").text_size(px(24.)).child(format!("RSCode i nettleseren: {}", onig::Regex::new(r"(?<=n)ett\w+").ok().and_then(|regex| regex.find("i nettleseren")).map_or("ingen treff".to_owned(), |(start, end)| format!("regex {start}..{end}")))).child(div().text_size(px(14.)).child("Utforsker · Søk · Kildekontroll · Kjør og feilsøk"))
    }
}

fn run() {
    application().run(|cx: &mut App| {
        #[cfg(target_family = "wasm")]
        {
            let fonts = vec![std::borrow::Cow::Borrowed(include_bytes!("../fonts/IBMPlexSans-Regular.ttf").as_slice()), std::borrow::Cow::Borrowed(include_bytes!("../fonts/Lilex-Regular.ttf").as_slice())];
            if let Err(error) = cx.text_system().add_fonts(fonts) {
                web_sys::console::error_1(&format!("fonts: {error:#}").into());
            }
        }
        cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Hello)).expect("a window");
        cx.activate(true);
    });
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    run();
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    run();
}
