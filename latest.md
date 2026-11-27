result: success
commit: 1b7a6de3da65073c9976ba3096c3653dee1ccdc8
branch: main
pr: none
subject: Use 0.1.4-persist.1 prerelease version and fix mosh-rs PID lookup in test
run: https://github.com/NyaMisty/mosh-rs/actions/runs/46045566504
fmt: success
clippy: success
test: success

## log-clippy: failures
```
```

## log-clippy (last 80 lines)
```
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
    Updating crates.io index
    Checking mosh-platform v0.1.4-persist.1 (/home/runner/work/mosh-rs/mosh-rs/crates/platform)
    Checking mosh-terminal v0.1.4-persist.1 (/home/runner/work/mosh-rs/mosh-rs/crates/terminal)
    Checking mosh-tools v0.1.4-persist.1 (/home/runner/work/mosh-rs/mosh-rs/tools)
    Checking mosh-network v0.1.4-persist.1 (/home/runner/work/mosh-rs/mosh-rs/crates/network)
    Checking mosh v0.1.4-persist.1 (/home/runner/work/mosh-rs/mosh-rs/crates/mosh)
    Checking mosh-tests v0.1.4-persist.1 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.87s
```

## log-fmt: failures
```
```

## log-fmt (last 80 lines)
```
```

## log-test-client-ubuntu-24.04-arm: failures
```
```

## log-test-client-ubuntu-24.04-arm (last 80 lines)
```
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
   Compiling mosh-tests v0.1.4-persist.1 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `release` profile [optimized] target(s) in 6.78s
     Running tests/session_persistence.rs (target/release/build/mosh-tests/1ecc6fdc76e41cd3/out/session_persistence-1ecc6fdc76e41cd3)

running 11 tests
test command_codec_and_corrupt_session_rejection ... ok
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
test closed_terminal_pane_persists_and_resumes_in_new_terminal ... ok
test force_new_ignores_persisted_session_and_resume_restores_it ... ok
test active_session_lock_prevents_hijack_from_second_terminal ... ok
test scrollback_session_persists_and_resumes_cleanly ... ok
test dead_server_auto_resume_falls_back_to_new_session ... ok
test sigkill_mid_scrollback_resumes_cleanly ... ok
test standalone_mosh_rs_works_without_mosh_client_and_survives_sigkill ... ok
test user_disconnect_and_remote_disconnect_do_not_persist ... ok
test unexpected_signal_persists_and_auto_resumes_against_both_servers ... ok
test sigkill_persists_and_auto_resumes_against_both_servers ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.83s


shard client: all passed
```

## log-test-client-ubuntu-24.04: failures
```
```

## log-test-client-ubuntu-24.04 (last 80 lines)
```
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
   Compiling mosh-tests v0.1.4-persist.1 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `release` profile [optimized] target(s) in 7.53s
     Running tests/session_persistence.rs (target/release/build/mosh-tests/98a33a90e5dbb1cb/out/session_persistence-98a33a90e5dbb1cb)

running 11 tests
test command_codec_and_corrupt_session_rejection ... ok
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
test closed_terminal_pane_persists_and_resumes_in_new_terminal ... ok
test active_session_lock_prevents_hijack_from_second_terminal ... ok
test force_new_ignores_persisted_session_and_resume_restores_it ... ok
test scrollback_session_persists_and_resumes_cleanly ... ok
test dead_server_auto_resume_falls_back_to_new_session ... ok
test sigkill_mid_scrollback_resumes_cleanly ... ok
test standalone_mosh_rs_works_without_mosh_client_and_survives_sigkill ... ok
test user_disconnect_and_remote_disconnect_do_not_persist ... ok
test unexpected_signal_persists_and_auto_resumes_against_both_servers ... ok
test sigkill_persists_and_auto_resumes_against_both_servers ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.93s


shard client: all passed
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
   Compiling mosh-tests v0.1.4-persist.1 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `release` profile [optimized] target(s) in 5.84s
     Running tests/launcher.rs (target/release/build/mosh-tests/668a56492143d6c3/out/launcher-668a56492143d6c3)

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
test options_and_messages_match_mosh_pl ... ok
test control_master_hint_and_remote_mode_reuses_socket ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.95s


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
   Compiling mosh-tests v0.1.4-persist.1 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `release` profile [optimized] target(s) in 5.63s
     Running tests/launcher.rs (target/release/build/mosh-tests/10395b6ff75ec1c1/out/launcher-10395b6ff75ec1c1)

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
    Finished `release` profile [optimized] target(s) in 0.01s
test missing_server_is_reported ... ok
test numeric_addresses_resolve_the_same_in_both_paths ... ok
test launches_session_with_user_at_ip_literal ... ok
test proxy_resolves_canonical_name_like_mosh_pl ... ok
test windows_proxy_command_quoting ... ok
test launches_session_on_localhost_with_command ... ok
test options_and_messages_match_mosh_pl ... ok
test control_master_hint_and_remote_mode_reuses_socket ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.05s


shard conformance: all passed
```

