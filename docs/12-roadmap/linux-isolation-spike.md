# Linux parser-isolation spike (task 27.0.2)

| Field | Value |
|---|---|
| Title | Linux parser-isolation spike (task 27.0.2) |
| Status | Draft. Spike result for Reviewer decision E5; no product code |
| Version | 0.1.0 |
| Last updated | 2026-12-07 |
| Linked requirements | [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.1, 19.11) |
| Code | [`spikes/linux-isolation`](../../spikes/linux-isolation): one launcher with two mechanisms, a stand-in worker (`probe`) and the IS tests; CI job `linux-isolation-spike` |
| Related | [phase-02-entry-plan.md](./phase-02-entry-plan.md) E5; [phase-01-design.md](./phase-01-design.md) sections 5, 10, 14, 15 (Windows design and IS-1 to IS-9) |

## 1. The two mechanisms

Both are applied by the host before the worker runs. Both give the worker its input only as an inherited read-only descriptor on stdin, set memory (`RLIMIT_AS`) and CPU (`RLIMIT_CPU`) limits, kill it when the host dies, and share one seccomp filter. The host adds a wall-clock timeout and an output cap.

| | **A. bubblewrap** | **B. Landlock plus seccomp** |
|---|---|---|
| How | `bwrap --unshare-all`: new user, PID, network, IPC, UTS and cgroup namespaces; an empty root with only the worker (at `/pme/worker`) and its shared libraries mounted read-only, plus a minimal `/dev`; `--seccomp` with the shared filter | The worker stays in the host namespaces. A Landlock ruleset handles every filesystem right and grants only read and execute on the worker and its libraries; no new privileges; then the shared filter |
| Seccomp filter (both) | Denies `socket`, `io_uring_setup`, `fork`, `vfork`, `clone`, `clone3`, `unshare`, `setns`, `ptrace`, `process_vm_readv` and `writev`, `bpf`, `perf_event_open`, the key-ring calls, `mount`, `pivot_root`; kills any other architecture and the x32 ABI. x86_64 numbers only | same |
| Needs | The `bwrap` program (72 KB, a system package) and unprivileged user namespaces | Linux 5.13 or later with Landlock enabled; only the `libc` crate, a few raw system calls |

## 2. Results

Windows 11 host, WSL 2 Ubuntu 24.04 (kernel 6.6, Landlock ABI 3, bubblewrap 0.9.0 unpacked without root), and the GitHub `ubuntu-latest` runner (kernel 7.0 Azure, Landlock ABI 8, bubblewrap from apt). Every hostile case also ran unrestricted as the control and succeeded there.

| Property | A bwrap | B Landlock | Test |
|---|---|---|---|
| IS-1 separate process | PASS | PASS | `is1_separate_process` |
| IS-2, IS-3, IS-8 no read of the Catalog or store, no write anywhere, input file not reachable by path | PASS | PASS | `no_access_to_files_sockets_or_network` |
| Listing the home folder, the work folder, `/` | refused, or only the sandbox's own skeleton (`dev`, `lib`, `lib64`, `pme`) | refused | same |
| Network: TCP to a host loopback listener; a host Unix socket | refused (empty network namespace and `socket` denied) | refused (`socket` denied) | same |
| H7 input as a read-only descriptor: readable, not writable; no input means none | PASS | PASS | `input_is_a_read_only_descriptor` |
| IS-5 no child process; no threads | PASS | PASS | `no_child_processes_or_threads` |
| IS-4 1 GiB allocation fails under 256 MiB; CPU spin killed by the 2 s limit | PASS; killed after 2.04 to 2.10 s | PASS; killed after 2.00 to 2.07 s | `memory_and_cpu_limits` |
| IS-5 wall timeout; IS-6 output cap | PASS | PASS | `timeout_and_output_cap` |
| Launch cost, 200 launches, p50 / p95 (WSL) | 4.71 / 6.89 ms | 2.70 / 3.42 ms | `launch_latency` |
| same, GitHub runner | 6.73 / 6.79 ms | 2.57 / 2.62 ms | same |
| Unrestricted control (for reference) | 2.35 / 2.73 ms (WSL), 2.26 / 2.29 ms (runner) | | |

The CPU limit acts within 0.1 s on Linux; on Windows it took up to 7.7 s (L-42).

**Test quality check (WSL).** Not denying `socket` in the filter made the Landlock network test fail; not applying the Landlock ruleset made the Landlock read test fail. Sharing the network namespace with bubblewrap made **no** test fail, because the seccomp filter still refuses `socket`: under bubblewrap the network is closed by two independent layers, and the tests cannot see either one alone.

**Two defects in the spike itself were found and fixed:** the seccomp descriptor vanished at exec when it already had number 3 (`dup2` onto itself keeps close-on-exec), which made bubblewrap fail at random under parallel tests; and mounting the worker at its host path exposed an empty skeleton of the home folder, so the worker is now mounted at `/pme/worker`.

## 3. Comparison

| Point | A bwrap | B Landlock plus seccomp |
|---|---|---|
| Isolation depth | Deeper: the worker sees no host file tree, no host processes (PID namespace), no network stack | Files and sockets closed, but the worker shares the host PID, IPC and network namespaces |
| **Gap** | none found in the tested properties | **On Landlock ABI below 6 the worker can send signals to other processes of the same user**, for example kill the application. ABI 6 adds signal and abstract-socket scoping. WSL has ABI 3; the runner has ABI 8 |
| Dependency | An external program that must be installed, kept updated and found; a packaging step for every Linux distribution | Kernel feature; nothing to install |
| Environment risk | Needs unprivileged user namespaces. Ubuntu 23.10 and later restrict them by AppArmor (the packaged `bwrap` has a profile; an unpacked copy would not); some distributions turn them off; Docker's default seccomp profile blocks them, so a **Hub inside a container probably cannot use bubblewrap** (Unverified) | Works wherever the kernel has Landlock. Inside Docker it needs the Landlock system calls allowed by the container profile (Unverified) |
| Cost per file | about 2.5 to 4.5 ms more than unrestricted | about 0.3 ms more |
| Code | Argument list and mounts; no `unsafe` beyond `pre_exec` | About 60 lines of raw system calls in `pre_exec` (`unsafe`) |
| Android | Not usable by an app (no user namespaces for apps) | Not the Android mechanism either; Android needs an isolated service process. The seccomp filter can be reused there (with arm64 numbers) |

The per-file cost is small either way: in 25.J a photo took 291 ms at p50 to import.

## 4. Recommendation for E5

**B, Landlock plus seccomp**, with three additions in the product version:

1. On Landlock ABI 6 or later, also scope signals and abstract Unix sockets. On ABI 3 to 5, close the signal gap in the seccomp filter by allowing `kill`, `tkill` and `tgkill` only towards the worker's own process (the filter is built in the child, which knows its own PID).
2. On ABI 4 or later, also deny TCP bind and connect through Landlock, so the network is closed by two layers as under bubblewrap.
3. At start, check the Landlock ABI. Below 3, or with Landlock off, **parse nothing** and import with file time only, exactly as Windows does when its sandbox is unavailable.

Reason: it needs nothing installed, works in the places a Hub is likely to run (a plain server, a container, a NAS package) where user namespaces are often unavailable, and costs least per file. Its one real gap has a known fix. bubblewrap isolates more deeply, and would be the choice if the Hub were always a desktop distribution with the packaged `bwrap`; the agent does not expect that.

**Not tested:** a real parser (`pme_mp4`) inside either sandbox; aarch64 system-call numbers; behaviour inside Docker; kernels other than 6.6 and 7.0.
