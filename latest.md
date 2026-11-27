result: failure
commit: 19ba189c2f695ead68e7879366efd0d4ba2d3025
branch: main
pr: none
subject: Allow manual dispatch on CI workflow
run: https://github.com/NyaMisty/mosh-rs/actions/runs/46039751383
fmt: success
clippy: failure
test: failure

## log-clippy: failures
```
error: this `if` guard returns a bool literal and is followed by another
  --> crates/network/src/crypto/base64.rs:82:5
   |
82 | /     if b64[22] != b'=' || b64[23] != b'=' {
83 | |         return false;
--
error: the loop variable `i` is only used to index `self.fragments`
   --> crates/network/src/transport/transportfragment.rs:229:18
    |
229 |         for i in 0..self.fragments_total as usize {
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
--
error: could not compile `mosh-network` (lib) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `mosh-network` (lib test) due to 2 previous errors
```

## log-clippy (last 80 lines)
```
  Downloaded libc v0.2.190
  Downloaded nix v0.31.3
  Downloaded unicode-ident v1.0.27
   Compiling libc v0.2.190
    Checking cfg-if v1.0.5
   Compiling getrandom v0.4.3
    Checking rand_core v0.10.1
   Compiling autocfg v1.5.1
   Compiling cfg_aliases v0.2.2
   Compiling nix v0.31.3
   Compiling memoffset v0.9.1
    Checking cpufeatures v0.3.1
    Checking bitflags v2.13.2
    Checking chacha20 v0.10.2
    Checking typenum v1.20.1
   Compiling proc-macro2 v1.0.107
   Compiling quote v1.0.47
   Compiling unicode-ident v1.0.27
   Compiling anyhow v1.0.104
   Compiling either v1.19.0
   Compiling itertools v0.14.0
    Checking hybrid-array v0.4.15
   Compiling syn v2.0.119
    Checking inout v0.2.2
    Checking cmov v0.5.4
    Checking ctutils v0.4.3
    Checking rand v0.10.3
    Checking crypto-common v0.2.2
    Checking dbl v0.5.0
    Checking zlib-rs v0.6.8
    Checking cipher v0.5.2
    Checking aead v0.6.1
    Checking cpubits v0.1.1
    Checking zeroize v1.9.1
    Checking bytes v1.12.1
    Checking aes v0.9.3
    Checking flate2 v1.1.10
    Checking ocb3 v0.2.0
    Checking mosh-terminal v0.1.5 (/home/runner/work/mosh-rs/mosh-rs/crates/terminal)
   Compiling prost-derive v0.14.4
    Checking mosh-platform v0.1.5 (/home/runner/work/mosh-rs/mosh-rs/crates/platform)
    Checking mosh-tools v0.1.5 (/home/runner/work/mosh-rs/mosh-rs/tools)
    Checking prost v0.14.4
    Checking mosh-network v0.1.5 (/home/runner/work/mosh-rs/mosh-rs/crates/network)
error: this `if` guard returns a bool literal and is followed by another
  --> crates/network/src/crypto/base64.rs:82:5
   |
82 | /     if b64[22] != b'=' || b64[23] != b'=' {
83 | |         return false;
84 | |     }
85 | |     true
   | |________^ help: you can reduce it to: `!(b64[22] != b'=' || b64[23] != b'=')`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#needless_bool
   = note: `-D clippy::needless-bool` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(clippy::needless_bool)]`

error: the loop variable `i` is only used to index `self.fragments`
   --> crates/network/src/transport/transportfragment.rs:229:18
    |
229 |         for i in 0..self.fragments_total as usize {
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
note: for this index operation
   --> crates/network/src/transport/transportfragment.rs:231:40
    |
231 |             encoded.extend_from_slice(&self.fragments[i].contents);
    |                                        ^^^^^^^^^^^^^^^^^
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#needless_range_loop
    = note: `-D clippy::needless-range-loop` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::needless_range_loop)]`
help: consider using an iterator
    |
229 -         for i in 0..self.fragments_total as usize {
229 +         for <item> in self.fragments.iter().take(self.fragments_total as usize) {
    |

error: could not compile `mosh-network` (lib) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `mosh-network` (lib test) due to 2 previous errors
```

## log-fmt: failures
```
```

## log-fmt (last 80 lines)
```
```

