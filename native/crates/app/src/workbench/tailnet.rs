//! The browser build's way to the user's own machines: Connect to Machine over Tailscale logs the page in to their
//! tailnet, lists its machines, asks for the user to be there and what a terminal runs, and opens an SSH session
//! (tailnet_remote.rs). From then on a new terminal is a shell on the machine.

use std::time::Duration;

use gpui::{ClickEvent, Context, Div, Rgba, Stateful, Window, div, prelude::*};
use tailnet::netmap::Machine;
use tailnet::ssh::Ssh;
use tailnet::Login;

use super::Workbench;
use super::hover::{HoverContent, HoverOptions};
use crate::commands::Outcome;
use crate::main_thread_quick_open::Owner;
use crate::quick_input::{Entry, Event, Item, Kind, QuickInput};
use crate::tailnet_remote::{self, Remote};

/// How often the control plane is asked whether the user logged in.
const LOGIN_POLL: Duration = Duration::from_secs(3);
/// Attaches to the machine's last tmux session, or starts one.
const TMUX: &str = "tmux attach || tmux new-session";

/// The step a picker of the connection is at.
pub enum TailnetInput {
    /// Which machine, by handle.
    Machine(Vec<Machine>),
    /// Which user on the machine.
    User(Machine),
    /// What a terminal runs: the shell (handle 0) or tmux (1).
    Session(Machine, String),
}

impl Workbench {
    pub(super) fn register_tailnet_commands(&mut self) {
        self.commands.register("rscode.tailnet.connect", |workbench, _, window, cx| {
            workbench.tailnet_log_in(window, cx);
            Outcome::done()
        });
        self.commands.register("rscode.tailnet.logOut", |workbench, _, _, cx| {
            tailnet_remote::set_remote(None);
            let mut node = tailnet_remote::take_node();
            node.forget();
            tailnet_remote::keep_node(node);
            workbench.tailnet_status = None;
            cx.notify();
            Outcome::done()
        });
    }

    fn set_tailnet_status(&mut self, status: Option<String>, cx: &mut Context<Self>) {
        self.tailnet_status = status.or_else(|| tailnet_remote::remote_label().map(|label| format!("SSH: {label}")));
        cx.notify();
    }

