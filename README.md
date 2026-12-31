# Finality Manager

A GUI plugin manager and game launcher for Finality Framework.

## Build

### Requirements

- Rust 1.85 or newer with Cargo
- A C++17 compiler
- Qt 6.8 or newer (including the Qml, Quick, QuickControls2, QuickDialogs2,
  QuickLayouts, QuickEffects, Network and SVG modules/plugins)
- `qmake6` (or `qmake`) and `pkg-config`

### Build and run

From the repository root, run:

```sh
make -j
./build/finality-manager-qt
```

The build embeds the QML interface, resources and the bundled Finality Loader JAR
into the executable. Run the test suite with:

```sh
make test
```

Set `LOADER_JAR=/path/to/finality-loader.jar` to embed a different loader JAR.
Linux packaging targets (`tar.gz`, `deb`, `appimage`, `arch`, `flatpak`) and
Windows cross-compilation targets (`windows`, `windows-dist`) are available
through the `Makefile`; see `make help` targets in `Makefile` and the scripts
under `packaging/` and `scripts/`.

## Copyright

Copyright (C) 2026 Team Rainfall and Finality Framework contributors.

Finality Manager is free software: you can redistribute it and/or modify it
under the terms of the GNU General Public License as published by the Free
Software Foundation, version 3 of the License (GPL-3.0-only).

This program is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A
PARTICULAR PURPOSE. See the GNU General Public License for more details.

See [LICENSE](LICENSE) for the full license text.
