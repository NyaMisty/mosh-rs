// Mosh: the mobile shell
// Copyright 2012 Keith Winstein
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.
//
// In addition, as a special exception, the copyright holders give
// permission to link the code of portions of this program with the
// OpenSSL library under certain conditions as described in each
// individual source file, and distribute linked combinations including
// the two.
//
// You must obey the GNU General Public License in all respects for all
// of the code used other than OpenSSL. If you modify file(s) with this
// exception, you may extend this exception to your version of the
// file(s), but you are not obligated to do so. If you do not wish to do
// so, delete this exception statement from your version. If you delete
// this exception statement from all source files in the program, then
// also delete it here.
//
// Ported from: (new; no upstream equivalent; inspired by Blink Shell's mosh
// client state serialization)

//! Client-side mosh session persistence: serializing the cryptographic, SSP
//! transport, and terminal mirror state on unexpected exit so a later
//! `mosh` / `mosh-client` process can resume the still-running `mosh-server`
//! without modifying the wire protocol or `mosh-server`.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use mosh_network::crypto::prng::Prng;
use mosh_network::prost::Message;
pub use mosh_network::proto::session_buffers::{
    PersistedSession, SavedScrollbackLine, SavedTerminalState, SavedUserState,
};
use mosh_network::transport::compressor::{compress_str, uncompress_str};
use mosh_network::{
    freeze_timestamp, timestamp, CryptoError, Error, SenderSnapshot, State, Transport,
    TransportSnapshot,
};
use mosh_platform::select::{Select, SIGINT, SIGTERM};
use mosh_platform::session_fs;
pub use mosh_platform::session_fs::SessionLock;
use mosh_platform::tty;
use mosh_terminal::Resize;

use crate::statesync::{Complete, ReceivedScrollback, UserStream};

/// File header magic identifying a mosh-rs persisted session file.
const FILE_MAGIC: &[u8; 4] = b"MSHS";

/// Current persisted session schema version.
pub const FORMAT_VERSION: u32 = 1;

/// Default auto-resume probe timeout in milliseconds.
pub const DEFAULT_RESUME_TIMEOUT_MS: u64 = 3000;

/// Interval between probe packets while checking whether a persisted server is alive.
const PROBE_RETRY_INTERVAL_MS: u64 = 250;

/// Reserved outgoing packet sequence window written into runtime checkpoints
/// so a SIGKILL-recovered client never reuses an OCB3 nonce.
pub const CHECKPOINT_SEQ_WINDOW: u64 = 65_536;

/// Reserved fragmenter instruction ID window written into runtime checkpoints.
pub const CHECKPOINT_INST_ID_WINDOW: u64 = 65_536;

/// Reserved client SSP state number window written into runtime checkpoints.
pub const CHECKPOINT_STATE_NUM_WINDOW: u64 = 65_536;

/// Conservative upper bound on AES-128 blocks encrypted per `CHECKPOINT_SEQ_WINDOW`
/// datagrams (2048-byte max datagram = 128 blocks).
pub const CHECKPOINT_BLOCKS_WINDOW: u64 = CHECKPOINT_SEQ_WINDOW * 128;

/// Current wall-clock time in seconds since the Unix epoch.
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Generates an 8-character lowercase hexadecimal session ID.
pub fn generate_session_id() -> String {
    let mut prng = Prng::new();
    let mut bytes = [0u8; 4];
    if prng.fill(&mut bytes).is_err() {
        let fallback = (unix_now() as u32) ^ std::process::id();
        bytes = fallback.to_be_bytes();
    }
    format!(
        "{:02x}{:02x}{:02x}{:02x}",
        bytes[0], bytes[1], bytes[2], bytes[3]
    )
}

/// Validates that a session ID is safe to embed in a file name.
fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Encodes remote command arguments into a lossless length-prefixed string
/// suitable for an environment variable (`MOSH_SESSION_COMMAND`).
pub fn encode_command(args: &[String]) -> String {
    let mut out = String::new();
    for arg in args {
        out.push_str(&format!("{}:{}", arg.len(), arg));
    }
    out
}

/// Decodes a string produced by `encode_command`. Returns empty on malformed input.
pub fn decode_command(encoded: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut rest = encoded;
    while !rest.is_empty() {
        let Some((len_str, after_colon)) = rest.split_once(':') else {
            return Vec::new();
        };
        let Ok(len) = len_str.parse::<usize>() else {
            return Vec::new();
        };
        if after_colon.len() < len || !after_colon.is_char_boundary(len) {
            return Vec::new();
        }
        let (arg, next) = after_colon.split_at(len);
        args.push(arg.to_string());
        rest = next;
    }
    args
}