## log-test-client-ubuntu-24.04-arm: failures
```
test dead_server_auto_resume_falls_back_to_new_session ... FAILED
test sigkill_mid_scrollback_resumes_cleanly ... ok
test user_disconnect_and_remote_disconnect_do_not_persist ... ok
test unexpected_signal_persists_and_auto_resumes_against_both_servers ... ok
test sigkill_persists_and_auto_resumes_against_both_servers ... ok
--
thread 'dead_server_auto_resume_falls_back_to_new_session' (11071) panicked at tests/tests/session_persistence.rs:505:5:
expected fallback notice:
$ MOSH_RESUME_TIMEOUT_MS=800 /home/runner/work/mosh-rs/mosh-rs/target/release/mo
sh --local --client=/home/runner/work/mosh-rs/mosh-rs/target/release/mosh-client
 --server=/home/runner/work/mosh-rs/mosh-rs/target/release/mosh-server -p 61620
--
test result: FAILED. 9 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.25s

error: test failed, to rerun pass `-p mosh-tests --test session_persistence`

shard client: FAILED: cargo test --release -p mosh-tests --test session_persistence
```

## log-test-client-ubuntu-24.04-arm (last 80 lines)
```
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-terminal` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
  --> crates/mosh/Cargo.toml:11:1
   |
10 | repository.workspace = true
   | ----------
11 | homepage.workspace = true
   | ^^^^^^^^
   |
   = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/platform/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-platform` (manifest) generated 1 warning
    Finished `release` profile [optimized] target(s) in 0.02s
test closed_terminal_pane_persists_and_resumes_in_new_terminal ... ok
test active_session_lock_prevents_hijack_from_second_terminal ... ok
test force_new_ignores_persisted_session_and_resume_restores_it ... ok
test scrollback_session_persists_and_resumes_cleanly ... ok
test dead_server_auto_resume_falls_back_to_new_session ... FAILED
test sigkill_mid_scrollback_resumes_cleanly ... ok
test user_disconnect_and_remote_disconnect_do_not_persist ... ok
test unexpected_signal_persists_and_auto_resumes_against_both_servers ... ok
test sigkill_persists_and_auto_resumes_against_both_servers ... ok

failures:

---- dead_server_auto_resume_falls_back_to_new_session stdout ----

thread 'dead_server_auto_resume_falls_back_to_new_session' (11071) panicked at tests/tests/session_persistence.rs:505:5:
expected fallback notice:
$ MOSH_RESUME_TIMEOUT_MS=800 /home/runner/work/mosh-rs/mosh-rs/target/release/mo
sh --local --client=/home/runner/work/mosh-rs/mosh-rs/target/release/mosh-client
 --server=/home/runner/work/mosh-rs/mosh-rs/target/release/mosh-server -p 61620
 127.0.0.1 -- env PS1='R$ ' bash --norc; echo MOSH_EXIT=$?



[mosh: session 57459a87 saved (SIGTERM). Resume with `mosh 127.0.0.1` or `mosh -
-resume 57459a87`.]
[mosh is exiting.]
MOSH_EXIT=1
$ MOSH_RESUME_TIMEOUT_MS=800 /home/runner/work/mosh-rs/mosh-rs/target/release/mo
sh --local --client=/home/runner/work/mosh-rs/mosh-rs/target/release/mosh-client
 --server=/home/runner/work/mosh-rs/mosh-rs/target/release/mosh-server -p 61620
127.0.0.1 -- env PS1='R$ ' bash --norc; echo FALLBACK_EXIT=$?
/home/runner/work/mosh-rs/mosh-rs/target/release/mosh: Found saved session 57459
a87 for 127.0.0.1 (127.0.0.1:61620), reconnecting...
/home/runner/work/mosh-rs/mosh-rs/target/release/mosh: Saved session 57459a87 di
d not respond; starting a new session.


[mosh is exiting.]
FALLBACK_EXIT=0
$

note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    dead_server_auto_resume_falls_back_to_new_session

test result: FAILED. 9 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.25s

error: test failed, to rerun pass `-p mosh-tests --test session_persistence`

shard client: FAILED: cargo test --release -p mosh-tests --test session_persistence
```

