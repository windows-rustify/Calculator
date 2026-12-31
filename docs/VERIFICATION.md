# Verification report — Windows Reactor compact interface candidate (0.2.1)

Reference: owner-provided screenshots (Windows build / Calculator version not supplied).
Original baseline: independent Winova layout, system accent and Mica backdrop, native overlay sidebar with mode icons and appearance selector, separate result card, native title bar and fixed-fit grid. No Microsoft artwork. No baseline screenshots approved yet. Native controls, graph pointer routing, theme switching, clipboard and actual Windows App Runtime 2.6.4 launch must be tested on Windows.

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

## Compact interface verification checklist (0.2.1)

Target startup client size: 360 × 600 DIPs; minimum: 340 × 560 DIPs. This is a design choice, not an experimentally verified match to Microsoft Calculator's window dimensions. Mica uses Windows-managed wallpaper tint, not screen capture or a custom blur.

- [ ] Build and launch on Windows with compatible Windows App Runtime.
- [ ] Verify startup client dimensions and resize continuously down to minimum and up to maximized.
- [ ] Verify no main workspace scrollbars, clipped keys, unreachable controls or unwanted wheel navigation in Standard, Scientific, Programmer keypad/bit editor, Graphing, Date and every converter.
- [ ] Open the overlay sidebar, visit all three pages and all 19 modes; ensure selected state, light dismiss, close button, mode state preservation, and focus restoration.
- [ ] Verify Mica in light/dark/system themes on different wallpapers, with transparency disabled, inactive windows, high contrast and battery saver; verify native system fallback.
- [ ] Verify native glyph rendering, contrast, accessibility labels and keyboard focus order; test mouse, keyboard, touch, Narrator and 100/125/150/200% DPI.
- [ ] Exercise history and memory with 0, 1, 5, 6 and 100 entries; navigate both directions, recall, delete and clear. Confirm no keypad displacement or lost entries.
- [ ] Add/edit/remove each of six graph functions, inspect all curves, zoom/pan and check pointer coordinates after resize and uniform fit scaling.
- [ ] Record screenshots and measured startup, RAM, CPU and executable size changes; only merge when all mandatory project gates pass.

Source-level checks and independent layout/paging tests are included; actual Windows visual verification, compilation and test execution remain pending.

## Scientific workspace revision

- [ ] Test Scientific at initial, minimum and larger client sizes in light, dark and high contrast. Confirm the unified expression/result display, angle/notation row, memory row, both native flyouts and all 35 keys fit without main-workspace scrolling.
- [ ] Verify native text editing, Enter to commit, keypad keyboard shortcuts, copy, history and memory. A complete expression previews a result; incomplete/invalid input previews a dash until equals reports an error.
- [ ] Cycle DEG/RAD/GRAD and toggle F-E. Select a function repeatedly in each flyout and verify their keyboard navigation and dismissal.
- [ ] Toggle 2nd; verify the five alternate functions, stable digit/operator positions and selected state. Test EXP with positive and negative exponents, sign change, clear and backspace.
- [ ] Run the authored scientific model and layout regression tests, plus the full existing suite; capture Windows screenshots and confirm focus/accessibility at all target DPIs.

The revised Scientific layout is a distinct Winova design using native controls. Tests and Windows rendering are not verified in the authoring environment.