/// Path to the session file for `id`.
pub fn session_path(id: &str) -> io::Result<PathBuf> {
    if !is_valid_id(id) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("invalid session id: {id:?}"),
        ));
    }
    Ok(session_fs::session_dir()?.join(format!("{id}.session")))
}

/// Path to the OS lock file for `id`.
pub fn lock_path(id: &str) -> io::Result<PathBuf> {
    if !is_valid_id(id) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("invalid session id: {id:?}"),
        ));
    }
    Ok(session_fs::session_dir()?.join(format!("{id}.lock")))
}

/// Acquires the exclusive OS lock marking session `id` as actively owned by
/// this running `mosh-client`.
pub fn acquire_session_lock(id: &str) -> io::Result<Option<SessionLock>> {
    session_fs::try_acquire_lock(&lock_path(id)?)
}

/// Returns whether session `id` is currently owned by a live `mosh-client`.
pub fn is_session_active(id: &str) -> bool {
    lock_path(id).is_ok_and(|p| session_fs::is_locked(&p))
}

/// Serializes `session` to compressed bytes with the `MSHS` header.
pub fn encode_session_bytes(session: &PersistedSession) -> io::Result<Vec<u8>> {
    let raw = session.encode_to_vec();
    let compressed = compress_str(&raw).map_err(|e| io::Error::other(e.to_string()))?;
    let mut out = Vec::with_capacity(FILE_MAGIC.len() + compressed.len());
    out.extend_from_slice(FILE_MAGIC);
    out.extend_from_slice(&compressed);
    Ok(out)
}

/// Deserializes and validates a `PersistedSession` from file bytes.
pub fn decode_session_bytes(bytes: &[u8]) -> io::Result<PersistedSession> {
    if bytes.len() < FILE_MAGIC.len() || &bytes[..FILE_MAGIC.len()] != FILE_MAGIC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "not a mosh-rs session file",
        ));
    }
    let raw = uncompress_str(&bytes[FILE_MAGIC.len()..])
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    let session = PersistedSession::decode(raw.as_slice())
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    if session.version != FORMAT_VERSION {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unsupported session format version {}", session.version),
        ));
    }
    if !is_valid_id(&session.id)
        || session.ip.is_empty()
        || session.port.is_empty()
        || session.key.is_empty()
        || session.sent_states.is_empty()
        || session.received_states.is_empty()
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "incomplete persisted session",
        ));
    }
    Ok(session)
}

/// Atomically writes `session` into the private sessions directory.
pub fn save_session(session: &PersistedSession) -> io::Result<PathBuf> {
    let path = session_path(&session.id)?;
    let bytes = encode_session_bytes(session)?;
    session_fs::write_private_file(&path, &bytes)?;
    Ok(path)
}

/// Loads and validates a persisted session from `path`.
pub fn load_session(path: &Path) -> io::Result<PersistedSession> {
    let bytes = fs::read(path)?;
    decode_session_bytes(&bytes)
}

/// Removes the persisted session file and lock file for `id`, ignoring missing files.
pub fn delete_session(id: &str) {
    if let Ok(path) = session_path(id) {
        let _ = fs::remove_file(path);
    }
    if let Ok(path) = lock_path(id) {
        let _ = fs::remove_file(path);
    }
}

/// Lists all valid resumable (not currently active in another client)
/// persisted sessions, newest `saved_at_unix` first.
pub fn list_sessions() -> Vec<(PathBuf, PersistedSession)> {
    list_all_sessions()
        .into_iter()
        .filter(|(_, s)| !is_session_active(&s.id))
        .collect()
}

/// Lists all valid persisted session files on disk (including those currently
/// locked by a live `mosh-client`), newest `saved_at_unix` first.
pub fn list_all_sessions() -> Vec<(PathBuf, PersistedSession)> {
    let Ok(dir) = session_fs::session_dir() else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut sessions = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("session") {
            continue;
        }
        if let Ok(s) = load_session(&path) {
            sessions.push((path, s));
        }
    }
    sessions.sort_by(|a, b| {
        b.1.saved_at_unix
            .cmp(&a.1.saved_at_unix)
            .then_with(|| b.1.id.cmp(&a.1.id))
    });
    sessions
}