## log-test-client-ubuntu-24.04: failures
```
test dead_server_auto_resume_falls_back_to_new_session ... FAILED
test sigkill_mid_scrollback_resumes_cleanly ... ok
test user_disconnect_and_remote_disconnect_do_not_persist ... ok
test unexpected_signal_persists_and_auto_resumes_against_both_servers ... ok
test sigkill_persists_and_auto_resumes_against_both_servers ... ok
--
thread 'dead_server_auto_resume_falls_back_to_new_session' (11402) panicked at tests/tests/session_persistence.rs:505:5:
expected fallback notice:
$ MOSH_RESUME_TIMEOUT_MS=800 /home/runner/work/mosh-rs/mosh-rs/target/release/mo
sh --local --client=/home/runner/work/mosh-rs/mosh-rs/target/release/mosh-client
 --server=/home/runner/work/mosh-rs/mosh-rs/target/release/mosh-server -p 61620
--
test result: FAILED. 9 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.78s

error: test failed, to rerun pass `-p mosh-tests --test session_persistence`

shard client: FAILED: cargo test --release -p mosh-tests --test session_persistence
```

## log-test-client-ubuntu-24.04 (last 80 lines)
```
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-terminal` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
  --> crates/mosh/Cargo.toml:11:1
   |
10 | repository.workspace = true
   | ----------
11 | homepage.workspace = true
   | ^^^^^^^^
   |
   = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/platform/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-platform` (manifest) generated 1 warning
    Finished `release` profile [optimized] target(s) in 0.01s
test closed_terminal_pane_persists_and_resumes_in_new_terminal ... ok
test active_session_lock_prevents_hijack_from_second_terminal ... ok
test force_new_ignores_persisted_session_and_resume_restores_it ... ok
test scrollback_session_persists_and_resumes_cleanly ... ok
test dead_server_auto_resume_falls_back_to_new_session ... FAILED
test sigkill_mid_scrollback_resumes_cleanly ... ok
test user_disconnect_and_remote_disconnect_do_not_persist ... ok
test unexpected_signal_persists_and_auto_resumes_against_both_servers ... ok
test sigkill_persists_and_auto_resumes_against_both_servers ... ok

failures:

---- dead_server_auto_resume_falls_back_to_new_session stdout ----

thread 'dead_server_auto_resume_falls_back_to_new_session' (11402) panicked at tests/tests/session_persistence.rs:505:5:
expected fallback notice:
$ MOSH_RESUME_TIMEOUT_MS=800 /home/runner/work/mosh-rs/mosh-rs/target/release/mo
sh --local --client=/home/runner/work/mosh-rs/mosh-rs/target/release/mosh-client
 --server=/home/runner/work/mosh-rs/mosh-rs/target/release/mosh-server -p 61620
 127.0.0.1 -- env PS1='R$ ' bash --norc; echo MOSH_EXIT=$?



[mosh: session 1e474b6e saved (SIGTERM). Resume with `mosh 127.0.0.1` or `mosh -
-resume 1e474b6e`.]
[mosh is exiting.]
MOSH_EXIT=1
$ MOSH_RESUME_TIMEOUT_MS=800 /home/runner/work/mosh-rs/mosh-rs/target/release/mo
sh --local --client=/home/runner/work/mosh-rs/mosh-rs/target/release/mosh-client
 --server=/home/runner/work/mosh-rs/mosh-rs/target/release/mosh-server -p 61620
127.0.0.1 -- env PS1='R$ ' bash --norc; echo FALLBACK_EXIT=$?
/home/runner/work/mosh-rs/mosh-rs/target/release/mosh: Found saved session 1e474
b6e for 127.0.0.1 (127.0.0.1:61620), reconnecting...
/home/runner/work/mosh-rs/mosh-rs/target/release/mosh: Saved session 1e474b6e di
d not respond; starting a new session.


[mosh is exiting.]
FALLBACK_EXIT=0
$

note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    dead_server_auto_resume_falls_back_to_new_session

test result: FAILED. 9 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.78s

error: test failed, to rerun pass `-p mosh-tests --test session_persistence`

shard client: FAILED: cargo test --release -p mosh-tests --test session_persistence
```

## log-test-conformance-ubuntu-24.04-arm: failures
```
```

## log-test-conformance-ubuntu-24.04-arm (last 80 lines)
```
   | ^^^^^^^^
   |
   = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/platform/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-platform` (manifest) generated 1 warning
   Compiling mosh-tests v0.1.5 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `release` profile [optimized] target(s) in 6.56s
     Running tests/launcher.rs (target/release/build/mosh-tests/7ceb640c94f84bca/out/launcher-7ceb640c94f84bca)

running 9 tests
test launches_session_on_dual_stack_name ... ok
warning: `package.homepage` is redundant with `package.repository`
 --> crates/network/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-network` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/terminal/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-terminal` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
  --> crates/mosh/Cargo.toml:11:1
   |
