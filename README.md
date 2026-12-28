# ZapFast · iOS-style emoji

[**Download for Windows x64**](https://github.com/Ahmedbasheer230/ZapFast-iOS-Emoji/releases/download/v0.22.2-emoji.1/ZapFast-0.22.2-Apple-Emoji-Win64.zip) · [Release notes](https://github.com/Ahmedbasheer230/ZapFast-iOS-Emoji/releases/tag/v0.22.2-emoji.1) · [Original project](https://github.com/crmne/zapfast/tree/v0.22.2)

An unofficial modification of ZapFast 0.22.2. The desktop client displays 3,946 emoji sequences and components using Apple artwork. Noto supplies the remaining symbols. Messages still use Unicode, so recipients see the emoji style on their own device.

![Sample of the embedded emoji artwork](Emoji-Preview.png)

## Windows portable edition

1. Download the ZIP above. Close ZapFast, including its tray icon.
2. Extract the entire ZIP into a new folder. Keep your original installation and data for rollback.
3. Open `zapfast.exe` with `zapfast-portable.txt` alongside it. Link the new copy from WhatsApp on your phone if prompted.

**This modified executable is unsigned.** It was adapted directly from the upstream Windows x64 binary. The embedded font, emoji mappings and executable structure were checked on Linux. Windows runtime testing is still pending. Official updates may replace the modification. Using an unofficial WhatsApp client can put your account at risk.

ZIP SHA-256

```text
0dd2d2e43fbb2f42322b09b432aea667e5234222c84f6450d934c1c4505fdf33
```

## Build from source

The base is [crmne/zapfast at a9992c0](https://github.com/crmne/zapfast/commit/a9992c0363156f2b07de5bf7ff0e125dd617f9b5). The change in [src/emoji.rs](src/emoji.rs) uses the included [ChatEmoji.ttf](assets/fonts/ChatEmoji.ttf) and turns off the platform emoji renderer. [emoji.patch](emoji.patch) shows the change separately. No system font installation is required.

Install the [upstream build prerequisites](https://zapfast.rocks/getting-started/) and Rust using rustup. From a terminal run

```sh
git clone https://github.com/Ahmedbasheer230/ZapFast-iOS-Emoji.git
cd ZapFast-iOS-Emoji
cargo test --locked --lib emoji::tests
cargo build --locked --release
```

To preview the interface with sample data without linking a WhatsApp account, run `cargo run --locked --features demo -- --demo`.

The [upstream README](README-upstream.md), [packaging guide](PACKAGING.md), [demo guide](DEMO.md) and test suite are included. Upstream publishing workflows are archived under `.github/upstream-workflows/` to prevent automatic jobs on this repository.

## Credits and licensing

ZapFast is by Carmine Paolino. See [MIT license](LICENSE) and [third-party notices](THIRD-PARTY-NOTICES.md). Noto Color Emoji is distributed under the [SIL Open Font License](assets/fonts/NotoColorEmoji-LICENSE.txt). [Emoji data](https://github.com/iamcal/emoji-data) is credited in [emoji-data-LICENSE.txt](emoji-data-LICENSE.txt).

The Apple emoji artwork is © Apple Inc. The source collection identifies the artwork as unavailable for commercial use. The code license does not grant rights to the Apple artwork. This community modification is unaffiliated with the original maintainers, Apple, WhatsApp and Meta.
