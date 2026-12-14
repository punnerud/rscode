//! The browser's Full Screen View (View menu): the title bar and the status bar stay, and the activity bar, the side
//! bars and the panel give their room to the editor area. Not upstream's: a phone's screen has no room for the parts,
//! and zen mode also hides the two bars that hold the menus and the editor's status.

use gpui::{Context, Window};

use super::Workbench;
use super::layout::Part;
use crate::commands::Outcome;

/// The parts the view hides besides the activity bar, which `is_part_visible` hides while the view is on.
const PARTS: [Part; 3] = [Part::SideBar, Part::Panel, Part::AuxiliaryBar];

impl Workbench {
    pub(super) fn register_editor_only_view_actions(&mut self) {
        self.commands.register("workbench.action.toggleEditorOnlyView", |workbench, _, window, cx| {
            workbench.toggle_editor_only_view(window, cx);
            Outcome::done()
        });
    }

    /// On: hides the parts and keeps which of them showed. Off: shows those again.
    fn toggle_editor_only_view(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.editor_only_view.take() {
            Some(shown) => {
                for (part, shown) in PARTS.into_iter().zip(shown) {
                    if shown {
                        self.set_part_hidden(part, false, cx);
                    }
                }
            }
            None => {
                let shown = PARTS.map(|part| self.is_part_visible(part));
                for (part, shown) in PARTS.into_iter().zip(shown) {
                    if shown {
                        self.set_part_hidden(part, true, cx);
                    }
                }
                self.editor_only_view = Some(shown);
                window.focus(&self.editor_focus.clone(), cx);
            }
        }
        cx.notify();
    }
}