10 | repository.workspace = true
   | ----------
11 | homepage.workspace = true
   | ^^^^^^^^
   |
   = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/platform/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-platform` (manifest) generated 1 warning
    Finished `release` profile [optimized] target(s) in 0.02s
test missing_server_is_reported ... ok
test numeric_addresses_resolve_the_same_in_both_paths ... ok
test launches_session_with_user_at_ip_literal ... ok
test proxy_resolves_canonical_name_like_mosh_pl ... ok
test windows_proxy_command_quoting ... ok
test launches_session_on_localhost_with_command ... ok
test control_master_hint_and_remote_mode_reuses_socket ... ok
test options_and_messages_match_mosh_pl ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.26s


shard conformance: all passed
```

## log-test-conformance-ubuntu-24.04: failures
```
```

## log-test-conformance-ubuntu-24.04 (last 80 lines)
```
   | ^^^^^^^^
   |
   = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/platform/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-platform` (manifest) generated 1 warning
   Compiling mosh-tests v0.1.5 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `release` profile [optimized] target(s) in 6.71s
     Running tests/launcher.rs (target/release/build/mosh-tests/4a98f4f47dfb61e8/out/launcher-4a98f4f47dfb61e8)

running 9 tests
test launches_session_on_dual_stack_name ... ok
warning: `package.homepage` is redundant with `package.repository`
 --> crates/network/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-network` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/terminal/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-terminal` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
  --> crates/mosh/Cargo.toml:11:1
   |
10 | repository.workspace = true
   | ----------
11 | homepage.workspace = true
   | ^^^^^^^^
   |
   = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/platform/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-platform` (manifest) generated 1 warning
    Finished `release` profile [optimized] target(s) in 0.03s
test missing_server_is_reported ... ok
test numeric_addresses_resolve_the_same_in_both_paths ... ok
test launches_session_with_user_at_ip_literal ... ok
test proxy_resolves_canonical_name_like_mosh_pl ... ok
test windows_proxy_command_quoting ... ok
test launches_session_on_localhost_with_command ... ok
test control_master_hint_and_remote_mode_reuses_socket ... ok
test options_and_messages_match_mosh_pl ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.16s


shard conformance: all passed
```

## log-test-scrollback-sh-ubuntu-24.04-arm: failures
```
# XFAIL: 2
# FAIL:  0
# XPASS: 0
# ERROR: 0
PASS upstream-check client=cxx server=cxx total=32 pass=30 xfail=2 fail=0 error=0 xpass=0 seconds=242

```

## log-test-scrollback-sh-ubuntu-24.04-arm (last 80 lines)
```
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-network` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/terminal/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-terminal` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
  --> crates/mosh/Cargo.toml:11:1
   |
10 | repository.workspace = true
   | ----------
11 | homepage.workspace = true
   | ^^^^^^^^
   |
   = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/platform/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-platform` (manifest) generated 1 warning
   Compiling mosh-tests v0.1.5 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `release` profile [optimized] target(s) in 6.09s