/// Checks whether a port string falls within an optional `PORT` or `LOW:HIGH` request.
fn port_matches_request(port: &str, port_request: Option<&str>) -> bool {
    let Some(req) = port_request else {
        return true;
    };
    let Ok(port_num) = port.parse::<u16>() else {
        return false;
    };
    match req.split_once(':') {
        Some((low, high)) => match (low.parse::<u16>(), high.parse::<u16>()) {
            (Ok(lo), Ok(hi)) => (lo..=hi).contains(&port_num),
            _ => false,
        },
        None => req.parse::<u16>().is_ok_and(|p| p == port_num),
    }
}

/// Finds the newest persisted session matching `target`, `command`, and
/// optional `port_request`.
pub fn find_matching_session(
    target: &str,
    command: &[String],
    port_request: Option<&str>,
) -> Option<(PathBuf, PersistedSession)> {
    list_sessions().into_iter().find(|(_, s)| {
        s.target == target && s.command == command && port_matches_request(&s.port, port_request)
    })
}

/// Resolves a `--resume` query against resumable (unlocked) sessions:
/// - `None`: newest persisted session overall;
/// - exact ID match, else unique ID prefix match;
/// - otherwise newest session matching `target` (and `command` if given).
pub fn find_session_by_query(
    query: Option<&str>,
    command: &[String],
) -> Result<(PathBuf, PersistedSession), String> {
    let all = list_all_sessions();
    let sessions: Vec<_> = all
        .iter()
        .filter(|(_, s)| !is_session_active(&s.id))
        .cloned()
        .collect();
    let Some(q) = query.filter(|q| !q.is_empty()) else {
        return sessions
            .into_iter()
            .next()
            .ok_or_else(|| "No persisted mosh sessions found.".to_string());
    };

    if let Some(found) = sessions.iter().find(|(_, s)| s.id == q) {
        return Ok(found.clone());
    }
    if let Some((_, active)) = all
        .iter()
        .find(|(_, s)| s.id == q && is_session_active(&s.id))
    {
        return Err(format!(
            "Session {} is currently active in another mosh-client.",
            active.id
        ));
    }

    let id_prefixes: Vec<_> = sessions
        .iter()
        .filter(|(_, s)| s.id.starts_with(q))
        .collect();
    if id_prefixes.len() == 1 {
        return Ok(id_prefixes[0].clone());
    }
    if id_prefixes.len() > 1 {
        let ids: Vec<&str> = id_prefixes.iter().map(|(_, s)| s.id.as_str()).collect();
        return Err(format!(
            "Session prefix \"{q}\" is ambiguous (matches: {}).",
            ids.join(", ")
        ));
    }

    if let Some(found) = sessions
        .iter()
        .find(|(_, s)| s.target == q && (command.is_empty() || s.command == command))
    {
        return Ok(found.clone());
    }

    Err(format!("No persisted mosh session matching \"{q}\"."))
}

/// Copies the live transport and scrollback receiver state into `session`.
/// When `reserve_window` is true (runtime SIGKILL-safe checkpoint), the saved
/// sequence number, instruction ID, client state number, and OCB block count
/// are advanced by their reservation windows so a resumed client can never
/// collide with any packets sent before `SIGKILL`.
pub fn fill_transport_fields(
    session: &mut PersistedSession,
    transport: &mut Transport<UserStream, Complete>,
    received: Option<&Rc<RefCell<ReceivedScrollback>>>,
    reserve_window: bool,
) {
    let snap = transport.snapshot(|c| SavedTerminalState {
        num: 0,
        width: c.get_fb().ds.get_width().max(1) as u32,
        height: c.get_fb().ds.get_height().max(1) as u32,
        diff: c.init_diff(),
    });
    if reserve_window {
        session.next_tx_seq = snap.next_tx_seq.saturating_add(CHECKPOINT_SEQ_WINDOW);
        session.next_instruction_id = snap
            .sender
            .next_instruction_id
            .saturating_add(CHECKPOINT_INST_ID_WINDOW);
        session.min_next_state_num = snap
            .sender
            .min_next_state_num
            .saturating_add(CHECKPOINT_STATE_NUM_WINDOW);
        session.blocks_encrypted = snap
            .blocks_encrypted
            .saturating_add(CHECKPOINT_BLOCKS_WINDOW);
    } else {
        session.next_tx_seq = snap.next_tx_seq;
        session.next_instruction_id = snap.sender.next_instruction_id;
        session.min_next_state_num = snap.sender.min_next_state_num;
        session.blocks_encrypted = snap.blocks_encrypted;
    }
    session.expected_receiver_seq = snap.expected_receiver_seq;
    session.ack_num = snap.sender.ack_num;
    session.sent_states = snap
        .sender
        .sent_states
        .into_iter()
        .map(|(num, diff)| SavedUserState { num, diff })
        .collect();
    session.current_sent_state = snap.sender.current_state;
    session.received_states = snap
        .received_states
        .into_iter()
        .map(|(num, mut st)| {
            st.num = num;
            st
        })
        .collect();

    if let Some(rc) = received {
        let r = rc.borrow();
        session.scrollback_received_next_index = r.next_index();
        session.scrollback_received_lost = r.lost();
        session.pending_scrollback = r
            .pending()
            .iter()
            .map(|(index, line)| SavedScrollbackLine {
                index: *index,
                line: line.clone(),
            })
            .collect();
    } else {
        session.scrollback_received_next_index = session.scrollback_next_line.max(1);
        session.scrollback_received_lost = session.scrollback_lost_shown;
        session.pending_scrollback.clear();
    }
}

