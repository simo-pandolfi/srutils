# srutils

Common utilities of [DIY 1978 Drums](https://github.com/simo-pandolfi/srdrums) and srsynth, imported by them at a
git tag.

| Crate | Contents |
|---|---|
| `srui` | UI for nice-plug plugins, with the structure of srsynth's GUI: Oklch themes (light and dark, one hue per color role), slot colors, metrics and styles, text widgets (number with − and +, combo box), on/off button, LED, two-state and segmented switches, knob, horizontal and vertical sliders for any parameter, with an optional enable parameter, every value written inside a host gesture; parameters drawn by key (`render_param`, with srparams); slots and views read from a TOML file (`srui::ui::layout`, `srui::ui::view`), for any toolkit. |
| `srparams` | Parameters by key (module, index, name) instead of by plugin library: the id convention (`vco[1].waveform`, `vcf.cutoff`) and its checks for tests, a table of the parameters built once, neutral `ParamReader` and `ParamWriter` with host gestures, and the nice-plug adapter (feature `nice-plug`, on by default). With the feature `derive` (on by default), `#[derive(SrParams)]`: nice-plug parameters whose ids come from the module structure, and keys checked by the compiler. |
| `srparams-derive` | The procedural macro behind `srparams::SrParams`; not used directly. |
| `srui-testkit` | For `[dev-dependencies]`: egui without a window driven by a simulated mouse, and a `GuiContext` that records the host gestures and reports the values written outside one. It does not depend on `srui`. |

Versions are pinned (nice-plug 0.4.2, nice-plug-egui 0.6.0, egui 0.37.0, Rust 1.95): the types of egui and nice-plug
are part of the API, so a project that imports srutils must use the same versions.

## Use

```toml
[workspace.dependencies]
srui = { git = "https://github.com/simo-pandolfi/srutils.git", tag = "v0.1.0-dev.1" }
srparams = { git = "https://github.com/simo-pandolfi/srutils.git", tag = "v0.1.0-dev.1" }
```

The repository is private: Cargo fetches it with the git command line (`[net] git-fetch-with-cli = true` in the
importing project's `.cargo/config.toml`).

## Verification

```
cargo test --workspace
cargo run -p srui --example dump_colors
```

## License

Licensed under either of

- Apache License, Version 2.0 (`LICENSE-APACHE` or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license (`LICENSE-MIT` or http://opensource.org/licenses/MIT)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as
defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
