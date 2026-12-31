# Initial threat review

Scope: unverified standalone calculator candidate. No elevation, registry changes, privileged IPC, AI, HTTP, file import, process invocation or app telemetry. History and memory are bounded session-only lists. Clipboard writes are an explicit user action. Chrono obtains the local date using OS facilities. Windows Reactor provides native WinUI 3 controls, and the windows crate provides WinRT clipboard access; application code forbids unsafe Rust. The Windows App Runtime is a new external runtime dependency and has not been packaged or audited.

Boundary conditions: the expression parser rejects input over 512 bytes and recursion over 64 levels, bounds factorials to 170, rejects non-finite values and division by zero, and never evaluates arbitrary code. Graphing limits equations and sample counts and skips non-finite points; expressions with no visible segments receive a neutral status without evaluating external code. Date arithmetic checks overflow. Programmer shifts are checked before shifting, uses explicit wrapping arithmetic, fixed-size 8/16/32/64-bit masks and bounded digit entry. Conversion selector indexes and numeric domains are checked.

Dependencies:
- windows-reactor 0.101.0: preview native WinUI 3 framework; requires compatible Windows App Runtime (targets 2.6.4).
- windows 0.101.0: WinRT clipboard APIs.
- chrono 0.4.40: Gregorian dates and local date; MIT/Apache-2.0 project licence.

Direct versions pinned. Transitive dependency lock, advisory audit, licence/SBOM review, secret scan and runtime permission checks are required before merge; no Cargo.lock is available until Cargo can resolve dependencies. This candidate changes the threat model from an empty repository. No release trust chain or signing has been established.

All new dependencies and runtime redistribution terms require review. Remaining tests: malformed and deeply nested expressions, date overflow, bit width boundaries, graph performance and fuzz/property verification; Windows accessibility, clipboard and theme behavior. Negative tests are included in the source, but execution evidence is pending.