--- loss30-rebind: proxy --loss 0.30 --delay-ms 100 --jitter-ms 50 --reorder 0.10 --seed 7
control at 5s: rebind -> ok rebind port=60051
Server now attached to client at 127.0.0.1:35411
Server now attached to client at 127.0.0.1:60051
elapsed 10.93s; client: status=done elapsed_ms=10926 packets_received=16 acked_ts_advance=10856; server: packets_received=47 acked_ts_advance=9928 remote_addr=127.0.0.1:60051; state 6009 bytes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.93s
proxy stats: c2s forwarded=47 dropped=15 reordered=4 s2c forwarded=16 dropped=6 reordered=2
PASS loss30-rebind: converged in 10.93s, 2 client address(es)
--- loss5: proxy --loss 0.05 --delay-ms 100 --jitter-ms 50 --reorder 0.10 --seed 7
Server now attached to client at 127.0.0.1:37510
elapsed 10.45s; client: status=done elapsed_ms=10451 packets_received=44 acked_ts_advance=10079; server: packets_received=71 acked_ts_advance=9923 remote_addr=127.0.0.1:37510; state 5970 bytes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.45s
proxy stats: c2s forwarded=71 dropped=7 reordered=7 s2c forwarded=44 dropped=1 reordered=2
PASS loss5: converged in 10.45s, 1 client address(es)
--- loss30-blackout: proxy --loss 0.30 --delay-ms 100 --jitter-ms 50 --reorder 0.10 --seed 7
control at 4s: blackout 3000 -> ok
Server now attached to client at 127.0.0.1:34015
elapsed 10.33s; client: status=done elapsed_ms=10322 packets_received=13 acked_ts_advance=9977; server: packets_received=40 acked_ts_advance=9749 remote_addr=127.0.0.1:34015; state 6300 bytes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.33s
proxy stats: c2s forwarded=40 dropped=44 reordered=4 s2c forwarded=13 dropped=7 reordered=2
PASS loss30-blackout: converged in 10.33s, 1 client address(es)
transport-impaired: all 3 runs passed
== tests/upstream-check.sh
upstream-check: client=cxx (/home/runner/src/mosh/src/frontend/mosh-client) server=cxx (/home/runner/src/mosh/src/frontend/mosh-server)
upstream-check: copying /home/runner/src/mosh to /home/runner/work/mosh-rs/mosh-rs/target/upstream-check/mosh
upstream-check: make -n -C src/frontend mosh-client mosh-server:
  make: Entering directory '/home/runner/work/mosh-rs/mosh-rs/target/upstream-check/mosh/src/frontend'
  make: 'mosh-client' is up to date.
  make: 'mosh-server' is up to date.
  make: Leaving directory '/home/runner/work/mosh-rs/mosh-rs/target/upstream-check/mosh/src/frontend'
upstream-check: make -q says both binaries are up to date
upstream-check: running make check (log: /home/runner/work/mosh-rs/mosh-rs/target/upstream-check/make-check.log)
# TOTAL: 32
# PASS:  30
# SKIP:  0
# XFAIL: 2
# FAIL:  0
# XPASS: 0
# ERROR: 0
PASS upstream-check client=cxx server=cxx total=32 pass=30 xfail=2 fail=0 error=0 xpass=0 seconds=242

shard scrollback-sh: all passed
```

## log-test-scrollback-sh-ubuntu-24.04: failures
```
# XFAIL: 2
# FAIL:  0
# XPASS: 0
# ERROR: 0
PASS upstream-check client=cxx server=cxx total=32 pass=30 xfail=2 fail=0 error=0 xpass=0 seconds=235

```

## log-test-scrollback-sh-ubuntu-24.04 (last 80 lines)
```
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-network` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/terminal/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-terminal` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
  --> crates/mosh/Cargo.toml:11:1
   |
10 | repository.workspace = true
   | ----------
11 | homepage.workspace = true
   | ^^^^^^^^
   |
   = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/platform/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-platform` (manifest) generated 1 warning
   Compiling mosh-tests v0.1.5 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `release` profile [optimized] target(s) in 5.68s
--- loss30-rebind: proxy --loss 0.30 --delay-ms 100 --jitter-ms 50 --reorder 0.10 --seed 7
control at 5s: rebind -> ok rebind port=50281
Server now attached to client at 127.0.0.1:41308
Server now attached to client at 127.0.0.1:50281
elapsed 10.64s; client: status=done elapsed_ms=10641 packets_received=14 acked_ts_advance=10592; server: packets_received=51 acked_ts_advance=9710 remote_addr=127.0.0.1:50281; state 6228 bytes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.64s
proxy stats: c2s forwarded=51 dropped=15 reordered=5 s2c forwarded=14 dropped=6 reordered=1
PASS loss30-rebind: converged in 10.64s, 2 client address(es)
--- loss5: proxy --loss 0.05 --delay-ms 100 --jitter-ms 50 --reorder 0.10 --seed 7
Server now attached to client at 127.0.0.1:53867
elapsed 10.39s; client: status=done elapsed_ms=10386 packets_received=40 acked_ts_advance=10045; server: packets_received=71 acked_ts_advance=9489 remote_addr=127.0.0.1:53867; state 6160 bytes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.39s
proxy stats: c2s forwarded=71 dropped=7 reordered=7 s2c forwarded=40 dropped=1 reordered=2
PASS loss5: converged in 10.39s, 1 client address(es)
--- loss30-blackout: proxy --loss 0.30 --delay-ms 100 --jitter-ms 50 --reorder 0.10 --seed 7
control at 4s: blackout 3000 -> ok
Server now attached to client at 127.0.0.1:43962
elapsed 11.06s; client: status=done elapsed_ms=11059 packets_received=14 acked_ts_advance=10733; server: packets_received=42 acked_ts_advance=10179 remote_addr=127.0.0.1:43962; state 6297 bytes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.06s
proxy stats: c2s forwarded=42 dropped=34 reordered=3 s2c forwarded=14 dropped=9 reordered=3
PASS loss30-blackout: converged in 11.06s, 1 client address(es)
transport-impaired: all 3 runs passed
== tests/upstream-check.sh
upstream-check: client=cxx (/home/runner/src/mosh/src/frontend/mosh-client) server=cxx (/home/runner/src/mosh/src/frontend/mosh-server)
upstream-check: copying /home/runner/src/mosh to /home/runner/work/mosh-rs/mosh-rs/target/upstream-check/mosh
upstream-check: make -n -C src/frontend mosh-client mosh-server:
  make: Entering directory '/home/runner/work/mosh-rs/mosh-rs/target/upstream-check/mosh/src/frontend'
  make: 'mosh-client' is up to date.
  make: 'mosh-server' is up to date.
  make: Leaving directory '/home/runner/work/mosh-rs/mosh-rs/target/upstream-check/mosh/src/frontend'
upstream-check: make -q says both binaries are up to date
upstream-check: running make check (log: /home/runner/work/mosh-rs/mosh-rs/target/upstream-check/make-check.log)
# TOTAL: 32
# PASS:  30
# SKIP:  0
# XFAIL: 2
# FAIL:  0
# XPASS: 0
# ERROR: 0
PASS upstream-check client=cxx server=cxx total=32 pass=30 xfail=2 fail=0 error=0 xpass=0 seconds=235

shard scrollback-sh: all passed
```

