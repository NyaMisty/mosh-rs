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
// Ported from: (new; no upstream equivalent)
//
// End-to-end tests of automatic client-side session persistence on unexpected
// exits (SIGHUP, SIGTERM, closed PTY/stdin EOF), auto-resume, fallback when
// the remote server has died, --new / --resume / --sessions, scrollback
// continuity, and verifying that user-initiated (Ctrl-^ .) and remote
// disconnects do not persist. Uses `--local 127.0.0.1` so no ssh setup is
// required. UDP ports 61600-61699.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const CONNECT: Duration = Duration::from_secs(60);
const OUTPUT: Duration = Duration::from_secs(30);
const EXIT: Duration = Duration::from_secs(60);

fn bin_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let status = Command::new(env!("CARGO"))
            .args([
                "build",
                "--release",
                "-p",
                "mosh",
                "--bin",
                "mosh",
                "--bin",
                "mosh-client",
                "--bin",
                "mosh-server",
                "--bin",
                "mosh-rs",
            ])
            .current_dir(&root)
            .status()
            .expect("run cargo build");
        assert!(status.success(), "cargo build of mosh binaries failed");
        let target = std::env::var_os("CARGO_TARGET_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("target"));
        target
            .join("release")
            .canonicalize()
            .expect("target/release")
    })
    .clone()
}

fn mosh_bin() -> PathBuf {
    bin_dir().join("mosh")
}

fn mosh_rs_bin() -> PathBuf {
    bin_dir().join("mosh-rs")
}

fn mosh_client_bin() -> PathBuf {
    bin_dir().join("mosh-client")
}

fn mosh_server_bin() -> PathBuf {
    bin_dir().join("mosh-server")
}

struct SessionDir {
    path: PathBuf,
}

impl SessionDir {
    fn new(name: &str) -> SessionDir {
        let path =
            std::env::temp_dir().join(format!("mosh-rs-persist-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create session dir");
        SessionDir { path }
    }

    fn session_files(&self) -> Vec<PathBuf> {
        let Ok(rd) = std::fs::read_dir(&self.path) else {
            return Vec::new();
        };
        let mut out: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("session"))
            .collect();
        out.sort();
        out
    }

