//! SSH to a machine of the tailnet, over a stream of its tunnel. The protocol is russh's; this logs in the way
//! Tailscale SSH expects (the `none` method: the tailnet already knows who the node's owner is, and its access rules
//! decide) and runs a terminal's shell on a channel.

use std::pin::pin;
use std::rc::Rc;
use std::sync::Arc;

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use futures::future::Either;
use futures::{FutureExt, StreamExt, select};
use russh::ChannelMsg;
use russh::client::{self, AuthResult, Handle, Handler, Session};
use russh::keys::PublicKeyOrCertificate;

use crate::netmap::Machine;
use crate::tunnel::Tunnel;
use crate::web;

/// How long a machine has to accept the connection.
const CONNECT_TIMEOUT: u64 = 20_000;

struct Client {
    /// The host keys the tailnet lists for the machine.
    host_keys: Vec<String>,
    banners: UnboundedSender<String>,
}

/// The key of an authorized_keys line, without its comment.
fn key_of(line: &str) -> Option<(&str, &str)> {
    let mut parts = line.split_whitespace();
    Some((parts.next()?, parts.next()?))
}

impl Handler for Client {
    type Error = russh::Error;

    async fn auth_banner(&mut self, banner: &str, _: &mut Session) -> Result<(), russh::Error> {
        let _ = self.banners.unbounded_send(banner.to_owned());
        Ok(())
    }

    /// A machine with Tailscale SSH has its host keys in the netmap, and must show one of them. Any other SSH server
    /// is taken on the tunnel's word: only the machine that holds the node key the control plane listed can answer
    /// in it.
    async fn check_server_key(&mut self, key: &PublicKeyOrCertificate) -> Result<bool, russh::Error> {
        if self.host_keys.is_empty() {
            return Ok(true);
        }
        let PublicKeyOrCertificate::PublicKey { key, .. } = key else { return Ok(false) };
        let Ok(shown) = key.to_openssh() else { return Ok(false) };
        Ok(self.host_keys.iter().any(|known| key_of(known).is_some() && key_of(known) == key_of(&shown)))
    }
}

/// A session on a machine, logged in.
#[derive(Clone)]
pub struct Ssh {
    handle: Rc<Handle<Client>>,
}

pub enum ShellEvent {
    Data(Vec<u8>),
    /// The shell ended, with its exit status when it had one.
    Exit(Option<u32>),
}

enum Command {
    Write(Vec<u8>),
    Resize(u16, u16),
    Close,
}

/// A terminal's end of a shell on the machine. Dropping it closes the shell.
pub struct Shell {
    commands: UnboundedSender<Command>,
}

impl Shell {
    pub fn write(&self, bytes: &[u8]) {
        let _ = self.commands.unbounded_send(Command::Write(bytes.to_vec()));
    }

    pub fn resize(&self, columns: u16, rows: u16) {
        let _ = self.commands.unbounded_send(Command::Resize(columns, rows));
    }

    pub fn close(&self) {
        let _ = self.commands.unbounded_send(Command::Close);
    }
}

impl Ssh {
    /// Logs in to `machine` as `user`. `banner` gets what the machine says meanwhile: Tailscale SSH's check mode
    /// sends the page to approve the session at.
    pub async fn connect(tunnel: &Tunnel, machine: &Machine, user: &str, mut banner: impl FnMut(String)) -> Result<Ssh, String> {
        let stream = tunnel.connect(22);
        select! {
            opened = stream.opened().fuse() => opened.map_err(|error| format!("{}: {error}", machine.name))?,
            () = web::sleep(CONNECT_TIMEOUT).fuse() => return Err(format!("{} did not answer", machine.name)),
        }
        let (banners, mut received) = unbounded();
        let client = Client { host_keys: machine.ssh_host_keys.clone(), banners };
        let mut handle = client::connect_stream(Arc::new(client::Config::default()), stream, client).await.map_err(|error| format!("{}: {error}", machine.name))?;
        let result = {
            let mut login = pin!(handle.authenticate_none(user).fuse());
            loop {
                select! {
                    result = login => break result,
                    text = received.next() => banner(text.unwrap_or_default()),
                }
            }
        };
        match result {
            Ok(AuthResult::Success) => Ok(Ssh { handle: Rc::new(handle) }),
            Ok(AuthResult::Failure { .. }) => Err(format!("{} did not let {user} in. Tailscale SSH must be on there (tailscale up --ssh), and the tailnet's access rules must allow this user.", machine.name)),
            Err(error) => Err(format!("{}: {error}", machine.name)),
        }
    }

    /// Runs `command` on a terminal of `columns` by `rows`, the user's shell when there is none. `events` gets its
    /// output and its end.
    pub fn shell(&self, command: Option<String>, columns: u16, rows: u16, mut events: impl FnMut(ShellEvent) + 'static) -> Shell {
        let (commands, received) = unbounded();
        let handle = self.handle.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let status = match run(&handle, command, columns, rows, received, &mut events).await {
                Ok(status) => status,
                Err(error) => {
                    events(ShellEvent::Data(format!("{error}\r\n").into_bytes()));
                    None
                }
            };
            events(ShellEvent::Exit(status));
        });
        Shell { commands }
    }
}

async fn run(handle: &Handle<Client>, command: Option<String>, columns: u16, rows: u16, mut commands: UnboundedReceiver<Command>, events: &mut impl FnMut(ShellEvent)) -> Result<Option<u32>, russh::Error> {
    let mut channel = handle.channel_open_session().await?;
    channel.request_pty(false, "xterm-256color", columns.into(), rows.into(), 0, 0, &[]).await?;
    match command {
        Some(command) => channel.exec(true, command).await?,
        None => channel.request_shell(true).await?,
    }
    let mut status = None;
    loop {
        let next = {
            let mut message = pin!(channel.wait().fuse());
            select! {
                message = message => Either::Left(message),
                command = commands.next() => Either::Right(command),
            }
        };
        match next {
            Either::Left(Some(ChannelMsg::Data { data })) => events(ShellEvent::Data(data.to_vec())),
            Either::Left(Some(ChannelMsg::ExtendedData { data, .. })) => events(ShellEvent::Data(data.to_vec())),
            Either::Left(Some(ChannelMsg::ExitStatus { exit_status })) => status = Some(exit_status),
            Either::Left(Some(ChannelMsg::Close) | None) => return Ok(status),
            Either::Left(Some(_)) => {}
            Either::Right(Some(Command::Write(bytes))) => channel.data_bytes(bytes).await?,
            Either::Right(Some(Command::Resize(columns, rows))) => channel.window_change(columns.into(), rows.into(), 0, 0).await?,
            Either::Right(Some(Command::Close) | None) => {
                channel.close().await?;
                return Ok(status);
            }
        }
    }
}
