//! The browser build's search of the menu bar: every enabled item of every menu in one picker, named by its path
//! (`Edit → Replace`). The Help menu opens it: a tap on Help on a phone, a typed character while Help is open, or its
//! Search Menus item. The item the picker is on highlights its menu's title in the bar; accepting runs it.

use gpui::{Context, Window};

use super::focus::MenubarState;
use super::{Menubar, custom_menu_actions};
use crate::commands::Outcome;
use crate::main_thread_quick_open::Owner;
use crate::menus::{MenuAction, mnemonic_menu_label};
use crate::quick_input::{Entry, Event, Item, Kind, QuickInput};
use crate::workbench::Workbench;

/// Between the menus of a path.
const STEP: &str = " \u{2192} ";

impl Workbench {
    pub(in crate::workbench) fn register_menu_search_commands(&mut self) {
        self.commands.register("workbench.action.searchMenus", |workbench, _, window, cx| {
            workbench.show_menu_search(String::new(), window, cx);
            Outcome::done()
        });
    }

    /// The Help menu's place in the bar: the last menu.
    fn help_menu_index(&self, window: &Window) -> Option<usize> {
        self.menubar(window).menus.len().checked_sub(1)
    }

    /// A press on title `index` that opens the search in place of the menu: Help's, where there is no keyboard to
    /// type on until an input has the focus (a phone, a tablet).
    pub(in crate::workbench) fn menu_search_takes_title(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !crate::web_storage::is_touch() || self.help_menu_index(window) != Some(index) {
            return false;
        }
        self.show_menu_search(String::new(), window, cx);
        true
    }

    /// A character typed while the Help menu is open starts the search with it; true when it did.
    pub(in crate::workbench) fn menu_search_takes_key(&mut self, keystroke: &gpui::Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let modifiers = keystroke.modifiers;
        let typed = keystroke.key_char.as_deref().filter(|typed| typed.chars().count() == 1 && typed.chars().all(char::is_alphanumeric));
        let Some(typed) = typed.filter(|_| !modifiers.control && !modifiers.alt && !modifiers.platform) else { return false };
        if self.menubar_focus.state != MenubarState::Open || self.menubar_focus.focused != self.help_menu_index(window) {
            return false;
        }
        let typed = typed.to_owned();
        self.hide_context_menu(window, cx);
        self.show_menu_search(typed, window, cx);
        true
    }

    fn show_menu_search(&mut self, value: String, window: &mut Window, cx: &mut Context<Self>) {
        let menubar = self.menubar(window);
        let context = self.key_context(window);
        let mut found = Vec::new();
        // Help's own items first: the picker stands in for its menu on a phone.
        let order = (0..menubar.menus.len()).rev().take(1).chain(0..menubar.menus.len().saturating_sub(1));
        for index in order {
            let (title, actions) = &menubar.menus[index];
            collect(&custom_menu_actions(&menubar, actions), &menubar, &mut vec![mnemonic_menu_label(title)], index, &mut found);
        }
        let entries = found
            .iter()
            .enumerate()
            .map(|(handle, (id, label, _))| {
                let keybinding = self.keybindings.resolver.lookup_primary_keybinding(id, &context);
                let keybinding = keybinding.map(|item| item.keybinding.iter().map(|chord| chord.key_caps()).collect()).unwrap_or_default();
                Entry::Item(Item { handle: handle as i64, label: label.clone(), keybinding, ..Item::default() })
            })
            .collect();
        let mut input = QuickInput::new(0, Kind::QuickPick);
        input.placeholder = Some("Search the Menus".into());
        input.set_items(entries);
        if !value.is_empty() {
            // The caret after the typed character, so the next one follows it.
            let end = value.len();
            input.set_value(value);
            input.set_value_selection(Some((end, end)));
        }
        let id = self.quick_inputs.add(input, Owner::MenuSearch(found.into_iter().map(|(id, _, menu)| (id, menu)).collect()));
        self.show_quick_input(id, window, cx);
        self.flush_quick_input_events(window, cx);
    }

    pub fn menu_search_event(&mut self, id: i64, event: Event, window: &mut Window, cx: &mut Context<Self>) {
        let pick = |workbench: &Self, handle: i64| match workbench.quick_inputs.owner(id) {
            Some(Owner::MenuSearch(found)) => found.get(handle as usize).cloned(),
            _ => None,
        };
        match event {
            // The bar shows where the item lives.
            Event::ChangeActive(handles) => {
                self.menu_search_highlight = handles.first().and_then(|&handle| pick(self, handle)).map(|(_, menu)| menu);
                cx.notify();
            }
            Event::Accept(_) => {
                let Some(&handle) = self.quick_inputs.get(id).and_then(|input| input.selected_handles().first().copied()).as_ref() else { return };
                let Some((command, _)) = pick(self, handle) else { return };
                self.hide_quick_input_by_id(id, window, cx);
                self.run_menu_command(&command, window, cx);
            }
            Event::Hide => {
                self.menu_search_highlight = None;
                self.quick_inputs.remove(id);
                cx.notify();
            }
            _ => {}
        }
    }
}

/// The enabled commands under `actions` as `(id, path, menu)`; the search's own item is left out.
fn collect(actions: &[MenuAction], menubar: &Menubar, path: &mut Vec<String>, menu: usize, found: &mut Vec<(String, String, usize)>) {
    for action in actions {
        match action {
            MenuAction::Command { id, title, enabled: true, .. } if id != "workbench.action.searchMenus" => {
                found.push((id.clone(), format!("{}{STEP}{}", path.join(STEP), mnemonic_menu_label(title)), menu));
            }
            MenuAction::Submenu { title, actions, .. } => {
                path.push(mnemonic_menu_label(title));
                collect(actions, menubar, path, menu, found);
                path.pop();
            }
            _ => {}
        }
    }
}
