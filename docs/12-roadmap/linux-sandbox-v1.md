# Linux parser sandbox and import on Linux (Phase 02, increment 02.0)

| Field | Value |
|---|---|
| Title | Linux parser sandbox and import on Linux (Phase 02, increment 02.0) |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-12-07 |
| Linked requirements | [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.1, 19.11) |
| Decision basis | Reviewer decision E5 = B (Landlock plus seccomp), 2026-12-07, on [linux-isolation-spike.md](./linux-isolation-spike.md) |
| Scope | `pme_sandbox` gains a Linux backend; `pme_import` and its worker build and run on Linux. Android is not in scope (increment 02.4) |

## 1. Design decisions (written before the implementation was finished)

| # | Decision | Reason |
|---|---|---|
| X1 | **Same public API on both platforms.** `pme_sandbox` keeps `Container`, `Limits`, `Spec`, `Outcome`, `Run`, `run`, `delete_profile_named`, `profile_exists`. On Linux, `Container::ensure` checks that Landlock is usable and records the ABI; it creates nothing on the machine, so `grant_read_execute` and `delete_profile` do nothing and `profile_exists` is always false | The importer and the uninstall code stay one code path; no abstraction layer is added (ER-03) |
| X2 | **Landlock ruleset**: every filesystem right of the running ABI is handled; read and execute are granted only on the worker executable and the shared libraries `ldd` lists for it. ABI 4 and later: TCP bind and connect handled and not granted. ABI 6 and later: signals and abstract Unix sockets scoped. **Below ABI 3, or Landlock off: `Container::ensure` fails**, so the importer parses nothing and imports with file time only, as on Windows without a sandbox | Spike recommendation items 2 and 3 |
| X3 | **Seccomp filter** as in the spike (no sockets, io_uring, process or thread creation, namespaces, ptrace, cross-process memory, bpf, perf, key ring, mount), built for x86_64 and aarch64 from the `libc` system-call constants. **New:** `kill`, `tkill` and `tgkill` are allowed only towards the worker's own process (and `kill(0, …)`, its own group after `setsid`); the worker's PID is written into the prebuilt filter in the child, without allocation. Other architectures: `ensure` fails | Spike recommendation item 1; the gap matters on ABI 3 to 5 |
| X4 | **Launch**: input as an inherited read-only descriptor on stdin; `RLIMIT_AS`, `RLIMIT_CPU`; `setsid`; parent-death signal; no new privileges; empty environment; working directory `/`; wall timeout and output cap in the host. A worker killed by a signal reports exit code 128 plus the signal number, the shell convention | Same controls as Windows (IS-1 to IS-9) |
| X5 | **Dependency**: `libc` becomes a direct dependency of `pme_sandbox` on Linux. It is already in the core lock file as a transitive dependency, so the dependency tree does not grow. No Landlock or seccomp crate is added; the raw system calls are about 100 lines of `unsafe` code, kept in `pme_sandbox` | E8; `pme_sandbox` stays the only crate with `unsafe` |
| X6 | **Source keys on Linux are the path as given**, case-sensitive and with `/`. On Windows they stay lower-cased with `\`. The key is compared only within one library on one platform | NTFS is case-insensitive; ext4 is not |
| X7 | **Worker file name** follows the platform (`pme_worker.exe` or `pme_worker`); the uninstall check accepts that name | Portability |
| X8 | **Tests**: the import integration tests run on both platforms. Windows-only cases stay Windows-only (a file locked by another process, junctions, case-insensitive paths, the registry); Linux gets its own equivalents where they exist (an unreadable file, a symbolic link out of the folder, case-sensitive paths). `pme_sandbox` gets a Linux test file with the IS cases of the spike, each with an unrestricted control | One test suite, honest platform gaps |

## 2. Status

Decisions written. Implementation follows.