/// Restored client transport and optional shared scrollback receiver.
pub type RestoredTransport = (
    Transport<UserStream, Complete>,
    Option<Rc<RefCell<ReceivedScrollback>>>,
);

/// Rebuilds a client `Transport<UserStream, Complete>` (and optional shared
/// `ReceivedScrollback`) from a persisted session.
pub fn restore_transport(session: &PersistedSession) -> Result<RestoredTransport, Error> {
    let snap = TransportSnapshot {
        next_tx_seq: session.next_tx_seq,
        expected_receiver_seq: session.expected_receiver_seq,
        blocks_encrypted: session.blocks_encrypted,
        sender: SenderSnapshot {
            next_instruction_id: session.next_instruction_id,
            ack_num: session.ack_num,
            sent_states: session
                .sent_states
                .iter()
                .map(|s| (s.num, s.diff.clone()))
                .collect(),
            current_state: session.current_sent_state.clone(),
            min_next_state_num: session.min_next_state_num,
        },
        received_states: session
            .received_states
            .iter()
            .map(|s| (s.num, s.clone()))
            .collect(),
    };

    let mut transport = Transport::new_client_resumed(
        &snap,
        &session.key,
        &session.ip,
        &session.port,
        |diff| {
            let mut us = UserStream::new();
            if !diff.is_empty() {
                us.apply_string(diff)?;
            }
            Ok(us)
        },
        |saved| {
            if saved.width < 1 || saved.height < 1 || saved.width > 10_000 || saved.height > 10_000
            {
                return Err(CryptoError::new(
                    "Invalid terminal dimensions in persisted session.",
                ));
            }
            let mut c = Complete::new(saved.width as usize, saved.height as usize);
            if !saved.diff.is_empty() {
                c.apply_string(&saved.diff)?;
            }
            Ok(c)
        },
    )?;

    let received = if session.scrollback_mode != 0 {
        let pending: VecDeque<(u64, Vec<u8>)> = session
            .pending_scrollback
            .iter()
            .map(|l| (l.index, l.line.clone()))
            .collect();
        let next_idx = if session.scrollback_received_next_index > 0 {
            session.scrollback_received_next_index
        } else {
            session.scrollback_next_line.max(1)
        };
        let rc = Rc::new(RefCell::new(ReceivedScrollback::from_saved(
            next_idx,
            session.scrollback_received_lost,
            pending,
        )));
        transport.for_each_received_state_mut(|c| c.attach_scrollback_receive(rc.clone()));
        Some(rc)
    } else {
        None
    };

    Ok((transport, received))
}

/// Outcome of probing a persisted session's remote `mosh-server`.
pub enum ProbeResult {
    /// Server is alive and responded; contains the refreshed session state.
    Alive(PersistedSession),
    /// Server is shutting down (remote shell already exited).
    RemoteShutdown,
    /// Server did not answer within the probe timeout.
    Timeout,
    /// User interrupted the probe (SIGINT/SIGTERM); carries updated `next_tx_seq`.
    Interrupted(PersistedSession),
    /// Fatal error setting up or restoring the transport.
    Error(String),
}