## log-test-server-ubuntu-24.04-arm: failures
```
```

## log-test-server-ubuntu-24.04-arm (last 80 lines)
```
help: consider removing `package.homepage`
warning: `mosh-terminal` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
  --> crates/mosh/Cargo.toml:11:1
   |
10 | repository.workspace = true
   | ----------
11 | homepage.workspace = true
   | ^^^^^^^^
   |
   = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/platform/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-platform` (manifest) generated 1 warning
   Compiling mosh-tests v0.1.5 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `release` profile [optimized] target(s) in 5.85s
     Running tests/scrollback_hostile.rs (target/release/build/mosh-tests/6a3248ac6f6c584c/out/scrollback_hostile-6a3248ac6f6c584c)

running 1 test
warning: `package.homepage` is redundant with `package.repository`
 --> crates/network/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-network` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/terminal/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-terminal` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
  --> crates/mosh/Cargo.toml:11:1
   |
10 | repository.workspace = true
   | ----------
11 | homepage.workspace = true
   | ^^^^^^^^
   |
   = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/platform/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-platform` (manifest) generated 1 warning
    Finished `release` profile [optimized] target(s) in 0.02s
test hostile_history_lines_stay_bounded ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 21.32s


shard server: all passed
```

## log-test-server-ubuntu-24.04: failures
```
```

## log-test-server-ubuntu-24.04 (last 80 lines)
```
help: consider removing `package.homepage`
warning: `mosh-terminal` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
  --> crates/mosh/Cargo.toml:11:1
   |
10 | repository.workspace = true
   | ----------
11 | homepage.workspace = true
   | ^^^^^^^^
   |
   = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/platform/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-platform` (manifest) generated 1 warning
   Compiling mosh-tests v0.1.5 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `release` profile [optimized] target(s) in 6.24s
     Running tests/scrollback_hostile.rs (target/release/build/mosh-tests/f8738bd8a41804c4/out/scrollback_hostile-f8738bd8a41804c4)

running 1 test
warning: `package.homepage` is redundant with `package.repository`
 --> crates/network/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-network` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/terminal/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-terminal` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
  --> crates/mosh/Cargo.toml:11:1
   |
10 | repository.workspace = true
   | ----------
11 | homepage.workspace = true
   | ^^^^^^^^
   |
   = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh` (manifest) generated 1 warning
warning: `package.homepage` is redundant with `package.repository`
 --> crates/platform/Cargo.toml:8:1
  |
7 | repository.workspace = true
  | ----------
8 | homepage.workspace = true
  | ^^^^^^^^
  |
  = note: `cargo::redundant_homepage` is set to `warn` by default
help: consider removing `package.homepage`
warning: `mosh-platform` (manifest) generated 1 warning
    Finished `release` profile [optimized] target(s) in 0.02s
test hostile_history_lines_stay_bounded ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 21.21s


shard server: all passed
```
