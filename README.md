# Winova Calculator

An independent, Rust-native desktop calculator for Windows-Rust / Winova. Version 0.2.1 is an **unverified development candidate**, not a complete or installable Windows Calculator replacement.

The UI is now built in Rust using [Windows Reactor](https://docs.rs/windows-reactor/0.101.0/windows_reactor/) (pinned to 0.101.0), Microsoft's declarative native WinUI 3 framework. There is no egui/eframe, HTML, JavaScript, WebView, or authored XAML. The application uses WinUI controls, an independent Winova layout, Windows theme resources, native Mica backdrop and the system accent. Microsoft Calculator artwork is not included.

## Development features

- Standard calculator: immediate arithmetic, clear/clear entry, percent, reciprocal, square and square root, repeated equals, session memory and history.
- Scientific: compact editable expression/result display with live preview, separate trigonometry and function flyouts, five-column keypad with a 2nd-function layer, precedence, parentheses, constants, powers, factorial, logarithms, DEG/RAD/GRAD and scientific exponent entry/notation.
- Programmer: HEX/DEC/OCT/BIN; signed decimal display; BYTE/WORD/DWORD/QWORD; fixed-width arithmetic and logic, shifts and an interactive bit editor.
- Graphing: up to six explicit functions of x on a native WinUI Canvas, zoom buttons, drag and button panning, reset and coordinate inspection.
- Date calculation: elapsed days/weeks and date offsets.
- Offline unit conversions across 13 categories; UK and US units distinguished where applicable.
- Compact 360 × 600 DIP initial client size, 340 × 560 DIP minimum, normal window resizing; the exact original Calculator size depends on OS build, DPI and saved window placement.
- Wallpaper-tinted Windows Mica background (Windows can substitute a solid fallback), system/light/dark themes and OS accent.
- Icon-led native overlay navigation pane, three pages covering all 19 modes, and appearance settings in the pane.
- Stretchable keypad grids and a uniform fit-to-window fallback for denser modes. No application-level ScrollView; history/memory use five-entry pages and graph editing uses one selectable function editor while all curves stay plotted.
- Native window frame, explicit clipboard copying, accessible control names and keyboard actions.

The existing calculation engines are separated from the native UI through typed commands in `src/model.rs`. Plot sampling is isolated in `src/graph.rs`; compact layout and paging calculations are in `src/ui_layout.rs`. Windows-only dependencies are target gated, enabling calculation and state tests on other platforms.

## Build (Windows)

Use Windows 11 x64, the current stable Rust toolchain (rustup), Visual Studio C++ build tools / MSVC SDK, and the compatible installed Windows App Runtime. Reactor 0.101.0 targets **Windows App Runtime 2.6.4**. The runtime is not bundled in this candidate; see [Reactor documentation](https://docs.rs/crate/windows-reactor/0.101.0/source/readme.md) and [self-contained packaging](https://docs.rs/windows-reactor-setup).

```powershell
cargo generate-lockfile
cargo test --locked
cargo run --locked
cargo build --release --locked
```

Commit a reviewed Cargo.lock before merge. The executable is `target/release/winova-calculator.exe`. Running it does not change Windows Calculator, Windows defaults, registry values or system files.

## Project status

See [parity matrix](docs/PARITY.md), [verification report](docs/VERIFICATION.md), [security review](docs/SECURITY.md) and [activation manifest](docs/ACTIVATION.md). Reactor is a preview; API stability, startup, runtime packaging and native UI behavior must be validated in Windows. The current source has not been compiled or tested in this authoring environment. Real-number operations use IEEE-754 floating point and are not precision-equivalent to Windows Calculator. Live currency, complete graph relation and share support, wheel zoom, compact overlay, all original shortcuts, actual system high-contrast behavior, persistent settings/history and replacement/restore integration remain incomplete or unverified.

No AI, application telemetry, background service, network request or elevated privileges are implemented. Do not distribute this candidate or label it a verified replacement until all project gates are passed.
