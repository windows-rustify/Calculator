# Calculator parity specification
Reference: Windows 11 Calculator, current screenshot set supplied by the owner (exact Windows build and Calculator package version not supplied; record before certification). Native WinUI 3 controls through Windows Reactor inform an original Winova design. No Microsoft assets are redistributed.
Target: Windows 11 x64 standalone development preview; arm64 and Windows 10 remain unverified. All functionality is offline except planned live currency rates. No OS replacement or privileged integration in this candidate.

| ID | Reference workflow | Winova target | Status | Functional tests | UI evidence |
|---|---|---|---|---|---|
| CALC-01 | Standard arithmetic, immediate execution, %, sign, CE, C, backspace, reciprocal/square/root, repeated equals | Standard engine and keypad | In Progress | standard_* | Pending Windows |
| CALC-02 | History and memory (MC/MR/M+/M-/MS, manage entries) | Session history and memory, with dedicated paginated views | In Progress | memory_* | Pending Windows |
| CALC-03 | Scientific operator precedence, grouping, constants, powers, logs, factorial, trig/hyperbolic, angle modes, scientific display | Bounded expression evaluator; compact expression/result surface, separate native trigonometry and function menus, 35-key primary/second layers, live result preview, EXP entry and angle/notation controls | In Progress | expression_*, model::tests::scientific_*, ui_layout::tests::scientific_* | Pending Windows |
| CALC-04 | Graph equations, multiple curves, coordinate selection, zoom, pan, graph settings, export/share | Native Canvas plot of explicit y=f(x), selector for editing one of six curves, button zoom/panning and cursor; wheel zoom, relations, analysis and sharing pending | In Progress | expression_graph | Pending Windows |
| CALC-05 | Programmer HEX/DEC/OCT/BIN, 8/16/32/64-bit words, keypad, bit editor, logic, shifts, arithmetic | Integer engine and interactive bit grid; precedence/grouping and rotate variants planned | In Progress | programmer_* | Pending Windows |
| CALC-06 | Date difference and add/subtract days/months/years | Gregorian date tools | In Progress | date_* | Pending Windows |
| CALC-07 | Volume, length, weight/mass, temperature, energy, area, speed, time, power, data, pressure, angle, fuel economy | Offline unit conversion | In Progress | conversion_* | Pending Windows |
| CALC-08 | Currency conversion with current rates | Trusted rate provider and cached rates; no fabricated rates | Planned | Pending | Pending |
| CALC-09 | Window resize, standard shortcuts, clipboard, compact overlay, theme, system colours/high contrast, accessibility and touch | Native Mica window, responsive non-scrolling workspace, native icon-led overlay mode navigation, theme resources, keyboard and explicit clipboard copy; system high-contrast behavior, Narrator and touch unverified; overlay and complete shortcuts planned | In Progress | ui_layout::* (authored, not run) | Pending Windows |
| CALC-10 | Locale-aware number entry, grouping, persistence, settings, multiple windows | Locale and persistent preferences/history, exact error matching | Planned | Pending | Pending |
| CALC-11 | Arbitrary precision / reference extreme values | Initial IEEE-754 real-number engine; arbitrary precision required before parity | Planned | Pending | Pending |
| CALC-12 | Windows entry points (Start, calc.exe, calculator key, URI) | Safe supported activation via central installer and undo journal | Planned | Windows VM required | Pending |

No row is verified until tests, Windows workflow comparisons and original design baseline approval exist. Reference version, edition, architecture, keyboard mapping, localization, precision and interoperability require further audit. No release or replacement claim is authorized.