    fn wait_session_count(&self, want: usize, timeout: Duration) -> Vec<PathBuf> {
        let deadline = Instant::now() + timeout;
        loop {
            let files = self.session_files();
            if files.len() == want {
                return files;
            }
            assert!(
                Instant::now() < deadline,
                "timed out waiting for {want} session file(s) in {}; found {files:?}",
                self.path.display()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for SessionDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

struct Tmux {
    socket: PathBuf,
}

impl Tmux {
    fn start(name: &str, session_dir: &Path) -> Tmux {
        let socket = std::env::temp_dir().join(format!(
            "mosh-rs-persist-tmux-{name}-{}.sock",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&socket);
        let status = Command::new("tmux")
            .args(["-f", "/dev/null", "-S"])
            .arg(&socket)
            .args(["new-session", "-d", "-x", "80", "-y", "24"])
            .args([
                "env",
                "TERM=xterm-256color",
                "PS1=$ ",
                &format!("MOSH_SESSION_DIR={}", session_dir.display()),
                "bash",
                "--norc",
            ])
            .status()
            .expect("run tmux");
        assert!(status.success(), "tmux new-session failed");
        let t = Tmux { socket };
        t.wait_line("$", OUTPUT);
        t
    }

    fn tmux(&self, args: &[&str]) -> String {
        let out = Command::new("tmux")
            .arg("-S")
            .arg(&self.socket)
            .args(args)
            .output()
            .expect("run tmux");
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn capture(&self) -> String {
        self.tmux(&["capture-pane", "-p", "-J"])
            .lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn capture_history(&self) -> String {
        self.tmux(&["capture-pane", "-p", "-J", "-S", "-500"])
            .lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn type_line(&self, text: &str) {
        self.tmux(&["send-keys", "-l", text]);
        self.tmux(&["send-keys", "Enter"]);
    }

    fn wait_until(&self, what: &str, timeout: Duration, pred: impl Fn(&str) -> bool) -> String {
        let deadline = Instant::now() + timeout;
        loop {
            let screen = self.capture();
            if pred(&screen) {
                return screen;
            }
            assert!(
                Instant::now() < deadline,
                "timed out waiting for {what}; screen:\n{screen}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn wait_line(&self, line: &str, timeout: Duration) -> String {
        self.wait_until(&format!("line {line:?}"), timeout, |s| {
            s.lines().any(|l| l == line)
        })
    }

    fn wait_for(&self, needle: &str, timeout: Duration) -> String {
        self.wait_until(&format!("{needle:?}"), timeout, |s| s.contains(needle))
    }

    fn wait_exit(&self, timeout: Duration) -> String {
        self.wait_until("MOSH_EXIT=<status>", timeout, |s| {
            s.lines().any(|l| {
                l.strip_prefix("MOSH_EXIT=")
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            })
        })
    }

    fn wait_exit_tag(&self, tag: &str, timeout: Duration) -> String {
        let prefix = format!("{tag}=");
        self.wait_until(&format!("{tag}=<status>"), timeout, |s| {
            s.lines().any(|l| {
                l.strip_prefix(&prefix)
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            })
        })
    }

    fn pane_pid(&self) -> u32 {
        self.tmux(&["display-message", "-p", "#{pane_pid}"])
            .trim()
            .parse()
            .expect("pane_pid")
    }
}

impl Drop for Tmux {
    fn drop(&mut self) {
        let _ = Command::new("tmux")
            .arg("-S")
            .arg(&self.socket)
            .arg("kill-server")
            .status();
        let _ = std::fs::remove_file(&self.socket);
    }
}

/// Finds the `mosh-client` or self-contained `mosh-rs` process running as a
/// child of `parent_pid`.
fn find_client_pid(parent_pid: u32) -> u32 {
    let deadline = Instant::now() + OUTPUT;
    loop {
        let out = Command::new("pgrep")
            .args(["-P", &parent_pid.to_string(), "-f", "mosh-(client|rs)"])
            .output()
            .expect("run pgrep");
        if let Some(pid) = String::from_utf8_lossy(&out.stdout)
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<u32>().ok())
        {
            return pid;
        }
        assert!(
            Instant::now() < deadline,
            "timed out finding mosh-client child of pid {parent_pid}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn send_signal(pid: u32, sig: &str) {
    let status = Command::new("kill")
        .args([sig, &pid.to_string()])
        .status()
        .expect("run kill");
    assert!(status.success(), "kill {sig} {pid} failed");
}

fn kill_server(port: u16) {
    mosh_tests::udp::kill_listener(port);
}

fn local_mosh_cmd(server: &str, port: u16, extra: &str, remote: &str) -> String {
    format!(
        "{} --local --client={} --server={server} -p {port} {extra} 127.0.0.1 -- {remote}; echo MOSH_EXIT=$?",
        mosh_bin().display(),
        mosh_client_bin().display(),
    )
}

fn available_servers() -> Vec<(&'static str, String)> {
    let mut servers = vec![("rust", mosh_server_bin().display().to_string())];
    if Path::new("/usr/bin/mosh-server").is_file() {
        servers.push(("upstream-cpp", "/usr/bin/mosh-server".to_string()));
    }
    servers
}

#[test]
fn unexpected_signal_persists_and_auto_resumes_against_both_servers() {
    for (idx, (name, server)) in available_servers().into_iter().enumerate() {
        let port = 61600 + idx as u16;
        kill_server(port);
        let sdir = SessionDir::new(&format!("sig-{name}"));
        let tmux = Tmux::start(&format!("sig-{name}"), &sdir.path);
        let shell_pid = tmux.pane_pid();

        let cmd = local_mosh_cmd(&server, port, "", "env PS1='R$ ' bash --norc");
        tmux.type_line(&cmd);
        tmux.wait_line("R$", CONNECT);
        tmux.type_line("MY_PERSIST_VAR=alive_42; echo BEFORE_HUP_MARKER");
        tmux.wait_line("BEFORE_HUP_MARKER", OUTPUT);

        // 1. Unexpected exit via SIGHUP: must NOT shut down mosh-server and must persist.
        let client_pid = find_client_pid(shell_pid);
        send_signal(client_pid, "-HUP");
        let after_hup = tmux.wait_exit(EXIT);
        assert!(
            after_hup.contains("saved (SIGHUP)"),
            "[{name}] expected SIGHUP save notice:\n{after_hup}"
        );
        let files = sdir.wait_session_count(1, OUTPUT);
        let mode = std::fs::metadata(&files[0])
            .expect("session metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "[{name}] session file must be 0600");

        // Verify `mosh --sessions` lists the persisted session.
        let list_out = Command::new(mosh_bin())
            .arg("--sessions")
            .env("MOSH_SESSION_DIR", &sdir.path)
            .output()
            .expect("run mosh --sessions");
        assert!(list_out.status.success());
        let list_str = String::from_utf8_lossy(&list_out.stdout);
        assert!(
            list_str.contains("127.0.0.1") && list_str.contains("SIGHUP"),
            "[{name}] --sessions output missing entry:\n{list_str}"
        );

        // 2. Auto-resume by running the exact same mosh command again!
        tmux.type_line(&cmd);
        tmux.wait_line("BEFORE_HUP_MARKER", CONNECT);
        tmux.type_line("echo VAR_IS_$MY_PERSIST_VAR");
        tmux.wait_line("VAR_IS_alive_42", OUTPUT);

        // 3. Second unexpected exit via SIGTERM, then explicit `mosh --resume <id>`.
        let client_pid2 = find_client_pid(shell_pid);
        send_signal(client_pid2, "-TERM");
        let after_term = tmux.wait_for("saved (SIGTERM)", EXIT);
        assert!(
            after_term.contains("saved (SIGTERM)"),
            "[{name}] expected SIGTERM save notice:\n{after_term}"
        );
        let files2 = sdir.wait_session_count(1, OUTPUT);
        let session_id = files2[0]
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("session id")
            .to_string();

        tmux.type_line(&format!(
            "{} --client={} --resume={session_id}; echo FINAL_EXIT=$?",
            mosh_bin().display(),
            mosh_client_bin().display(),
        ));
        tmux.wait_line("VAR_IS_alive_42", CONNECT);
        tmux.type_line("echo SECOND_RESUME_$MY_PERSIST_VAR");
        tmux.wait_line("SECOND_RESUME_alive_42", OUTPUT);

        // 4. Remote disconnect (`exit`): must clean up session file and NOT persist.
        tmux.type_line("exit");
        let done = tmux.wait_exit_tag("FINAL_EXIT", EXIT);
        assert!(
            done.contains("FINAL_EXIT=0"),
            "[{name}] expected clean exit 0:\n{done}"
        );
        sdir.wait_session_count(0, OUTPUT);
        kill_server(port);
    }
}

#[test]
fn user_disconnect_and_remote_disconnect_do_not_persist() {
    let server = mosh_server_bin().display().to_string();

    // Case A: User-initiated disconnect (Ctrl-^ .)
    {
        let port = 61610;
        kill_server(port);
        let sdir = SessionDir::new("user-quit");
        let tmux = Tmux::start("user-quit", &sdir.path);
        tmux.type_line(&local_mosh_cmd(
            &server,
            port,
            "",
            "env PS1='R$ ' bash --norc",
        ));
        tmux.wait_line("R$", CONNECT);
        tmux.type_line("echo READY_TO_QUIT");
        tmux.wait_line("READY_TO_QUIT", OUTPUT);

        tmux.tmux(&["send-keys", "C-^"]);
        tmux.wait_for("Commands:", OUTPUT);
        tmux.tmux(&["send-keys", "."]);
        let done = tmux.wait_exit(EXIT);
        assert!(
            done.contains("MOSH_EXIT=0"),
            "expected clean exit on Ctrl-^ .:\n{done}"
        );
        assert!(
            sdir.session_files().is_empty(),
            "Ctrl-^ . must NOT persist session, found {:?}",
            sdir.session_files()
        );
        kill_server(port);
    }

    // Case B: Remote disconnect (`exit`)
    {
        let port = 61611;
        kill_server(port);
        let sdir = SessionDir::new("remote-exit");
        let tmux = Tmux::start("remote-exit", &sdir.path);
        tmux.type_line(&local_mosh_cmd(
            &server,
            port,
            "",
            "env PS1='R$ ' bash --norc",
        ));
        tmux.wait_line("R$", CONNECT);
        tmux.type_line("exit");
        let done = tmux.wait_exit(EXIT);
        assert!(
            done.contains("MOSH_EXIT=0"),
            "expected clean exit on remote exit:\n{done}"
        );
        assert!(
            sdir.session_files().is_empty(),
            "remote exit must NOT persist session, found {:?}",
            sdir.session_files()
        );
        kill_server(port);
    }
}

#[test]
fn dead_server_auto_resume_falls_back_to_new_session() {
    let server = mosh_server_bin().display().to_string();
    let port = 61620;
    kill_server(port);
    let sdir = SessionDir::new("dead-fallback");
    let tmux = Tmux::start("dead-fallback", &sdir.path);
    let shell_pid = tmux.pane_pid();

    let cmd = format!(
        "MOSH_RESUME_TIMEOUT_MS=800 {}",
        local_mosh_cmd(&server, port, "", "env PS1='R$ ' bash --norc")
    );
    tmux.type_line(&cmd);
    tmux.wait_line("R$", CONNECT);
    tmux.type_line("SESSION_GEN=first; echo FIRST_UP");
    tmux.wait_line("FIRST_UP", OUTPUT);

    let client_pid = find_client_pid(shell_pid);
    send_signal(client_pid, "-TERM");
    tmux.wait_exit(EXIT);
    sdir.wait_session_count(1, OUTPUT);

    // Kill the remote server so auto-resume must time out and fall back.
    kill_server(port);

    let cmd2 = format!(
        "MOSH_RESUME_TIMEOUT_MS=800 {} --local --client={} --server={server} -p {port} 127.0.0.1 -- env PS1='R$ ' bash --norc; echo FALLBACK_EXIT=$?",
        mosh_bin().display(),
        mosh_client_bin().display(),
    );
    tmux.type_line(&cmd2);
    tmux.wait_line("R$", CONNECT);
    tmux.type_line("echo GEN_IS_${SESSION_GEN:-second}");
    tmux.wait_line("GEN_IS_second", OUTPUT);

    tmux.type_line("exit");
    let done = tmux.wait_exit_tag("FALLBACK_EXIT", EXIT);
    assert!(
        done.contains("FALLBACK_EXIT=0"),
        "fallback exit failed:\n{done}"
    );
    assert!(
        done.contains("did not respond; starting a new session."),
        "expected fallback notice:\n{done}"
    );
    sdir.wait_session_count(0, OUTPUT);
    kill_server(port);
}

#[test]
fn force_new_ignores_persisted_session_and_resume_restores_it() {
    let server = mosh_server_bin().display().to_string();
    let port1 = 61630;
    let port2 = 61631;
    kill_server(port1);
    kill_server(port2);
    let sdir = SessionDir::new("force-new");
    let tmux = Tmux::start("force-new", &sdir.path);
    let shell_pid = tmux.pane_pid();

    tmux.type_line(&local_mosh_cmd(
        &server,
        port1,
        "",
        "env PS1='R$ ' bash --norc",
    ));
    tmux.wait_line("R$", CONNECT);
    tmux.type_line("WHICH=session_one; echo S1_READY");
    tmux.wait_line("S1_READY", OUTPUT);

    let client_pid = find_client_pid(shell_pid);
    send_signal(client_pid, "-TERM");
    tmux.wait_exit(EXIT);
    sdir.wait_session_count(1, OUTPUT);

    // Start a fresh session with --new; session 1 must stay persisted.
    tmux.type_line(&local_mosh_cmd(
        &server,
        port2,
        "--new",
        "env PS1='R$ ' bash --norc",
    ));
    tmux.wait_line("R$", CONNECT);
    tmux.type_line("echo WHICH_IS_${WHICH:-fresh}");
    tmux.wait_line("WHICH_IS_fresh", OUTPUT);
    tmux.type_line("exit");
    tmux.wait_exit(EXIT);
    sdir.wait_session_count(1, OUTPUT);

    // Resume session 1 via bare `mosh --resume` (latest session).
    tmux.type_line(&format!(
        "{} --client={} --resume; echo RESUME_EXIT=$?",
        mosh_bin().display(),
        mosh_client_bin().display(),
    ));
    tmux.wait_line("S1_READY", CONNECT);
    tmux.type_line("echo BACK_IN_$WHICH");
    tmux.wait_line("BACK_IN_session_one", OUTPUT);
    tmux.type_line("exit");
    let done = tmux.wait_exit_tag("RESUME_EXIT", EXIT);
    assert!(
        done.contains("RESUME_EXIT=0"),
        "resume exit failed:\n{done}"
    );
    sdir.wait_session_count(0, OUTPUT);
    kill_server(port1);
    kill_server(port2);
}

#[test]
fn closed_terminal_pane_persists_and_resumes_in_new_terminal() {
    let server = mosh_server_bin().display().to_string();
    let port = 61640;
    kill_server(port);
    let sdir = SessionDir::new("close-pty");

    let cmd = local_mosh_cmd(&server, port, "", "env PS1='R$ ' bash --norc");
    {
        let tmux1 = Tmux::start("close-pty-1", &sdir.path);
        tmux1.type_line(&cmd);
        tmux1.wait_line("R$", CONNECT);
        tmux1.type_line("CLOSED_TERM_TOKEN=survived_close; echo BEFORE_CLOSE");
        tmux1.wait_line("BEFORE_CLOSE", OUTPUT);
        // Dropping `tmux1` kills its tmux server, closing the PTY (SIGHUP / EOF).
    }

    // Wait for mosh-client to detect the closed PTY and persist the session.
    sdir.wait_session_count(1, OUTPUT);

    // Open a completely new terminal and auto-resume!
    let tmux2 = Tmux::start("close-pty-2", &sdir.path);
    tmux2.type_line(&cmd);
    tmux2.wait_line("BEFORE_CLOSE", CONNECT);
    tmux2.type_line("echo TOKEN=$CLOSED_TERM_TOKEN");
    tmux2.wait_line("TOKEN=survived_close", OUTPUT);
    tmux2.type_line("exit");
    let done = tmux2.wait_exit(EXIT);
    assert!(
        done.contains("MOSH_EXIT=0"),
        "exit after resume failed:\n{done}"
    );
    sdir.wait_session_count(0, OUTPUT);
    kill_server(port);
}

#[test]
fn scrollback_session_persists_and_resumes_cleanly() {
    let server = mosh_server_bin().display().to_string();
    let port = 61650;
    kill_server(port);
    let sdir = SessionDir::new("scrollback");
    let tmux = Tmux::start("scrollback", &sdir.path);
    let shell_pid = tmux.pane_pid();

    let cmd = local_mosh_cmd(&server, port, "--scrollback", "env PS1='R$ ' bash --norc");
    tmux.type_line(&cmd);
    tmux.wait_line("R$", CONNECT);
    tmux.type_line("seq 1 40; echo SB_PART1_DONE");
    tmux.wait_line("SB_PART1_DONE", OUTPUT);

    let client_pid = find_client_pid(shell_pid);
    send_signal(client_pid, "-TERM");
    tmux.wait_exit(EXIT);
    sdir.wait_session_count(1, OUTPUT);

    let cmd2 = format!(
        "{} --local --client={} --server={server} -p {port} --scrollback 127.0.0.1 -- env PS1='R$ ' bash --norc; echo SB_EXIT=$?",
        mosh_bin().display(),
        mosh_client_bin().display(),
    );
    tmux.type_line(&cmd2);
    tmux.wait_line("SB_PART1_DONE", CONNECT);
    tmux.type_line("seq 41 75; echo SB_PART2_DONE");
    tmux.wait_line("SB_PART2_DONE", OUTPUT);

    let history = tmux.capture_history();
    assert!(
        !history.contains("lines of history were dropped"),
        "unexpected dropped history notice after scrollback resume:\n{history}"
    );
    assert!(
        history.lines().any(|l| l == "41") && history.lines().any(|l| l == "75"),
        "missing post-resume scrollback lines:\n{history}"
    );

    tmux.type_line("exit");
    let done = tmux.wait_exit_tag("SB_EXIT", EXIT);
    assert!(
        done.contains("SB_EXIT=0"),
        "scrollback exit failed:\n{done}"
    );
    sdir.wait_session_count(0, OUTPUT);
    kill_server(port);
}

#[test]
fn command_codec_and_corrupt_session_rejection() {
    use mosh::session::{decode_command, decode_session_bytes, encode_command};

    let args = vec![
        "sh".to_string(),
        "-c".to_string(),
        "echo 'hello:world'; printf \"a b\\nc\"".to_string(),
        "中文参数".to_string(),
        String::new(),
    ];
    assert_eq!(decode_command(&encode_command(&args)), args);
    assert!(decode_command("").is_empty());

    assert!(decode_session_bytes(b"").is_err());
    assert!(decode_session_bytes(b"NOPE1234").is_err());
    assert!(decode_session_bytes(b"MSHSnot-valid-zlib").is_err());
}

#[test]
fn sigkill_persists_and_auto_resumes_against_both_servers() {
    for (idx, (name, server)) in available_servers().into_iter().enumerate() {
        let port = 61660 + idx as u16;
        kill_server(port);
        let sdir = SessionDir::new(&format!("sigkill-{name}"));
        let cmd = local_mosh_cmd(&server, port, "", "env PS1='R$ ' bash --norc");

        {
            let tmux1 = Tmux::start(&format!("sigkill1-{name}"), &sdir.path);
            let shell_pid = tmux1.pane_pid();
            tmux1.type_line(&cmd);
            tmux1.wait_line("R$", CONNECT);
            tmux1.type_line("KILL9_VAR=survived_sigkill_1; seq 1 80; echo KILL9_READY");
            tmux1.wait_line("KILL9_READY", OUTPUT);

            // Hard-kill mosh-client with SIGKILL (no signal handler or Drop runs!).
            let client_pid = find_client_pid(shell_pid);
            send_signal(client_pid, "-KILL");
            // Wait briefly for the kernel to reap the process and release flock.
            std::thread::sleep(Duration::from_millis(200));
        }

        // Session must be unlocked and listed as crash/SIGKILL.
        let files = sdir.wait_session_count(1, OUTPUT);
        let mode = std::fs::metadata(&files[0])
            .expect("session metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "[{name}] checkpoint file must be 0600");

        let list_out = Command::new(mosh_bin())
            .arg("--sessions")
            .env("MOSH_SESSION_DIR", &sdir.path)
            .output()
            .expect("run mosh --sessions");
        assert!(list_out.status.success());
        let list_str = String::from_utf8_lossy(&list_out.stdout);
        assert!(
            list_str.contains("127.0.0.1") && list_str.contains("crash/SIGKILL"),
            "[{name}] --sessions missing SIGKILL checkpoint:\n{list_str}"
        );

        // Auto-resume in a brand-new terminal, then SIGKILL a second time!
        {
            let tmux2 = Tmux::start(&format!("sigkill2-{name}"), &sdir.path);
            let shell_pid2 = tmux2.pane_pid();
            tmux2.type_line(&cmd);
            tmux2.wait_line("KILL9_READY", CONNECT);
            tmux2.type_line("echo FIRST_K9_$KILL9_VAR");
            tmux2.wait_line("FIRST_K9_survived_sigkill_1", OUTPUT);

            let client_pid2 = find_client_pid(shell_pid2);
            send_signal(client_pid2, "-KILL");
            std::thread::sleep(Duration::from_millis(200));
        }

        // Resume after the second SIGKILL via explicit `mosh --resume`.
        let tmux3 = Tmux::start(&format!("sigkill3-{name}"), &sdir.path);
        tmux3.type_line(&format!(
            "{} --client={} --resume; echo FINAL_K9_EXIT=$?",
            mosh_bin().display(),
            mosh_client_bin().display(),
        ));
        tmux3.wait_line("FIRST_K9_survived_sigkill_1", CONNECT);
        tmux3.type_line("echo SECOND_K9_$KILL9_VAR");
        tmux3.wait_line("SECOND_K9_survived_sigkill_1", OUTPUT);

        tmux3.type_line("exit");
        let done = tmux3.wait_exit_tag("FINAL_K9_EXIT", EXIT);
        assert!(
            done.contains("FINAL_K9_EXIT=0"),
            "[{name}] expected clean exit after SIGKILL resumes:\n{done}"
        );
        sdir.wait_session_count(0, OUTPUT);
        kill_server(port);
    }
}

#[test]
fn active_session_lock_prevents_hijack_from_second_terminal() {
    let server = mosh_server_bin().display().to_string();
    let port1 = 61670;
    let port2 = 61671;
    kill_server(port1);
    kill_server(port2);
    let sdir = SessionDir::new("active-lock");

    let tmux1 = Tmux::start("lock1", &sdir.path);
    tmux1.type_line(&local_mosh_cmd(
        &server,
        port1,
        "",
        "env PS1='R$ ' bash --norc",
    ));
    tmux1.wait_line("R$", CONNECT);
    tmux1.type_line("WHICH=live_one; echo LIVE_ONE_UP");
    tmux1.wait_line("LIVE_ONE_UP", OUTPUT);

    // Wait until the runtime checkpoint file exists on disk.
    let files = sdir.wait_session_count(1, OUTPUT);
    let active_id = files[0]
        .file_stem()
        .and_then(|s| s.to_str())
        .expect("session id")
        .to_string();

    // Active locked session must NOT appear as a resumable session in --sessions.
    let list_out = Command::new(mosh_bin())
        .arg("--sessions")
        .env("MOSH_SESSION_DIR", &sdir.path)
        .output()
        .expect("run mosh --sessions");
    assert!(list_out.status.success());
    let list_str = String::from_utf8_lossy(&list_out.stdout);
    assert!(
        list_str.contains("No persisted mosh sessions"),
        "active session should not be listed as resumable:\n{list_str}"
    );

    // Explicit `mosh --resume <active_id>` must refuse to hijack the active session.
    let resume_out = Command::new(mosh_bin())
        .args(["--resume", &active_id])
        .env("MOSH_SESSION_DIR", &sdir.path)
        .output()
        .expect("run mosh --resume active");
    assert!(!resume_out.status.success());
    let resume_err = String::from_utf8_lossy(&resume_out.stderr);
    assert!(
        resume_err.contains("currently active"),
        "expected active-session refusal:\n{resume_err}"
    );

    // Starting a second session to the same target must open a fresh session,
    // without disturbing session 1.
    let tmux2 = Tmux::start("lock2", &sdir.path);
    tmux2.type_line(&local_mosh_cmd(
        &server,
        port2,
        "",
        "env PS1='R$ ' bash --norc",
    ));
    tmux2.wait_line("R$", CONNECT);
    tmux2.type_line("echo SECOND_IS_${WHICH:-fresh_two}");
    tmux2.wait_line("SECOND_IS_fresh_two", OUTPUT);

    // Session 1 must still be alive and responsive!
    tmux1.type_line("echo STILL_$WHICH");
    tmux1.wait_line("STILL_live_one", OUTPUT);

    tmux1.type_line("exit");
    tmux1.wait_exit(EXIT);
    tmux2.type_line("exit");
    tmux2.wait_exit(EXIT);
    sdir.wait_session_count(0, OUTPUT);
    kill_server(port1);
    kill_server(port2);
}

#[test]
fn sigkill_mid_scrollback_resumes_cleanly() {
    let server = mosh_server_bin().display().to_string();
    let port = 61680;
    kill_server(port);
    let sdir = SessionDir::new("sigkill-sb");
    let cmd = local_mosh_cmd(&server, port, "--scrollback", "env PS1='R$ ' bash --norc");

    {
        let tmux1 = Tmux::start("sigkill-sb-1", &sdir.path);
        let shell_pid = tmux1.pane_pid();
        tmux1.type_line(&cmd);
        tmux1.wait_line("R$", CONNECT);
        tmux1.type_line("seq 1 50; echo SB_K9_PART1");
        tmux1.wait_line("SB_K9_PART1", OUTPUT);

        let client_pid = find_client_pid(shell_pid);
        send_signal(client_pid, "-KILL");
        std::thread::sleep(Duration::from_millis(200));
    }

    sdir.wait_session_count(1, OUTPUT);

    let tmux2 = Tmux::start("sigkill-sb-2", &sdir.path);
    tmux2.type_line(&format!(
        "{} --local --client={} --server={server} -p {port} --scrollback 127.0.0.1 -- env PS1='R$ ' bash --norc; echo SB_K9_EXIT=$?",
        mosh_bin().display(),
        mosh_client_bin().display(),
    ));
    tmux2.wait_line("SB_K9_PART1", CONNECT);
    tmux2.type_line("seq 51 85; echo SB_K9_PART2");
    tmux2.wait_line("SB_K9_PART2", OUTPUT);

    let history = tmux2.capture_history();
    assert!(
        !history.contains("lines of history were dropped"),
        "unexpected dropped history notice after SIGKILL scrollback resume:\n{history}"
    );
    assert!(
        history.lines().any(|l| l == "51") && history.lines().any(|l| l == "85"),
        "missing post-SIGKILL scrollback lines:\n{history}"
    );

    tmux2.type_line("exit");
    let done = tmux2.wait_exit_tag("SB_K9_EXIT", EXIT);
    assert!(done.contains("SB_K9_EXIT=0"), "exit failed:\n{done}");
    sdir.wait_session_count(0, OUTPUT);
    kill_server(port);
}

#[test]
fn standalone_mosh_rs_works_without_mosh_client_and_survives_sigkill() {
    let server = mosh_server_bin().display().to_string();
    let port = 61690;
    kill_server(port);
    let sdir = SessionDir::new("standalone-mosh-rs");

    // Copy ONLY `mosh-rs` into an isolated directory, and put a poisoned
    // `mosh-client` earlier on PATH so any attempt to exec an external
    // `mosh-client` fails immediately.
    let solo_dir = sdir.path.join("solo-bin");
    let poison_dir = sdir.path.join("poison-bin");
    std::fs::create_dir_all(&solo_dir).expect("create solo_dir");
    std::fs::create_dir_all(&poison_dir).expect("create poison_dir");

    let solo_bin = solo_dir.join("mosh-rs");
    std::fs::copy(mosh_rs_bin(), &solo_bin).expect("copy mosh-rs");
    std::fs::set_permissions(&solo_bin, std::fs::Permissions::from_mode(0o755))
        .expect("chmod mosh-rs");

    let poison_client = poison_dir.join("mosh-client");
    std::fs::write(
        &poison_client,
        "#!/bin/sh\necho POISON_MOSH_CLIENT_CALLED >&2\nexit 99\n",
    )
    .expect("write poison mosh-client");
    std::fs::set_permissions(&poison_client, std::fs::Permissions::from_mode(0o755))
        .expect("chmod poison mosh-client");

    let cmd = format!(
        "PATH={}:$PATH {} --local --server={server} -p {port} 127.0.0.1 -- env PS1='R$ ' bash --norc; echo SOLO_EXIT=$?",
        poison_dir.display(),
        solo_bin.display(),
    );

    {
        let tmux1 = Tmux::start("solo-1", &sdir.path);
        let shell_pid = tmux1.pane_pid();
        tmux1.type_line(&cmd);
        tmux1.wait_line("R$", CONNECT);
        tmux1.type_line("SOLO_TAG=self_contained_ok; echo SOLO_UP");
        tmux1.wait_line("SOLO_UP", OUTPUT);

        let client_pid = find_client_pid(shell_pid);
        send_signal(client_pid, "-KILL");
        std::thread::sleep(Duration::from_millis(200));
    }

    sdir.wait_session_count(1, OUTPUT);

    let tmux2 = Tmux::start("solo-2", &sdir.path);
    tmux2.type_line(&cmd);
    tmux2.wait_line("SOLO_UP", CONNECT);
    tmux2.type_line("echo SOLO_CHECK=$SOLO_TAG");
    tmux2.wait_line("SOLO_CHECK=self_contained_ok", OUTPUT);

    tmux2.type_line("exit");
    let done = tmux2.wait_exit_tag("SOLO_EXIT", EXIT);
    assert!(done.contains("SOLO_EXIT=0"), "solo exit failed:\n{done}");
    assert!(
        !done.contains("POISON_MOSH_CLIENT_CALLED"),
        "mosh-rs must not invoke external mosh-client:\n{done}"
    );
    sdir.wait_session_count(0, OUTPUT);
    kill_server(port);
}
