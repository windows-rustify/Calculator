# Activation manifest (design only)

Component identifier: winova.calculator. Proposed executable: winova-calculator.exe. Scope currently supported: development standalone launch only; no installer changes have been applied. Windows Reactor 0.101.0 requires a compatible Windows App Runtime (targets 2.6.4); future installer must detect or package this runtime using supported mechanisms, and must not remove a shared runtime needed by other applications during undo.

| Entry point | Mechanism/verification | Undo | Status |
|---|---|---|---|
| Winova Start shortcut | Installer-owned shortcut to verified binary, launch as current user | Remove only the journaled suite-owned link | Planned |
| Original Calculator Start entry | Supported Windows user-facing pin/unpin or shortcut mechanism; verify original Calculator remains launchable | Restore prior choice via supported UI | Planned |
| calc.exe / Run command | Assess documented Windows mechanisms per OS edition; never overwrite/rename/patch protected binaries | Restore journaled setting only where a supported mechanism exists | Blocked pending research |
| Calculator keyboard key / app launch | Verify supported shell mechanisms and OEM/vendor behavior | Restore previous choice | Planned |
| Calculator URI / integration | Assess supported app registration and default-app user consent | Restore original association through supported mechanisms | Planned |

Before changing any supported integration, the separate central installer must record the exact original values and their scope, verify the signed component package, obtain explicit consent, validate launch, and roll back failed changes. No entry point may be marked active until verified on the target Windows build. Standalone preview does not alter or remove the original app.