## log-test-scrollback-sh-ubuntu-24.04-arm: failures
```
# XFAIL: 2
# FAIL:  0
# XPASS: 0
# ERROR: 0
PASS upstream-check client=cxx server=cxx total=32 pass=30 xfail=2 fail=0 error=0 xpass=0 seconds=241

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
   Compiling mosh-tests v0.1.4-persist.1 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `release` profile [optimized] target(s) in 5.97s
--- loss30-rebind: proxy --loss 0.30 --delay-ms 100 --jitter-ms 50 --reorder 0.10 --seed 7
control at 5s: rebind -> ok rebind port=57369
Server now attached to client at 127.0.0.1:58432
Server now attached to client at 127.0.0.1:57369
elapsed 11.05s; client: status=done elapsed_ms=11048 packets_received=15 acked_ts_advance=10994; server: packets_received=50 acked_ts_advance=9877 remote_addr=127.0.0.1:57369; state 6181 bytes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.05s
proxy stats: c2s forwarded=50 dropped=15 reordered=6 s2c forwarded=15 dropped=6 reordered=0
PASS loss30-rebind: converged in 11.05s, 2 client address(es)
--- loss5: proxy --loss 0.05 --delay-ms 100 --jitter-ms 50 --reorder 0.10 --seed 7
Server now attached to client at 127.0.0.1:37728
elapsed 10.42s; client: status=done elapsed_ms=10422 packets_received=43 acked_ts_advance=10048; server: packets_received=72 acked_ts_advance=9882 remote_addr=127.0.0.1:37728; state 6212 bytes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.42s
proxy stats: c2s forwarded=72 dropped=6 reordered=6 s2c forwarded=43 dropped=2 reordered=3
PASS loss5: converged in 10.42s, 1 client address(es)
--- loss30-blackout: proxy --loss 0.30 --delay-ms 100 --jitter-ms 50 --reorder 0.10 --seed 7
control at 4s: blackout 3000 -> ok
Server now attached to client at 127.0.0.1:48895
elapsed 10.79s; client: status=done elapsed_ms=10785 packets_received=7 acked_ts_advance=10647; server: packets_received=39 acked_ts_advance=9367 remote_addr=127.0.0.1:48895; state 6192 bytes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.79s
proxy stats: c2s forwarded=39 dropped=46 reordered=5 s2c forwarded=7 dropped=6 reordered=1
PASS loss30-blackout: converged in 10.79s, 1 client address(es)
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
PASS upstream-check client=cxx server=cxx total=32 pass=30 xfail=2 fail=0 error=0 xpass=0 seconds=241

shard scrollback-sh: all passed
```

## log-test-scrollback-sh-ubuntu-24.04: failures
```
# XFAIL: 2
# FAIL:  0
# XPASS: 0
# ERROR: 0
PASS upstream-check client=cxx server=cxx total=32 pass=30 xfail=2 fail=0 error=0 xpass=0 seconds=247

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
   Compiling mosh-tests v0.1.4-persist.1 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `release` profile [optimized] target(s) in 7.35s
--- loss30-rebind: proxy --loss 0.30 --delay-ms 100 --jitter-ms 50 --reorder 0.10 --seed 7
control at 5s: rebind -> ok rebind port=43099
Server now attached to client at 127.0.0.1:48992
Server now attached to client at 127.0.0.1:43099
elapsed 10.40s; client: status=done elapsed_ms=10396 packets_received=19 acked_ts_advance=10008; server: packets_received=50 acked_ts_advance=9829 remote_addr=127.0.0.1:43099; state 6125 bytes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.40s
proxy stats: c2s forwarded=50 dropped=12 reordered=5 s2c forwarded=19 dropped=9 reordered=1
PASS loss30-rebind: converged in 10.40s, 2 client address(es)
--- loss5: proxy --loss 0.05 --delay-ms 100 --jitter-ms 50 --reorder 0.10 --seed 7
Server now attached to client at 127.0.0.1:42963
elapsed 10.44s; client: status=done elapsed_ms=10434 packets_received=44 acked_ts_advance=10063; server: packets_received=71 acked_ts_advance=9910 remote_addr=127.0.0.1:42963; state 5986 bytes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.44s
proxy stats: c2s forwarded=71 dropped=7 reordered=7 s2c forwarded=44 dropped=1 reordered=2
PASS loss5: converged in 10.44s, 1 client address(es)
--- loss30-blackout: proxy --loss 0.30 --delay-ms 100 --jitter-ms 50 --reorder 0.10 --seed 7
control at 4s: blackout 3000 -> ok
Server now attached to client at 127.0.0.1:35386
elapsed 10.74s; client: status=done elapsed_ms=10737 packets_received=7 acked_ts_advance=10598; server: packets_received=39 acked_ts_advance=9326 remote_addr=127.0.0.1:35386; state 6075 bytes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.74s
proxy stats: c2s forwarded=39 dropped=45 reordered=5 s2c forwarded=7 dropped=6 reordered=1
PASS loss30-blackout: converged in 10.74s, 1 client address(es)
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
PASS upstream-check client=cxx server=cxx total=32 pass=30 xfail=2 fail=0 error=0 xpass=0 seconds=247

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
   Compiling mosh-tests v0.1.4-persist.1 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `release` profile [optimized] target(s) in 5.31s
     Running tests/scrollback_hostile.rs (target/release/build/mosh-tests/daf26158d13f7da1/out/scrollback_hostile-daf26158d13f7da1)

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

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 21.25s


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
   Compiling mosh-tests v0.1.4-persist.1 (/home/runner/work/mosh-rs/mosh-rs/tests)
    Finished `release` profile [optimized] target(s) in 5.15s
     Running tests/scrollback_hostile.rs (target/release/build/mosh-tests/a92f0d5f960081fe/out/scrollback_hostile-a92f0d5f960081fe)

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
    Finished `release` profile [optimized] target(s) in 0.01s
test hostile_history_lines_stay_bounded ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 21.21s


shard server: all passed
```
