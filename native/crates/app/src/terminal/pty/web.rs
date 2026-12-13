//! The PTY in the browser: a page starts no process and opens no terminal device, so `spawn` always fails and the
//! terminal shows the launch error, as it does for a shell that is not found.

use std::collections::HashMap;
use std::io;
use std::path::Path;

use futures::channel::mpsc::UnboundedSender;

use super::PtyEvent;

/// Never made: `spawn` is its one constructor.
pub struct Pty {
    pub pid: i32,
}

impl Pty {
    #[allow(clippy::too_many_arguments, reason = "node-pty's spawn options, as the native PTYs take them")]
    pub fn spawn(_executable: &Path, _args: &[String], _cwd: &Path, _env: &HashMap<String, String>, _cols: u16, _rows: u16, _conpty_inherit_cursor: bool, _events: UnboundedSender<PtyEvent>) -> io::Result<Pty> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "a terminal process cannot be started in the browser"))
    }

    pub fn write(&mut self, _data: &[u8]) {}

    pub fn resize(&self, _cols: u16, _rows: u16) {}

    pub fn kill(&self, _signal: i32) {}

    pub fn has_child_processes(&self) -> bool {
        false
    }

    pub fn foreground_process(&self) -> Option<String> {
        None
    }

    pub fn cwd(&self) -> Option<String> {
        None
    }
}