    /// Logs the page in to the tailnet, waiting while the user does it in their browser, then lists the machines.
    fn tailnet_log_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_tailnet_status(Some("Tailscale: Logging In...".into()), cx);
        cx.spawn_in(window, async move |workbench, cx| {
            let mut node = tailnet_remote::take_node();
            let mut asked = false;
            let machines = loop {
                match node.login().await {
                    Ok(Login::Ready) => break node.machines().await,
                    Ok(Login::Browser(url)) if !asked => tailnet_remote::show_login(&url, "Log in to Tailscale to reach your machines from this page. The page joins your tailnet as the machine rscode-web."),
                    Ok(Login::Approval) if !asked => tailnet_remote::show_login("", "Waiting for an admin of your tailnet to approve the machine rscode-web."),
                    Ok(_) => {}
                    Err(error) => break Err(error),
                }
                asked = true;
                cx.background_executor().timer(LOGIN_POLL).await;
                if tailnet_remote::login_cancelled() {
                    break Err(String::new());
                }
            };
            tailnet_remote::hide_login();
            tailnet_remote::keep_node(node);
            let _ = workbench.update_in(cx, |workbench, window, cx| {
                workbench.set_tailnet_status(None, cx);
                match machines {
                    Ok(machines) => workbench.show_tailnet_machines(machines, window, cx),
                    Err(error) if error.is_empty() => {}
                    Err(error) => workbench.notify_error(format!("Tailscale: {error}")),
                }
            });
        })
        .detach();
    }

    fn show_tailnet_input(&mut self, input: QuickInput, step: TailnetInput, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.quick_inputs.add(input, Owner::Tailnet(step));
        self.show_quick_input(id, window, cx);
        self.flush_quick_input_events(window, cx);
    }

    fn show_tailnet_machines(&mut self, mut machines: Vec<Machine>, window: &mut Window, cx: &mut Context<Self>) {
        if machines.is_empty() {
            return self.notify_warning("Tailscale: your tailnet has no other machine to connect to.");
        }
        // Those that answer first, those with Tailscale SSH before the rest.
        machines.sort_by_key(|machine| (!machine.online, machine.ssh_host_keys.is_empty(), machine.name.to_lowercase()));
        let entries = machines.iter().enumerate().map(|(handle, machine)| {
            let state = if machine.online { "" } else { ", offline" };
            let ssh = if machine.ssh_host_keys.is_empty() { "" } else { ", Tailscale SSH" };
            Entry::Item(Item { handle: handle as i64, label: machine.name.clone(), description: Some(format!("{} {}{ssh}{state}", machine.address, machine.os)), ..Item::default() })
        });
        let mut input = QuickInput::new(0, Kind::QuickPick);
        input.title = Some("Connect to Machine over Tailscale".into());
        input.placeholder = Some("Select the machine to open a terminal on".into());
        input.match_on_description = true;
        input.set_items(entries.collect());
        self.show_tailnet_input(input, TailnetInput::Machine(machines), window, cx);
    }

    pub fn tailnet_input_event(&mut self, id: i64, event: Event, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            Event::Accept(_) => {
                let picked = self.quick_inputs.get(id).and_then(|input| input.selected_handles().first().copied());
                let value = self.quick_inputs.get(id).map(|input| input.input_box.value.trim().to_owned()).unwrap_or_default();
                let Some(Owner::Tailnet(step)) = self.quick_inputs.owner(id) else { return };
                match step {
                    TailnetInput::Machine(machines) => {
                        let Some(machine) = picked.and_then(|handle| machines.get(handle as usize)).cloned() else { return };
                        self.hide_quick_input_by_id(id, window, cx);
                        let mut input = QuickInput::new(0, Kind::InputBox);
                        input.title = Some(format!("User on {}", machine.name));
                        input.placeholder = Some("The user to log in as on the machine".into());
                        input.ignore_focus_out = true;
                        input.input_box.set_value(tailnet_remote::stored_user());
                        self.show_tailnet_input(input, TailnetInput::User(machine), window, cx);
                    }
                    TailnetInput::User(machine) => {
                        if value.is_empty() {
                            return;
                        }
                        let machine = machine.clone();
                        self.hide_quick_input_by_id(id, window, cx);
                        tailnet_remote::store_user(&value);
                        let mut input = QuickInput::new(0, Kind::QuickPick);
                        input.title = Some(format!("Terminals on {}", machine.name));
                        input.placeholder = Some("Select what a terminal runs on the machine".into());
                        let tmux = Item { handle: 1, label: "tmux".into(), description: Some("Attach to the last session, or start one".into()), ..Item::default() };
                        input.set_items(vec![Entry::Item(Item { handle: 0, label: "Shell".into(), description: Some(format!("The login shell of {value}")), ..Item::default() }), Entry::Item(tmux)]);
                        self.show_tailnet_input(input, TailnetInput::Session(machine, value), window, cx);
                    }
                    TailnetInput::Session(machine, user) => {
                        let (machine, user) = (machine.clone(), user.clone());
                        self.hide_quick_input_by_id(id, window, cx);
                        self.tailnet_connect(machine, user, (picked == Some(1)).then(|| TMUX.to_owned()), window, cx);
                    }
                }
            }
            Event::Hide => self.quick_inputs.remove(id),
            _ => {}
        }
    }

    /// Opens the tunnel and the SSH session, then the first terminal on the machine.
    fn tailnet_connect(&mut self, machine: Machine, user: String, command: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.set_tailnet_status(Some(format!("Tailscale: Connecting to {}...", machine.name)), cx);
        cx.spawn_in(window, async move |workbench, cx| {
            let mut node = tailnet_remote::take_node();
            let tunnel = node.connect(&machine).await;
            tailnet_remote::keep_node(node);
            let session = match tunnel {
                // What the machine says while it decides: Tailscale SSH's check mode names the page to approve at.
                Ok(tunnel) => {
                    let (banners, mut banner_cx) = (workbench.clone(), cx.clone());
                    Ssh::connect(&tunnel, &machine, &user, |banner| {
                        let _ = banners.update(&mut banner_cx, |workbench, _| workbench.notify(crate::notifications::Notification::new(crate::notifications::Severity::Info, banner.trim().to_owned())));
                    })
                    .await
                }
                Err(error) => Err(error),
            };
            let _ = workbench.update_in(cx, |workbench, window, cx| match session {
                Ok(ssh) => {
                    tailnet_remote::set_remote(Some(Remote { ssh, label: format!("{user}@{}", machine.name), command }));
                    workbench.set_tailnet_status(None, cx);
                    drop(workbench.execute_command("workbench.action.terminal.new", Vec::new(), window, cx));
                }
                Err(error) => {
                    workbench.set_tailnet_status(None, cx);
                    workbench.notify_error(format!("Tailscale: {error}"));
                }
            });
        })
        .detach();
    }

    /// The connection as a status bar entry (`SSH: user@machine`), shown while there is one or one is being made;
    /// a press connects to another machine.
    pub(super) fn tailnet_status_item(&self, foreground: Rgba, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let status = self.tailnet_status.clone()?;
        let item = div()
            .id("status.tailnet")
            .h_full()
            .px(gpui::px(5.))
            .flex()
            .items_center()
            .text_color(foreground)
            .cursor_pointer()
            .child(status)
            .on_click(cx.listener(|workbench, _: &ClickEvent, window, cx| drop(workbench.execute_command("rscode.tailnet.connect", Vec::new(), window, cx))))
            .child(self.hover_target("status.tailnet", HoverContent::Text("Connect to Machine over Tailscale".into()), HoverOptions::status_bar()));
        Some(self.status_item_hover(item, None))
    }
}