/// Probes the remote `mosh-server` over UDP using the persisted session state.
///
/// Sends empty SSP acks every `PROBE_RETRY_INTERVAL_MS` until either the
/// server responds, the server reports shutdown, `timeout_ms` elapses, or the
/// user interrupts with SIGINT/SIGTERM.
pub fn probe_and_refresh(session: &PersistedSession, timeout_ms: u64) -> ProbeResult {
    freeze_timestamp();
    let (mut transport, received) = match restore_transport(session) {
        Ok(pair) => pair,
        Err(e) => return ProbeResult::Error(e.to_string()),
    };
    transport.set_send_delay(1);

    // Push a Resize event (current terminal size, or restored size if not on a
    // tty) so the probe carries a non-empty diff. An empty ack does not trigger
    // `set_data_ack()` on mosh-server (which would wait 3 s for ACK_INTERVAL),
    // whereas a non-empty diff elicits an immediate ACK / echo-ack in ~50-100 ms.
    let (probe_w, probe_h) = match tty::window_size() {
        Ok((w, h)) if w > 0 && h > 0 => (usize::from(w), usize::from(h)),
        _ => {
            let fb = transport.get_latest_remote_state().state.get_fb();
            (
                fb.ds.get_width().max(1) as usize,
                fb.ds.get_height().max(1) as usize,
            )
        }
    };
    transport
        .get_current_state()
        .push_back_resize(Resize::new(probe_w, probe_h));

    let mut sel = Select::new();
    sel.add_signal(SIGINT);
    sel.add_signal(SIGTERM);

    let start = timestamp();
    let deadline = start.saturating_add(timeout_ms);
    let mut next_probe = start;
    let mut heard_at: Option<u64> = None;
    let initial_remote_num = transport.get_remote_state_num();

    loop {
        let now = timestamp();
        if now >= next_probe && heard_at.is_none() {
            transport.force_ack_now();
            if let Err(Error::Crypto(e)) = transport.tick() {
                if e.fatal {
                    return ProbeResult::Error(e.to_string());
                }
            }
            next_probe = now.saturating_add(PROBE_RETRY_INTERVAL_MS);
        }

        let wait_until = match heard_at {
            // Once we decrypt a valid packet, wait briefly (50 ms) to finish
            // assembling any remaining fragments of a multi-fragment reply.
            Some(t) => t.saturating_add(50).min(deadline),
            None => next_probe.min(deadline),
        };
        if now >= wait_until {
            if heard_at.is_some() {
                break;
            }
            if now >= deadline {
                return ProbeResult::Timeout;
            }
        }
        let wait_ms = i32::try_from(wait_until.saturating_sub(now)).unwrap_or(i32::MAX);

        sel.clear_fds();
        let fds = transport.fds();
        for &fd in &fds {
            sel.add_fd(fd);
        }
        let res = sel.select(wait_ms);
        freeze_timestamp();

        if sel.signal(SIGINT) || sel.signal(SIGTERM) {
            let mut updated = session.clone();
            fill_transport_fields(&mut updated, &mut transport, received.as_ref(), false);
            return ProbeResult::Interrupted(updated);
        }

        if let Err(e) = res {
            return ProbeResult::Error(format!("select: {e}"));
        }

        let mut readable = false;
        for &fd in &fds {
            if sel.read(fd) {
                readable = true;
            }
        }
        if readable {
            match transport.recv() {
                Ok(()) => {}
                Err(Error::Crypto(e)) if e.fatal => return ProbeResult::Error(e.to_string()),
                Err(_) => {}
            }
            if transport.has_heard_from_remote() {
                if transport.get_remote_state_num() == u64::MAX {
                    // Acknowledge remote shutdown cleanly so the server can exit.
                    transport.force_ack_now();
                    let _ = transport.tick();
                    return ProbeResult::RemoteShutdown;
                }
                if transport.get_remote_state_num() != initial_remote_num
                    || transport.get_sent_state_acked()
                        > session.sent_states.first().map_or(0, |s| s.num)
                {
                    // Full instruction received and applied.
                    break;
                }
                heard_at.get_or_insert_with(timestamp);
            }
        }
    }

    let mut refreshed = session.clone();
    fill_transport_fields(&mut refreshed, &mut transport, received.as_ref(), false);
    ProbeResult::Alive(refreshed)
}

/// Formats elapsed seconds since `saved_at_unix` for `mosh --sessions`.
pub fn format_age(saved_at_unix: u64, now_unix: u64) -> String {
    let secs = now_unix.saturating_sub(saved_at_unix);
    if secs < 5 {
        "just now".to_string()
    } else if secs < 60 {
        format!("{secs}s ago")
    } else if secs < 3600 {
        format!("{}m ago", secs / 60)
    } else if secs < 86_400 {
        format!("{}h ago", secs / 3600)
    } else {
        format!("{}d ago", secs / 86_400)
    }
}
