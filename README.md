# ZapFast · iOS-style emoji for Windows

This community edition of [ZapFast 0.22.2](https://github.com/crmne/zapfast/tree/v0.22.2) lets you bundle a compatible color emoji font at build time. The setting affects only the desktop client. WhatsApp messages remain standard Unicode text.

![Example with a custom font](Emoji-Preview.png)

The preview shows a custom Apple-style build. A clean checkout uses the included Noto Color Emoji font. The public source tree excludes the custom font and Windows binary.

## Build from source

1. Install Rust with rustup and the [platform prerequisites](https://zapfast.rocks/getting-started/).
2. Clone this repository and enter the project directory.

```sh
git clone https://github.com/Ahmedbasheer230/ZapFast-iOS-Emoji.git
cd ZapFast-iOS-Emoji
```

3. Optionally place a compatible color emoji font you have permission to use at `assets/fonts/ChatEmoji.ttf`. Use a CBDT/CBLC font covering the emoji listed by ZapFast. This path is ignored by Git. Remove it and rebuild to restore Noto.
4. Run the focused tests and build the application.

```sh
cargo test --locked --lib emoji::tests
cargo build --locked --release
```

The Windows executable is written to `target/release/zapfast.exe`. To preview the interface with sample data, run `cargo run --locked --features demo -- --demo`.

## What changed

[build.rs](build.rs) chooses the font. [src/emoji.rs](src/emoji.rs) uses the bundled renderer so the platform font cannot override it. [emoji.patch](emoji.patch) contains these source changes against [the pinned upstream commit](https://github.com/crmne/zapfast/commit/a9992c0363156f2b07de5bf7ff0e125dd617f9b5). The upstream workflows are preserved as [inactive reference files](.github/upstream-workflows). See the [original README](README-upstream.md), [demo guide](DEMO.md) and [packaging guide](PACKAGING.md).

## Credits

ZapFast by Carmine Paolino is distributed under the [MIT license](LICENSE). See [third-party notices](THIRD-PARTY-NOTICES.md), [Noto license](assets/fonts/NotoColorEmoji-LICENSE.txt) and [emoji data license](emoji-data-LICENSE.txt). Preview artwork © Apple Inc. via [emoji-data](https://github.com/iamcal/emoji-data). The code license does not cover the artwork.

This project is unofficial and unaffiliated with the upstream maintainers, Apple, WhatsApp or Meta. Using an unofficial WhatsApp client can put your account at risk.
