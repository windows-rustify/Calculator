# Verification report — Windows Reactor migration candidate (0.2.0)

Reference: owner-provided screenshots (Windows build / Calculator version not supplied).
Original baseline: new Winova layout, system accent, dropdown mode selector, separate result card, native title bar. No Microsoft artwork. No baseline screenshots approved yet. Native controls, graph pointer routing, theme switching, clipboard and actual Windows App Runtime 2.6.4 launch must be tested on Windows.

| Gate | Status |
|---|---|
| Formatting, lint, compile, unit tests, release build | Pending — Rust/Cargo unavailable in authoring environment; CI configured; native Reactor API compatibility is not compiler-verified |
| Dependency lock and advisory review | Pending |
| Security regression tests | Authored, not executed |
| UI screenshot comparison / keyboard / accessibility / touch / DPI | Pending actual Windows test |
| Performance budget / startup / RAM / CPU / binary size | Pending same-machine baseline against Windows Calculator |
| Installer and recovery | Not implemented; standalone only |
| Compatibility | Windows 11 x64 target; no Windows test evidence |
| Review | Draft candidate; do not merge |

The original application remains installed. No production or replacement claim is made. The UI must be tested at 100%, 125%, 150%, and 200% scales, in light/dark/high-contrast themes, at minimum and expanded window sizes, with keyboard, mouse, touch and Narrator. Record actual Windows build, Calculator app version, architecture and successful reference workflows.

Functional gaps are tracked in PARITY.md. Real-number precision, graphing relations and graph sharing and wheel zoom, original hotkeys, localization, persistent settings, conversion unit completeness, live currency conversion, compact overlay and installer activation remain incomplete.
