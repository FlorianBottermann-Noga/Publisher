# Drittanbieter

SlowAutomatics Publisher verwendet die folgenden Bestandteile Dritter. Alle stehen unter
freizügigen Lizenzen (AGENTS.md Regel 9). Ihre Lizenztexte mit den Urhebervermerken liegen jedem
Paket als `LIZENZTEXTE.txt` bei (werkzeuge/lizenztexte.py). Wo ein Paket mehrere Lizenzen zur Wahl
stellt („A OR B“), gilt eine freizügige davon.

Erzeugt mit `werkzeuge/drittanbieter.sh` aus Cargo.lock; die CI prüft, dass diese Datei dazu passt.

## Web-Engine des Systems

Die Werkstatt zeigt ihre Oberfläche mit der Web-Engine, die das System mitbringt. Sie wird
genutzt, aber nie mitgeliefert; unter Linux gibt es deshalb kein AppImage.

| System | Web-Engine | Lizenz | Herkunft |
|---|---|---|---|
| Windows | Microsoft Edge WebView2 (Teil von Windows 10 und 11) | Lizenz von Microsoft (Teil des Systems) | https://developer.microsoft.com/microsoft-edge/webview2/ |
| macOS | WKWebView (WebKit, Teil von macOS) | Lizenz von Apple (Teil des Systems) | https://developer.apple.com/documentation/webkit/wkwebview |
| Linux | WebKitGTK 4.1 mit GTK 3 (Pakete der Distribution) | LGPL-2.1-or-later und BSD-2-Clause (WebKitGTK), LGPL-2.1-or-later (GTK); dynamisch gebunden, nicht mitgeliefert | https://webkitgtk.org |

## Mitgebauter Quellcode

| Bestandteil | Lizenz | Herkunft |
|---|---|---|
| SQLite (Amalgamation aus libsqlite3-sys 0.40.0, über sqlx mit `sqlite`) | Public Domain (AGENTS.md Regel 9: allein für SQLite zugelassen) | https://sqlite.org/copyright.html |

## Schriften und Symbole

Der Lizenztext liegt jeweils im genannten Ordner. Die Symbole der Oberfläche zeichnet Publisher selbst (oberflaeche/gemeinsam/symbole.js, nach SlowAutomatics Alias, gleicher Rechteinhaber).

| Bestandteil | Ort im Repository | Lizenz | Herkunft |
|---|---|---|---|
| Source Serif 4 | oberflaeche/gemeinsam/schriften/ | OFL-1.1 (nur Schrift) | https://github.com/adobe-fonts/source-serif |
| Source Serif 4, statische Schnitte (Seitenansicht, Druck und PDF; eingebettet in Word-Dokumente) | oberflaeche/gemeinsam/schriften/dokument/ | OFL-1.1 (nur Schrift) | https://github.com/adobe-fonts/source-serif |
| Phosphor Icons 2.1 (Umrisse der Netzwerke in der Website, src/website/sozial.rs) | oberflaeche/gemeinsam/phosphor/ | MIT | https://github.com/phosphor-icons/core |

Wählbar für die Website (Website › Aussehen › Farben und Schrift), alle unter OFL-1.1. Dateien und
Lizenztexte (`LIZENZ-<kennung>.txt`) liegen in oberflaeche/gemeinsam/schriften/, unverändert aus den
Paketen von Fontsource (https://fontsource.org), das sie von Google Fonts übernimmt. Weder Publisher
noch eine Website lädt sie von dort.

| Schrift | Urhebervermerk | Paket |
|---|---|---|
| Inter | Copyright 2020 The Inter Project Authors (https://github.com/rsms/inter) | @fontsource-variable/inter 6.0.2 |
| DM Sans | Copyright 2014 The DM Sans Project Authors (https://github.com/googlefonts/dm-fonts) | @fontsource-variable/dm-sans 6.0.2 |
| Figtree | Copyright 2022 The Figtree Project Authors (https://github.com/erikdkennedy/figtree) | @fontsource-variable/figtree 6.0.1 |
| Hanken Grotesk | Copyright 2021 The Hanken Grotesk Project Authors (https://github.com/marcologous/hanken-grotesk) | @fontsource-variable/hanken-grotesk 6.0.2 |
| Instrument Sans | Copyright 2022 The Instrument Sans Project Authors (https://github.com/Instrument/instrument-sans) | @fontsource-variable/instrument-sans 6.0.1 |
| Montserrat | Copyright 2024 The Montserrat.Git Project Authors (https://github.com/JulietaUla/Montserrat.git) | @fontsource-variable/montserrat 6.0.2 |
| Nunito Sans | Copyright 2016 The Nunito Sans Project Authors (https://github.com/Fonthausen/NunitoSans) | @fontsource-variable/nunito-sans 6.0.2 |
| Open Sans | Copyright 2020 The Open Sans Project Authors (https://github.com/googlefonts/opensans) | @fontsource-variable/open-sans 6.0.2 |
| Work Sans | Copyright 2019 The Work Sans Project Authors (https://github.com/weiweihuanghuang/Work-Sans) | @fontsource-variable/work-sans 6.0.2 |
| Atkinson Hyperlegible Next | Copyright 2020-2024 The Atkinson Hyperlegible Next Project Authors (https://github.com/googlefonts/atkinson-hyperlegible-next) | @fontsource-variable/atkinson-hyperlegible-next 6.0.1 |
| Literata | Copyright 2017 The Literata Project Authors (https://github.com/googlefonts/literata) | @fontsource-variable/literata 6.0.3 |
| Newsreader | Copyright 2020 The Newsreader Project Authors (http://github.com/productiontype/Newsreader) | @fontsource-variable/newsreader 6.0.3 |
| EB Garamond | Copyright 2017 The EB Garamond Project Authors (https://github.com/octaviopardo/EBGaramond12) | @fontsource-variable/eb-garamond 6.0.2 |
| Vollkorn | Copyright 2017 The Vollkorn Project Authors (https://github.com/FAlthausen/Vollkorn-Typeface) | @fontsource-variable/vollkorn 6.0.2 |
| Libre Caslon Text | Copyright 2018 The Libre Caslon Text Project Authors (https://github.com/thundernixon/Libre-Caslon) | @fontsource-variable/libre-caslon-text 6.0.1 |
| Aleo | Copyright 2018 The Aleo Project Authors (https://github.com/AlessioLaiso/aleo) | @fontsource-variable/aleo 6.0.2 |
| Fraunces | Copyright 2018 The Fraunces Project Authors (https://github.com/undercasetype/Fraunces) | @fontsource-variable/fraunces 6.0.3 |
| Playfair | Copyright 2005 The Playfair Project Authors (https://github.com/googlefonts/Playfair) | @fontsource-variable/playfair 6.0.3 |
| Cormorant Garamond | Copyright 2015 the Cormorant Project Authors (github.com/CatharsisFonts/Cormorant) | @fontsource-variable/cormorant-garamond 6.0.2 |
| Bodoni Moda | Copyright 2020 The Bodoni Moda Project Authors (https://github.com/indestructible-type/Bodoni) | @fontsource-variable/bodoni-moda 6.0.1 |
| Space Grotesk | Copyright 2020 The Space Grotesk Project Authors (https://github.com/floriankarsten/space-grotesk) | @fontsource-variable/space-grotesk 6.0.2 |
| Bricolage Grotesque | Copyright 2022 The Bricolage Grotesque Project Authors (https://github.com/ateliertriay/bricolage) | @fontsource-variable/bricolage-grotesque 6.0.3 |

## Lizenzen im Überblick

Welche Lizenz für ein Rust-Paket gilt: Stellt es mehrere zur Wahl („A OR B“), die erste
freizügige aus MIT, Apache-2.0, BSD, ISC, Zlib; verlangt es mehrere („A AND B“), alle. MPL-2.0
gilt dateiweise für unveränderte Dateien (AGENTS.md Regel 9). Dazu kommen die Lizenzen der
Bestandteile oben: Public Domain (SQLite) und OFL-1.1 (nur die Schriften).

| Lizenz | Rust-Pakete | darunter |
|---|---|---|
| MIT | 477 | (viele) |
| Unicode-3.0 | 21 | (viele) |
| Apache-2.0 | 14 | (viele) |
| BSD-3-Clause | 6 | curve25519-dalek, ed25519-dalek, encoding_rs, matchit, subtle, x25519-dalek |
| MPL-2.0 | 5 | cssparser, cssparser-macros, dtoa-short, option-ext, selectors |
| ISC | 4 | libloading, ring, rustls-webpki, untrusted |
| Zlib | 2 | foldhash, zlib-rs |

Nur zur Wahl angeboten und deshalb nicht geltend: 0BSD (adler2); Apache-2.0 WITH LLVM-exception (blake3, linux-raw-sys, rustix); BSD-2-Clause (zerocopy); BSL-1.0 (ryu, whoami); CC0-1.0 (blake3, constant_time_eq, dunce); GPL-2.0-only (self_cell); MIT-0 (constant_time_eq, dunce); Unlicense (aho-corasick, byteorder, jiff, jiff-core, jiff-tzdb, jiff-tzdb-platform, memchr, same-file, walkdir, winapi-util).

## Rust-Bibliotheken der Werkstatt (574)

„Systeme“ nennt, wo ein Paket mitkommt: alle, oder nur unter Windows, macOS oder Linux.

| Paket | Fassung | Lizenz | Systeme | Quelle |
|---|---|---|---|---|
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | alle | https://github.com/oyvindln/adler2 |
| aead | 0.5.2 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/traits |
| aead | 0.6.1 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/traits |
| aes | 0.8.4 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/block-ciphers |
| aes | 0.9.4 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/block-ciphers |
| aes-gcm | 0.10.3 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/AEADs |
| aes-gcm | 0.11.1 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/AEADs |
| age | 0.11.5 | MIT OR Apache-2.0 | alle | https://github.com/str4d/rage |
| age-core | 0.11.0 | MIT OR Apache-2.0 | alle | https://github.com/str4d/rage |
| aho-corasick | 1.1.5 | Unlicense OR MIT | alle | https://github.com/BurntSushi/aho-corasick |
| allocator-api2 | 0.2.22 | MIT OR Apache-2.0 | alle | https://github.com/zakarumych/allocator-api2 |
| anyhow | 1.0.105 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/anyhow |
| apple-native-keyring-store | 1.0.3 | MIT OR Apache-2.0 | macOS | https://github.com/open-source-cooperative/apple-native-keyring-store.git |
| arc-swap | 1.9.5 | MIT OR Apache-2.0 | alle | https://github.com/vorner/arc-swap |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 | alle | https://github.com/bluss/arrayvec |
| async-channel | 2.5.0 | Apache-2.0 OR MIT | Linux | https://github.com/smol-rs/async-channel |
| async-trait | 0.1.92 | MIT OR Apache-2.0 | Linux | https://github.com/dtolnay/async-trait |
| atk | 0.19.0 | MIT | Linux | https://github.com/gtk-rs/gtk3-rs |
| atk-sys | 0.19.0 | MIT | Linux | https://github.com/gtk-rs/gtk3-rs |
| atoi | 2.0.0 | MIT | alle | https://github.com/pacman82/atoi-rs |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | alle | https://github.com/smol-rs/atomic-waker |
| axum | 0.8.9 | MIT | alle | https://github.com/tokio-rs/axum |
| axum-core | 0.5.6 | MIT | alle | https://github.com/tokio-rs/axum |
| base16ct | 1.0.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/formats |
| base64 | 0.21.7 | MIT OR Apache-2.0 | alle | https://github.com/marshallpierce/rust-base64 |
| base64 | 0.22.1 | MIT OR Apache-2.0 | alle | https://github.com/marshallpierce/rust-base64 |
| base64 | 0.23.1 | MIT OR Apache-2.0 | alle | https://github.com/marshallpierce/rust-base64 |
| base64ct | 1.8.3 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/formats |
| basic-toml | 0.1.10 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/basic-toml |
| bcrypt | 0.17.1 | MIT | alle | https://github.com/Keats/rust-bcrypt |
| bech32 | 0.9.1 | MIT | alle | https://github.com/rust-bitcoin/rust-bech32 |
| bit-set | 0.11.1 | Apache-2.0 OR MIT | alle | https://github.com/contain-rs/bit-vec |
| bit-vec | 0.10.2 | Apache-2.0 OR MIT | alle | https://github.com/contain-rs/bit-vec |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | alle | https://github.com/bitflags/bitflags |
| blake2 | 0.10.6 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/hashes |
| blake3 | 1.8.9 | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception | alle | https://github.com/BLAKE3-team/BLAKE3 |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/utils |
| block-buffer | 0.12.1 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/utils |
| block-padding | 0.4.2 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/utils |
| block2 | 0.6.2 | MIT | macOS | https://github.com/madsmtm/objc2 |
| blowfish | 0.9.1 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/block-ciphers |
| bs58 | 0.5.1 | MIT/Apache-2.0 | alle | https://github.com/Nullus157/bs58-rs |
| byteorder | 1.5.1 | Unlicense OR MIT | alle | https://github.com/BurntSushi/byteorder |
| bytes | 1.12.2 | MIT | alle | https://github.com/tokio-rs/bytes |
| cairo-rs | 0.22.11 | MIT | Linux | https://github.com/gtk-rs/gtk-rs-core |
| cairo-sys-rs | 0.22.9 | MIT | Linux | https://github.com/gtk-rs/gtk-rs-core |
| camino | 1.2.6 | MIT OR Apache-2.0 | alle | https://github.com/camino-rs/camino |
| cargo-platform | 0.3.3 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/cargo |
| cargo_metadata | 0.23.1 | MIT | alle | https://github.com/oli-obk/cargo_metadata |
| cbc | 0.2.1 | MIT OR Apache-2.0 | Linux | https://github.com/RustCrypto/block-modes |
| cfb | 0.14.0 | MIT | alle | https://github.com/mdsteele/rust-cfb |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/cfg-if |
| chacha20 | 0.10.2 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/stream-ciphers |
| chacha20 | 0.9.1 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/stream-ciphers |
| chacha20poly1305 | 0.10.1 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/AEADs/tree/master/chacha20poly1305 |
| chrono | 0.4.45 | MIT OR Apache-2.0 | alle | https://github.com/chronotope/chrono |
| cipher | 0.4.4 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/traits |
| cipher | 0.5.2 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/traits |
| cmov | 0.5.4 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/utils |
| concurrent-queue | 2.5.0 | Apache-2.0 OR MIT | Linux | https://github.com/smol-rs/concurrent-queue |
| const-oid | 0.10.3 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/formats |
| const-oid | 0.9.6 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/formats/tree/master/const-oid |
| constant_time_eq | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 | alle | https://codeberg.org/cesarb/constant_time_eq |
| cookie | 0.18.3 | MIT OR Apache-2.0 | alle | https://github.com/SergioBenitez/cookie-rs |
| cookie-factory | 0.3.3 | MIT | alle | https://github.com/rust-bakery/cookie-factory |
| core-foundation | 0.10.1 | MIT OR Apache-2.0 | macOS | https://github.com/servo/core-foundation-rs |
| core-foundation-sys | 0.8.7 | MIT OR Apache-2.0 | macOS | https://github.com/servo/core-foundation-rs |
| core-graphics | 0.25.0 | MIT OR Apache-2.0 | macOS | https://github.com/servo/core-foundation-rs |
| core-graphics-types | 0.2.0 | MIT OR Apache-2.0 | macOS | https://github.com/servo/core-foundation-rs |
| core_detect | 1.0.0 | MIT/Apache-2.0 | alle | https://github.com/thomcc/core_detect |
| cpubits | 0.1.1 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/utils |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/utils |
| cpufeatures | 0.3.1 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/utils |
| crc | 3.4.0 | MIT OR Apache-2.0 | alle | https://github.com/mrhooray/crc-rs.git |
| crc-catalog | 2.5.0 | MIT OR Apache-2.0 | alle | https://github.com/akhilles/crc-catalog.git |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | alle | https://github.com/srijs/rust-crc32fast |
| crossbeam-channel | 0.5.17 | MIT OR Apache-2.0 | alle | https://github.com/crossbeam-rs/crossbeam |
| crossbeam-queue | 0.3.14 | MIT OR Apache-2.0 | alle | https://github.com/crossbeam-rs/crossbeam |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | alle | https://github.com/crossbeam-rs/crossbeam |
| crypto-bigint | 0.7.11 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/crypto-bigint |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/traits |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/traits |
| crypto-primes | 0.7.2 | Apache-2.0 OR MIT | alle | https://github.com/entropyxyz/crypto-primes |
| crypto_box | 0.9.1 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/nacl-compat/tree/master/crypto_box |
| crypto_secretbox | 0.1.1 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/nacl-compat/tree/master/crypto_secretbox |
| cssparser | 0.38.0 | MPL-2.0 | alle | https://github.com/servo/rust-cssparser |
| cssparser-macros | 0.7.1 | MPL-2.0 | alle | https://github.com/servo/rust-cssparser |
| ctor | 1.0.14 | Apache-2.0 OR MIT | alle | https://github.com/mmastrac/linktime |
| ctr | 0.10.1 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/block-modes |
| ctr | 0.9.2 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/block-modes |
| ctutils | 0.4.8 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/utils |
| curve25519-dalek | 4.1.3 | BSD-3-Clause | alle | https://github.com/dalek-cryptography/curve25519-dalek/tree/main/curve25519-dalek |
| curve25519-dalek | 5.1.0 | BSD-3-Clause | alle | https://github.com/dalek-cryptography/curve25519-dalek/tree/main/curve25519-dalek |
| curve25519-dalek-derive | 0.1.1 | MIT/Apache-2.0 | alle | https://github.com/dalek-cryptography/curve25519-dalek |
| darling | 0.24.1 | MIT | alle | https://github.com/TedDriggs/darling |
| darling_core | 0.24.1 | MIT | alle | https://github.com/TedDriggs/darling |
| darling_macro | 0.24.1 | MIT | alle | https://github.com/TedDriggs/darling |
| dashmap | 6.2.1 | MIT | alle | https://github.com/xacrimon/dashmap |
| data-encoding | 2.11.1 | MIT | alle | https://github.com/ia0/data-encoding |
| delegate | 0.13.5 | MIT OR Apache-2.0 | alle | https://github.com/kobzol/rust-delegate |
| der | 0.7.10 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/formats/tree/master/der |
| der | 0.8.3 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/formats |
| deranged | 0.5.9 | MIT OR Apache-2.0 | alle | https://github.com/jhpratt/deranged |
| derive_more | 2.1.1 | MIT | alle | https://github.com/JelteF/derive_more |
| derive_more-impl | 2.1.1 | MIT | alle | https://github.com/JelteF/derive_more |
| des | 0.9.0 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/block-ciphers |
| digest | 0.10.7 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/traits |
| digest | 0.11.3 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/traits |
| dirs | 7.0.0 | MIT OR Apache-2.0 | alle | https://codeberg.org/dirs/dirs-rs |
| dirs-sys | 0.5.0 | MIT OR Apache-2.0 | alle | https://github.com/dirs-dev/dirs-sys-rs |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT | macOS | https://github.com/madsmtm/objc2 |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | alle | https://github.com/yaahc/displaydoc |
| dlopen2 | 0.8.2 | MIT | Linux | https://github.com/OpenByteDev/dlopen2 |
| dlopen2_derive | 0.4.3 | MIT | Linux | https://github.com/OpenByteDev/dlopen2 |
| dom_query | 0.30.0 | MIT | alle | https://github.com/niklak/dom_query |
| dotenvy | 0.15.7 | MIT | alle | https://github.com/allan2/dotenvy |
| dpi | 0.1.2 | Apache-2.0 AND MIT | alle | https://github.com/rust-windowing/winit |
| dtoa | 1.0.11 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/dtoa |
| dtoa-short | 0.3.5 | MPL-2.0 | alle | https://github.com/upsuper/dtoa-short |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 | alle | https://gitlab.com/kornelski/dunce |
| dyn-clone | 1.0.20 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/dyn-clone |
| ecdsa | 0.17.1 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/signatures |
| ed25519 | 2.2.3 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/signatures/tree/master/ed25519 |
| ed25519 | 3.0.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/signatures |
| ed25519-dalek | 2.2.0 | BSD-3-Clause | alle | https://github.com/dalek-cryptography/curve25519-dalek/tree/main/ed25519-dalek |
| ed25519-dalek | 3.0.0 | BSD-3-Clause | alle | https://github.com/dalek-cryptography/curve25519-dalek/tree/main/ed25519-dalek |
| either | 1.19.0 | MIT OR Apache-2.0 | alle | https://github.com/rayon-rs/either |
| elliptic-curve | 0.14.3 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/traits |
| embed_plist | 1.2.2 | MIT OR Apache-2.0 | macOS | https://github.com/nvzqz/embed-plist-rs |
| encoding_rs | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | alle | https://github.com/hsivonen/encoding_rs |
| endi | 1.1.1 | MIT | Linux | https://github.com/zeenix/endi |
| enum_dispatch | 0.3.13 | MIT OR Apache-2.0 | alle | https://gitlab.com/antonok/enum_dispatch |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | alle | https://github.com/indexmap-rs/equivalent |
| erased-serde | 0.4.11 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/erased-serde |
| errno | 0.3.15 | MIT OR Apache-2.0 | macOS, Linux | https://github.com/lambda-fairy/rust-errno |
| etcetera | 0.11.0 | MIT OR Apache-2.0 | Windows | https://github.com/lunacookies/etcetera |
| event-listener | 5.4.2 | Apache-2.0 OR MIT | alle | https://github.com/smol-rs/event-listener |
| event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT | Linux | https://github.com/smol-rs/event-listener-strategy |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | alle | https://github.com/smol-rs/fastrand |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | alle | https://github.com/image-rs/fdeflate |
| ff | 0.14.0 | MIT/Apache-2.0 | alle | https://github.com/zkcrypto/ff |
| field-offset | 0.3.8 | MIT OR Apache-2.0 | Linux | https://github.com/Diggsey/rust-field-offset |
| filetime | 0.2.30 | MIT/Apache-2.0 | alle | https://github.com/alexcrichton/filetime |
| find-crate | 0.6.3 | Apache-2.0 OR MIT | alle | https://github.com/taiki-e/find-crate |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/flate2-rs |
| fluent | 0.16.1 | Apache-2.0 OR MIT | alle | https://github.com/projectfluent/fluent-rs |
| fluent-bundle | 0.15.3 | Apache-2.0 OR MIT | alle | https://github.com/projectfluent/fluent-rs |
| fluent-langneg | 0.13.1 | Apache-2.0 OR MIT | alle | https://github.com/projectfluent/fluent-langneg-rs |
| fluent-syntax | 0.11.1 | Apache-2.0 OR MIT | alle | https://github.com/projectfluent/fluent-rs |
| flume | 0.12.0 | Apache-2.0/MIT | alle | https://github.com/zesterer/flume |
| fnv | 1.0.7 | Apache-2.0 / MIT | alle | https://github.com/servo/rust-fnv |
| foldhash | 0.2.0 | Zlib | alle | https://github.com/orlp/foldhash |
| foreign-types | 0.5.0 | MIT/Apache-2.0 | macOS | https://github.com/sfackler/foreign-types |
| foreign-types-macros | 0.2.4 | MIT/Apache-2.0 | macOS | https://github.com/sfackler/foreign-types |
| foreign-types-shared | 0.3.1 | MIT/Apache-2.0 | macOS | https://github.com/sfackler/foreign-types |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 | alle | https://github.com/servo/rust-url |
| futures | 0.3.34 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/futures-rs |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/futures-rs |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/futures-rs |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/futures-rs |
| futures-intrusive | 0.5.0 | MIT OR Apache-2.0 | alle | https://github.com/Matthias247/futures-intrusive |
| futures-io | 0.3.34 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/futures-rs |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/futures-rs |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/futures-rs |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/futures-rs |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/futures-rs |
| gdk | 0.19.0 | MIT | Linux | https://github.com/gtk-rs/gtk3-rs |
| gdk-pixbuf | 0.22.11 | MIT | Linux | https://github.com/gtk-rs/gtk-rs-core |
| gdk-pixbuf-sys | 0.22.9 | MIT | Linux | https://github.com/gtk-rs/gtk-rs-core |
| gdk-sys | 0.19.0 | MIT | Linux | https://github.com/gtk-rs/gtk3-rs |
| gdkwayland-sys | 0.19.0 | MIT | Linux | https://github.com/gtk-rs/gtk3-rs |
| gdkx11 | 0.19.0 | MIT | Linux | https://github.com/gtk-rs/gtk3-rs |
| gdkx11-sys | 0.19.0 | MIT | Linux | https://github.com/gtk-rs/gtk3-rs |
| generic-array | 0.14.7 | MIT | alle | https://github.com/fizyk20/generic-array.git |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | alle | https://github.com/rust-random/getrandom |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | alle | https://github.com/rust-random/getrandom |
| getrandom | 0.4.3 | MIT OR Apache-2.0 | alle | https://github.com/rust-random/getrandom |
| ghash | 0.5.1 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/universal-hashes |
| ghash | 0.6.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/universal-hashes |
| gio | 0.22.11 | MIT | Linux | https://github.com/gtk-rs/gtk-rs-core |
| gio-sys | 0.22.11 | MIT | Linux | https://github.com/gtk-rs/gtk-rs-core |
| glib | 0.22.11 | MIT | Linux | https://github.com/gtk-rs/gtk-rs-core |
| glib-macros | 0.22.11 | MIT | Linux | https://github.com/gtk-rs/gtk-rs-core |
| glib-sys | 0.22.11 | MIT | Linux | https://github.com/gtk-rs/gtk-rs-core |
| glob | 0.3.4 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/glob |
| gobject-sys | 0.22.9 | MIT | Linux | https://github.com/gtk-rs/gtk-rs-core |
| group | 0.14.0 | MIT/Apache-2.0 | alle | https://github.com/zkcrypto/group |
| gtk | 0.19.0 | MIT | Linux | https://github.com/gtk-rs/gtk3-rs |
| gtk-sys | 0.19.0 | MIT | Linux | https://github.com/gtk-rs/gtk3-rs |
| gtk3-macros | 0.19.0 | MIT | Linux | https://github.com/gtk-rs/gtk3-rs |
| hashbrown | 0.12.3 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/hashbrown |
| hashbrown | 0.14.5 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/hashbrown |
| hashbrown | 0.16.1 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/hashbrown |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/hashbrown |
| hashlink | 0.11.1 | MIT OR Apache-2.0 | alle | https://github.com/djc/hashlink |
| heck | 0.5.0 | MIT OR Apache-2.0 | alle | https://github.com/withoutboats/heck |
| hex | 0.4.3 | MIT OR Apache-2.0 | alle | https://github.com/KokaKiwi/rust-hex |
| hex-literal | 1.1.0 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/utils |
| hkdf | 0.12.4 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/KDFs/ |
| hkdf | 0.13.0 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/KDFs/ |
| hmac | 0.12.1 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/MACs |
| hmac | 0.13.0 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/MACs |
| html5ever | 0.40.1 | MIT OR Apache-2.0 | alle | https://github.com/servo/html5ever |
| http | 1.6.0 | MIT OR Apache-2.0 | alle | https://github.com/hyperium/http |
| http-body | 1.1.0 | MIT | alle | https://github.com/hyperium/http-body |
| http-body-util | 0.1.5 | MIT | alle | https://github.com/hyperium/http-body |
| httparse | 1.10.1 | MIT OR Apache-2.0 | alle | https://github.com/seanmonstar/httparse |
| httpdate | 1.0.3 | MIT OR Apache-2.0 | alle | https://github.com/pyfisch/httpdate |
| hybrid-array | 0.4.15 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/hybrid-array |
| hyper | 1.13.0 | MIT | alle | https://github.com/hyperium/hyper |
| hyper-rustls | 0.27.10 | Apache-2.0 OR ISC OR MIT | alle | https://github.com/rustls/hyper-rustls |
| hyper-util | 0.1.21 | MIT | alle | https://github.com/hyperium/hyper-util |
| i18n-config | 0.4.8 | MIT | alle | https://github.com/kellpossible/cargo-i18n/tree/master/i18n-config |
| i18n-embed | 0.15.4 | MIT | alle | https://github.com/kellpossible/cargo-i18n/tree/master/i18n-embed |
| i18n-embed-fl | 0.9.4 | MIT | alle | https://github.com/kellpossible/cargo-i18n/tree/master/i18n-embed-fl |
| i18n-embed-impl | 0.8.4 | MIT | alle | https://github.com/kellpossible/cargo-i18n/tree/master/i18n-embed |
| iana-time-zone | 0.1.65 | MIT OR Apache-2.0 | macOS, Linux | https://github.com/strawlab/iana-time-zone |
| ico | 0.6.0 | MIT | alle | https://github.com/mdsteele/rust-ico |
| icu_collections | 2.4.0 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| icu_locale_core | 2.4.0 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| icu_normalizer | 2.4.0 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| icu_properties | 2.4.0 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| icu_properties_data | 2.4.0 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| icu_provider | 2.4.0 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| ident_case | 1.0.1 | MIT/Apache-2.0 | alle | https://github.com/TedDriggs/ident_case |
| idna | 1.1.0 | MIT OR Apache-2.0 | alle | https://github.com/servo/rust-url/ |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | alle | https://github.com/hsivonen/idna_adapter |
| indexmap | 1.9.3 | Apache-2.0 OR MIT | alle | https://github.com/bluss/indexmap |
| indexmap | 2.14.2 | Apache-2.0 OR MIT | alle | https://github.com/indexmap-rs/indexmap |
| infer | 0.22.0 | MIT | alle | https://github.com/bojand/infer |
| inout | 0.1.4 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/utils |
| inout | 0.2.6 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/utils |
| intl-memoizer | 0.5.3 | Apache-2.0 OR MIT | alle | https://github.com/projectfluent/fluent-rs |
| intl_pluralrules | 7.0.2 | Apache-2.0/MIT | alle | https://github.com/zbraniecki/pluralrules |
| io_tee | 0.1.1 | MIT OR Apache-2.0 | alle | https://github.com/TheOnlyMrCat/io_tee |
| ipnet | 2.12.3 | MIT OR Apache-2.0 | alle | https://github.com/krisprice/ipnet |
| itoa | 1.0.19 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/itoa |
| javascriptcore-rs | 2.1.0 | MIT | Linux | https://github.com/tauri-apps/javascriptcore-rs |
| javascriptcore-rs-sys | 2.1.0 | MIT | Linux | https://github.com/tauri-apps/javascriptcore-rs |
| jiff | 0.2.46 | Unlicense OR MIT | alle | https://github.com/BurntSushi/jiff |
| jiff | 1.1.0 | Unlicense OR MIT | alle | https://github.com/BurntSushi/jiff |
| jiff-core | 0.1.8 | Unlicense OR MIT | alle | https://github.com/BurntSushi/jiff |
| jiff-core | 1.1.0 | Unlicense OR MIT | alle | https://github.com/BurntSushi/jiff |
| jiff-tzdb | 0.1.10 | Unlicense OR MIT | Windows | https://github.com/BurntSushi/jiff |
| jiff-tzdb | 1.0.0 | Unlicense OR MIT | Windows | https://github.com/BurntSushi/jiff |
| jiff-tzdb-platform | 0.1.3 | Unlicense OR MIT | Windows | https://github.com/BurntSushi/jiff |
| jiff-tzdb-platform | 1.0.0 | Unlicense OR MIT | Windows | https://github.com/BurntSushi/jiff |
| json-patch | 5.0.0 | MIT/Apache-2.0 | alle | https://github.com/idubrov/json-patch |
| jsonptr | 0.8.2 | MIT OR Apache-2.0 | alle | https://github.com/chanced/jsonptr |
| keccak | 0.2.2 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/sponges |
| kem | 0.3.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/traits |
| keyboard-types | 0.8.3 | MIT OR Apache-2.0 | alle | https://github.com/rust-windowing/keyboard-types |
| keyring-core | 1.1.0 | MIT OR Apache-2.0 | alle | https://github.com/open-source-cooperative/keyring-core.git |
| lazy_static | 1.5.1 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang-nursery/lazy-static.rs |
| libappindicator | 0.10.0 | Apache-2.0 OR MIT | Linux |  |
| libappindicator-sys | 0.10.0 | Apache-2.0 OR MIT | Linux |  |
| libc | 0.2.191 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/libc |
| libloading | 0.9.1 | ISC | Linux | https://github.com/nagisa/rust_libloading/ |
| libsqlite3-sys | 0.40.0 | MIT | alle | https://github.com/rusqlite/rusqlite |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Linux | https://github.com/sunfishcode/linux-raw-sys |
| litemap | 0.8.3 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | alle | https://github.com/Amanieu/parking_lot |
| log | 0.4.35 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/log |
| markup5ever | 0.40.0 | MIT OR Apache-2.0 | alle | https://github.com/servo/html5ever |
| matchers | 0.2.0 | MIT | alle | https://github.com/hawkw/matchers |
| matchit | 0.8.4 | MIT AND BSD-3-Clause | alle | https://github.com/ibraheemdev/matchit |
| md-5 | 0.11.0 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/hashes |
| memchr | 2.8.3 | Unlicense OR MIT | alle | https://github.com/BurntSushi/memchr |
| memoffset | 0.9.1 | MIT | Linux | https://github.com/Gilnaa/memoffset |
| mime | 0.3.18 | MIT OR Apache-2.0 | alle | https://github.com/hyperium/mime |
| mime_guess | 2.0.5 | MIT | alle | https://github.com/abonander/mime_guess |
| minimal-lexical | 0.2.1 | MIT/Apache-2.0 | alle | https://github.com/Alexhuszagh/minimal-lexical |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | alle | https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | alle | https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide |
| mio | 1.2.5 | MIT | alle | https://github.com/tokio-rs/mio |
| ml-dsa | 0.1.2 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/signatures |
| ml-kem | 0.3.4 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/KEMs |
| module-lattice | 0.2.4 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/KEMs |
| muda | 0.22.1 | Apache-2.0 OR MIT | alle | https://github.com/tauri-apps/muda |
| multer | 3.1.0 | MIT | alle | https://github.com/rwf2/multer |
| multiversion_no_op | 1.0.0 | Apache-2.0 OR MIT | alle | https://github.com/hsivonen/multiversion_no_op |
| new_debug_unreachable | 1.0.6 | MIT | alle | https://github.com/mbrubeck/rust-debug-unreachable |
| nix | 0.31.4 | MIT | macOS, Linux | https://github.com/nix-rust/nix |
| nom | 7.1.3 | MIT | alle | https://github.com/Geal/nom |
| nu-ansi-term | 0.50.3 | MIT | alle | https://github.com/nushell/nu-ansi-term |
| num | 0.4.3 | MIT OR Apache-2.0 | Linux | https://github.com/rust-num/num |
| num-bigint | 0.4.8 | MIT OR Apache-2.0 | Linux | https://github.com/rust-num/num-bigint |
| num-complex | 0.4.6 | MIT OR Apache-2.0 | Linux | https://github.com/rust-num/num-complex |
| num-conv | 0.2.2 | MIT OR Apache-2.0 | alle | https://github.com/jhpratt/num-conv |
| num-integer | 0.1.47 | MIT OR Apache-2.0 | Linux | https://github.com/rust-num/num-integer |
| num-iter | 0.1.46 | MIT OR Apache-2.0 | Linux | https://github.com/rust-num/num-iter |
| num-rational | 0.4.2 | MIT OR Apache-2.0 | Linux | https://github.com/rust-num/num-rational |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | alle | https://github.com/rust-num/num-traits |
| objc2 | 0.6.5 | MIT | macOS | https://github.com/madsmtm/objc2 |
| objc2-app-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | macOS | https://github.com/madsmtm/objc2 |
| objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT | macOS | https://github.com/madsmtm/objc2 |
| objc2-core-graphics | 0.3.2 | Zlib OR Apache-2.0 OR MIT | macOS | https://github.com/madsmtm/objc2 |
| objc2-encode | 4.1.0 | MIT | macOS | https://github.com/madsmtm/objc2 |
| objc2-exception-helper | 0.1.1 | Zlib OR Apache-2.0 OR MIT | macOS | https://github.com/madsmtm/objc2 |
| objc2-foundation | 0.3.2 | MIT | macOS | https://github.com/madsmtm/objc2 |
| objc2-io-surface | 0.3.2 | Zlib OR Apache-2.0 OR MIT | macOS | https://github.com/madsmtm/objc2 |
| objc2-quartz-core | 0.3.2 | Zlib OR Apache-2.0 OR MIT | macOS | https://github.com/madsmtm/objc2 |
| objc2-system-configuration | 0.3.2 | Zlib OR Apache-2.0 OR MIT | macOS | https://github.com/madsmtm/objc2 |
| objc2-uniform-type-identifiers | 0.3.2 | Zlib OR Apache-2.0 OR MIT | macOS | https://github.com/madsmtm/objc2 |
| objc2-web-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | macOS | https://github.com/madsmtm/objc2 |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | alle | https://github.com/matklad/once_cell |
| opaque-debug | 0.3.1 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/utils |
| openssl-probe | 0.2.2 | MIT OR Apache-2.0 | Linux | https://github.com/rustls/openssl-probe |
| option-ext | 0.2.0 | MPL-2.0 | alle | https://github.com/soc/option-ext.git |
| ordered-stream | 0.2.0 | MIT OR Apache-2.0 | Linux | https://github.com/danieldg/ordered-stream |
| p256 | 0.14.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/elliptic-curves |
| p384 | 0.14.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/elliptic-curves |
| p521 | 0.14.1 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/elliptic-curves |
| pageant | 0.2.5 | Apache-2.0 | Windows | https://github.com/warp-tech/russh |
| pango | 0.22.9 | MIT | Linux | https://github.com/gtk-rs/gtk-rs-core |
| pango-sys | 0.22.11 | MIT | Linux | https://github.com/gtk-rs/gtk-rs-core |
| parking | 2.2.1 | Apache-2.0 OR MIT | alle | https://github.com/smol-rs/parking |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | alle | https://github.com/Amanieu/parking_lot |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | alle | https://github.com/Amanieu/parking_lot |
| pbkdf2 | 0.12.2 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/password-hashes/tree/master/pbkdf2 |
| pem-rfc7468 | 1.0.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/formats |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | alle | https://github.com/servo/rust-url/ |
| phf | 0.14.0 | MIT | alle | https://github.com/rust-phf/rust-phf |
| phf_generator | 0.14.0 | MIT | alle | https://github.com/rust-phf/rust-phf |
| phf_macros | 0.14.0 | MIT | alle | https://github.com/rust-phf/rust-phf |
| phf_shared | 0.14.0 | MIT | alle | https://github.com/rust-phf/rust-phf |
| pin-project | 1.2.0 | Apache-2.0 OR MIT | alle | https://github.com/taiki-e/pin-project |
| pin-project-internal | 1.2.0 | Apache-2.0 OR MIT | alle | https://github.com/taiki-e/pin-project |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | alle | https://github.com/taiki-e/pin-project-lite |
| pkcs1 | 0.8.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/formats |
| pkcs8 | 0.10.2 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/formats/tree/master/pkcs8 |
| pkcs8 | 0.11.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/formats |
| plist | 1.10.5 | MIT | alle | https://github.com/ebarnard/rust-plist/ |
| png | 0.18.1 | MIT OR Apache-2.0 | alle | https://github.com/image-rs/image-png |
| poly1305 | 0.8.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/universal-hashes |
| poly1305 | 0.9.1 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/universal-hashes |
| polyval | 0.6.2 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/universal-hashes |
| polyval | 0.7.3 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/universal-hashes |
| potential_utf | 0.1.6 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| powerfmt | 0.2.1 | MIT OR Apache-2.0 | alle | https://github.com/jhpratt/powerfmt |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 | alle | https://github.com/cryptocorrosion/cryptocorrosion |
| precomputed-hash | 0.1.1 | MIT | alle | https://github.com/emilio/precomputed-hash |
| primefield | 0.14.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/elliptic-curves |
| primeorder | 0.14.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/elliptic-curves |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | Linux | https://github.com/bkchr/proc-macro-crate |
| proc-macro-error-attr2 | 2.0.0 | MIT OR Apache-2.0 | alle | https://github.com/GnomedDev/proc-macro-error-2 |
| proc-macro-error2 | 2.0.1 | MIT OR Apache-2.0 | alle | https://github.com/GnomedDev/proc-macro-error-2 |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/proc-macro2 |
| quick-xml | 0.42.0 | MIT | alle | https://github.com/tafia/quick-xml |
| quote | 1.0.47 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/quote |
| rand | 0.10.4 | MIT OR Apache-2.0 | alle | https://github.com/rust-random/rand |
| rand | 0.8.8 | MIT OR Apache-2.0 | alle | https://github.com/rust-random/rand |
| rand_chacha | 0.3.1 | MIT OR Apache-2.0 | alle | https://github.com/rust-random/rand |
| rand_core | 0.10.1 | MIT OR Apache-2.0 | alle | https://github.com/rust-random/rand_core |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | alle | https://github.com/rust-random/rand |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | alle | https://github.com/rust-windowing/raw-window-handle |
| ref-cast | 1.0.27 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/ref-cast |
| ref-cast-impl | 1.0.27 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/ref-cast |
| regex | 1.13.2 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/regex |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/regex |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/regex |
| reqwest | 0.13.5 | MIT OR Apache-2.0 | alle | https://github.com/seanmonstar/reqwest |
| rfc6979 | 0.6.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/signatures |
| rfd | 0.18.0 | MIT | alle | https://github.com/PolyMeilex/rfd |
| ring | 0.17.14 | Apache-2.0 AND ISC | alle | https://github.com/briansmith/ring |
| rsa | 0.10.0 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/RSA |
| russh | 0.66.0 | Apache-2.0 | alle | https://github.com/warp-tech/russh |
| russh-cryptovec | 0.66.0 | Apache-2.0 | alle | https://github.com/warp-tech/russh |
| russh-sftp | 4.0.0 | Apache-2.0 | alle | https://github.com/AspectUnk/russh-sftp |
| russh-util | 0.66.0 | Apache-2.0 | alle | https://github.com/warp-tech/russh |
| rust-embed | 8.14.0 | MIT | alle | https://pyrossh.dev/repos/rust-embed |
| rust-embed-impl | 8.14.0 | MIT | alle | https://pyrossh.dev/repos/rust-embed |
| rust-embed-utils | 8.14.0 | MIT | alle | https://pyrossh.dev/repos/rust-embed |
| rustc-hash | 1.1.0 | Apache-2.0/MIT | alle | https://github.com/rust-lang-nursery/rustc-hash |
| rustc-hash | 2.1.3 | Apache-2.0 OR MIT | alle | https://github.com/rust-lang/rustc-hash |
| rustix | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | macOS, Linux | https://github.com/bytecodealliance/rustix |
| rustls | 0.23.48 | Apache-2.0 OR ISC OR MIT | alle | https://github.com/rustls/rustls |
| rustls-native-certs | 0.8.5 | Apache-2.0 OR ISC OR MIT | Linux | https://github.com/rustls/rustls-native-certs |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 | alle | https://github.com/rustls/pki-types |
| rustls-platform-verifier | 0.7.1 | MIT OR Apache-2.0 | alle | https://github.com/rustls/rustls-platform-verifier |
| rustls-webpki | 0.103.17 | ISC | alle | https://github.com/rustls/webpki |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/rustversion |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 | alle | https://github.com/dtolnay/ryu |
| salsa20 | 0.10.2 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/stream-ciphers |
| same-file | 1.0.6 | Unlicense/MIT | alle | https://github.com/BurntSushi/same-file |
| schemars | 0.8.22 | MIT | alle | https://github.com/GREsau/schemars |
| schemars | 0.9.0 | MIT | alle | https://github.com/GREsau/schemars |
| schemars | 1.2.3 | MIT | alle | https://github.com/GREsau/schemars |
| schemars_derive | 0.8.22 | MIT | alle | https://github.com/GREsau/schemars |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | alle | https://github.com/bluss/scopeguard |
| scrypt | 0.11.0 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/password-hashes/tree/master/scrypt |
| sec1 | 0.8.1 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/formats |
| secrecy | 0.10.3 | Apache-2.0 OR MIT | alle | https://github.com/iqlusioninc/crates/tree/main/secrecy |
| secret-service | 6.0.0 | MIT OR Apache-2.0 | Linux | https://github.com/open-source-cooperative/secret-service-rs.git |
| security-framework | 3.7.0 | MIT OR Apache-2.0 | macOS | https://github.com/kornelski/rust-security-framework |
| security-framework-sys | 2.17.0 | MIT OR Apache-2.0 | macOS | https://github.com/kornelski/rust-security-framework |
| selectors | 0.41.0 | MPL-2.0 | alle | https://github.com/servo/stylo |
| self_cell | 0.10.3 | Apache-2.0 | alle | https://github.com/Voultapher/self_cell |
| self_cell | 1.3.0 | Apache-2.0 OR GPL-2.0-only | alle | https://github.com/Voultapher/self_cell |
| semver | 1.0.28 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/semver |
| serde | 1.0.230 | MIT OR Apache-2.0 | alle | https://github.com/serde-rs/serde |
| serde-untagged | 0.1.9 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/serde-untagged |
| serde_bytes | 0.11.19 | MIT OR Apache-2.0 | alle | https://github.com/serde-rs/bytes |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | alle | https://github.com/serde-rs/serde |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | alle | https://github.com/serde-rs/serde |
| serde_derive_internals | 0.29.1 | MIT OR Apache-2.0 | alle | https://github.com/serde-rs/serde |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | alle | https://github.com/serde-rs/json |
| serde_path_to_error | 0.1.20 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/path-to-error |
| serde_repr | 0.1.21 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/serde-repr |
| serde_spanned | 1.1.3 | MIT OR Apache-2.0 | alle | https://github.com/toml-rs/toml |
| serde_urlencoded | 0.7.1 | MIT/Apache-2.0 | alle | https://github.com/nox/serde_urlencoded |
| serde_with | 3.25.0 | MIT OR Apache-2.0 | alle | https://github.com/jonasbb/serde_with/ |
| serde_with_macros | 3.25.0 | MIT OR Apache-2.0 | alle | https://github.com/jonasbb/serde_with/ |
| serdect | 0.4.3 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/formats |
| serialize-to-javascript | 0.1.2 | MIT OR Apache-2.0 | alle | https://github.com/chippers/serialize-to-javascript |
| serialize-to-javascript-impl | 0.1.2 | MIT OR Apache-2.0 | alle | https://github.com/chippers/serialize-to-javascript |
| servo_arc | 0.5.0 | MIT OR Apache-2.0 | alle | https://github.com/servo/stylo |
| sha1 | 0.11.0 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/hashes |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/hashes |
| sha2 | 0.11.3 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/hashes |
| sha3 | 0.12.0 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/hashes |
| shake | 0.1.0 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/XOFs |
| sharded-slab | 0.1.7 | MIT | alle | https://github.com/hawkw/sharded-slab |
| signature | 2.2.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/traits/tree/master/signature |
| signature | 3.0.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/traits |
| simd-adler32 | 0.3.10 | MIT | alle | https://github.com/mcountryman/simd-adler32 |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 | alle | https://github.com/rusticstuff/simdutf8 |
| siphasher | 1.0.4 | MIT OR Apache-2.0 | alle | https://github.com/jedisct1/rust-siphash |
| slab | 0.4.12 | MIT | alle | https://github.com/tokio-rs/slab |
| smallvec | 1.16.6 | MIT OR Apache-2.0 | alle | https://github.com/smallvec/smallvec |
| socket2 | 0.6.5 | MIT OR Apache-2.0 | alle | https://github.com/rust-lang/socket2 |
| softbuffer | 0.4.8 | MIT OR Apache-2.0 | Windows | https://github.com/rust-windowing/softbuffer |
| soup3 | 0.9.0 | MIT | Linux | https://gitlab.gnome.org/World/Rust/soup3-rs |
| soup3-sys | 0.9.0 | MIT | Linux | https://gitlab.gnome.org/World/Rust/soup3-rs |
| spin | 0.9.9 | MIT | alle | https://github.com/mvdnes/spin-rs.git |
| spki | 0.7.3 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/formats/tree/master/spki |
| spki | 0.8.1 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/formats |
| sponge-cursor | 0.1.0 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/utils |
| sqlx | 0.9.1 | MIT OR Apache-2.0 | alle | https://github.com/launchbadge/sqlx |
| sqlx-core | 0.9.1 | MIT OR Apache-2.0 | alle | https://github.com/launchbadge/sqlx |
| sqlx-macros | 0.9.1 | MIT OR Apache-2.0 | alle | https://github.com/launchbadge/sqlx |
| sqlx-macros-core | 0.9.1 | MIT OR Apache-2.0 | alle | https://github.com/launchbadge/sqlx |
| sqlx-mysql | 0.9.1 | MIT OR Apache-2.0 | alle | https://github.com/launchbadge/sqlx |
| sqlx-postgres | 0.9.1 | MIT OR Apache-2.0 | alle | https://github.com/launchbadge/sqlx |
| sqlx-sqlite | 0.9.1 | MIT OR Apache-2.0 | alle | https://github.com/launchbadge/sqlx |
| ssh-cipher | 0.4.0-rc.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/SSH |
| ssh-encoding | 0.4.0-rc.2 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/SSH |
| ssh-key | 0.7.0-rc.13 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/SSH |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | alle | https://github.com/storyyeller/stable_deref_trait |
| string_cache | 0.11.0 | MIT OR Apache-2.0 | alle | https://github.com/servo/string-cache |
| stringprep | 0.1.5 | MIT/Apache-2.0 | alle | https://github.com/sfackler/rust-stringprep |
| strsim | 0.11.1 | MIT | alle | https://github.com/rapidfuzz/strsim-rs |
| subtle | 2.6.1 | BSD-3-Clause | alle | https://github.com/dalek-cryptography/subtle |
| swift-rs | 1.0.9 | MIT OR Apache-2.0 | macOS | https://github.com/Brendonovich/swift-rs |
| syn | 2.0.119 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/syn |
| syn | 3.0.10 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/syn |
| sync_wrapper | 1.0.2 | Apache-2.0 | alle | https://github.com/Actyx/sync_wrapper |
| synstructure | 0.14.0 | MIT | alle | https://github.com/mystor/synstructure |
| tao | 0.38.0 | Apache-2.0 | alle | https://github.com/tauri-apps/tao |
| tar | 0.4.46 | MIT OR Apache-2.0 | alle | https://github.com/composefs/tar-rs |
| tauri | 2.13.0 | Apache-2.0 OR MIT | alle | https://github.com/tauri-apps/tauri |
| tauri-codegen | 2.8.0 | Apache-2.0 OR MIT | alle | https://github.com/tauri-apps/tauri |
| tauri-macros | 2.8.0 | Apache-2.0 OR MIT | alle | https://github.com/tauri-apps/tauri |
| tauri-runtime | 2.13.0 | Apache-2.0 OR MIT | alle | https://github.com/tauri-apps/tauri |
| tauri-runtime-wry | 2.13.0 | Apache-2.0 OR MIT | alle | https://github.com/tauri-apps/tauri |
| tauri-utils | 2.11.0 | Apache-2.0 OR MIT | alle | https://github.com/tauri-apps/tauri |
| tendril | 0.5.1 | MIT OR Apache-2.0 | alle | https://github.com/servo/html5ever |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/thiserror |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/thiserror |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/thiserror |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/thiserror |
| thread_local | 1.1.10 | MIT OR Apache-2.0 | alle | https://github.com/Amanieu/thread_local-rs |
| time | 0.3.55 | MIT OR Apache-2.0 | alle | https://github.com/time-rs/time |
| time-core | 0.1.9 | MIT OR Apache-2.0 | alle | https://github.com/time-rs/time |
| time-macros | 0.2.32 | MIT OR Apache-2.0 | alle | https://github.com/time-rs/time |
| tinystr | 0.8.5 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| tinyvec | 1.13.3 | Zlib OR Apache-2.0 OR MIT | alle | https://github.com/Lokathor/tinyvec |
| tokio | 1.54.1 | MIT | alle | https://github.com/tokio-rs/tokio |
| tokio-macros | 2.7.2 | MIT | alle | https://github.com/tokio-rs/tokio |
| tokio-rustls | 0.26.6 | MIT OR Apache-2.0 | alle | https://github.com/rustls/tokio-rustls |
| tokio-stream | 0.1.19 | MIT | alle | https://github.com/tokio-rs/tokio |
| tokio-util | 0.7.20 | MIT | alle | https://github.com/tokio-rs/tokio |
| toml | 0.5.11 | MIT/Apache-2.0 | alle | https://github.com/toml-rs/toml |
| toml | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 | alle | https://github.com/toml-rs/toml |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | alle | https://github.com/toml-rs/toml |
| toml_edit | 0.25.21+spec-1.1.0 | MIT OR Apache-2.0 | Linux | https://github.com/toml-rs/toml |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | alle | https://github.com/toml-rs/toml |
| toml_writer | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 | alle | https://github.com/toml-rs/toml |
| tower | 0.5.3 | MIT | alle | https://github.com/tower-rs/tower |
| tower-http | 0.6.11 | MIT | alle | https://github.com/tower-rs/tower-http |
| tower-layer | 0.3.3 | MIT | alle | https://github.com/tower-rs/tower |
| tower-service | 0.3.3 | MIT | alle | https://github.com/tower-rs/tower |
| tracing | 0.1.44 | MIT | alle | https://github.com/tokio-rs/tracing |
| tracing-attributes | 0.1.31 | MIT | alle | https://github.com/tokio-rs/tracing |
| tracing-core | 0.1.36 | MIT | alle | https://github.com/tokio-rs/tracing |
| tracing-subscriber | 0.3.23 | MIT | alle | https://github.com/tokio-rs/tracing |
| tray-icon | 0.27.0 | MIT OR Apache-2.0 | alle | https://github.com/tauri-apps/tray-icon |
| try-lock | 0.2.5 | MIT | alle | https://github.com/seanmonstar/try-lock |
| type-map | 0.5.1 | MIT/Apache-2.0 | alle | https://github.com/kardeiz/type-map |
| typeid | 1.0.3 | MIT OR Apache-2.0 | alle | https://github.com/dtolnay/typeid |
| typenum | 1.20.1 | MIT OR Apache-2.0 | alle | https://github.com/paholg/typenum |
| unic-langid | 0.9.6 | MIT OR Apache-2.0 | alle | https://github.com/zbraniecki/unic-locale |
| unic-langid-impl | 0.9.6 | MIT OR Apache-2.0 | alle | https://github.com/zbraniecki/unic-locale |
| unicase | 2.10.0 | MIT OR Apache-2.0 | alle | https://github.com/seanmonstar/unicase |
| unicode-bidi | 0.3.18 | MIT OR Apache-2.0 | alle | https://github.com/servo/unicode-bidi |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | alle | https://github.com/dtolnay/unicode-ident |
| unicode-normalization | 0.1.26 | (MIT OR Apache-2.0) AND Unicode-3.0 | alle | https://github.com/unicode-rs/unicode-normalization |
| unicode-properties | 0.1.5 | (MIT OR Apache-2.0) AND Unicode-3.0 | alle | https://github.com/unicode-rs/unicode-properties |
| unicode-segmentation | 1.13.3 | MIT OR Apache-2.0 | Windows | https://github.com/unicode-rs/unicode-segmentation |
| universal-hash | 0.5.1 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/traits |
| universal-hash | 0.6.1 | MIT OR Apache-2.0 | alle | https://github.com/RustCrypto/traits |
| untrusted | 0.9.0 | ISC | alle | https://github.com/briansmith/untrusted |
| url | 2.5.9 | MIT OR Apache-2.0 | alle | https://github.com/servo/rust-url |
| urlpattern | 0.6.0 | MIT | alle | https://github.com/denoland/rust-urlpattern |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | alle | https://github.com/hsivonen/utf8_iter |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | alle | https://github.com/hsivonen/utf_types |
| uuid | 1.29.3 | Apache-2.0 OR MIT | alle | https://github.com/uuid-rs/uuid |
| walkdir | 2.5.1 | Unlicense/MIT | alle | https://github.com/BurntSushi/walkdir |
| want | 0.3.2 | MIT | alle | https://github.com/seanmonstar/want |
| web-time | 1.1.0 | MIT OR Apache-2.0 | alle | https://github.com/daxpedda/web-time |
| web_atoms | 0.3.0 | MIT OR Apache-2.0 | alle | https://github.com/servo/html5ever |
| webkit2gtk | 3.1.0 | MIT | Linux | https://github.com/tauri-apps/webkit2gtk-rs |
| webkit2gtk-sys | 3.1.0 | MIT | Linux | https://github.com/tauri-apps/webkit2gtk-rs |
| webview2-com | 0.39.1 | MIT | Windows | https://github.com/wravery/webview2-rs |
| webview2-com-macros | 0.8.1 | MIT | Windows | https://github.com/wravery/webview2-rs |
| webview2-com-sys | 0.39.1 | MIT | Windows | https://github.com/wravery/webview2-rs |
| whoami | 2.1.3 | Apache-2.0 OR BSL-1.0 OR MIT | alle | https://github.com/ardaku/whoami |
| winapi-util | 0.1.11 | Unlicense OR MIT | Windows | https://github.com/BurntSushi/winapi-util |
| window-vibrancy | 0.8.1 | Apache-2.0 OR MIT | Windows, macOS | https://github.com/tauri-apps/tauri-plugin-vibrancy |
| windows | 0.62.2 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| windows-future | 0.3.2 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| windows-link | 0.101.0 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| windows-native-keyring-store | 1.1.0 | MIT OR Apache-2.0 | Windows | https://github.com/open-source-cooperative/windows-native-keyring-store.git |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| windows-sys | 0.101.0 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| windows-version | 0.1.7 | MIT OR Apache-2.0 | Windows | https://github.com/microsoft/windows-rs |
| winnow | 1.0.5 | MIT | alle | https://github.com/winnow-rs/winnow |
| wnaf | 0.14.1 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/elliptic-curves |
| writeable | 0.6.4 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| wry | 0.58.2 | Apache-2.0 OR MIT | alle | https://github.com/tauri-apps/wry |
| x11 | 2.21.0 | MIT | Linux | https://github.com/AltF02/x11-rs.git |
| x11-dl | 2.21.0 | MIT | Linux | https://github.com/AltF02/x11-rs.git |
| x25519-dalek | 2.0.1 | BSD-3-Clause | alle | https://github.com/dalek-cryptography/curve25519-dalek/tree/main/x25519-dalek |
| xattr | 1.7.0 | MIT OR Apache-2.0 | macOS, Linux | https://github.com/Stebalien/xattr |
| yoke | 0.8.4 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| yoke-derive | 0.8.4 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| zbus | 6.12.0 | MIT | Linux | https://github.com/z-galaxy/zbus/ |
| zbus-secret-service-keyring-store | 2.0.0 | MIT OR Apache-2.0 | Linux | https://github.com/open-source-cooperative/zbus-secret-service-keyring-store.git |
| zbus_macros | 6.12.0 | MIT | Linux | https://github.com/z-galaxy/zbus/ |
| zbus_utils | 6.3.0 | MIT | Linux | https://github.com/z-galaxy/zbus/ |
| zcheapstr | 1.4.0 | MIT | Linux | https://github.com/z-galaxy/zcheapstr/ |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | alle | https://github.com/google/zerocopy |
| zerofrom | 0.1.8 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/utils |
| zeroize_derive | 1.5.0 | Apache-2.0 OR MIT | alle | https://github.com/RustCrypto/utils |
| zerotrie | 0.2.5 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| zerovec | 0.11.9 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| zerovec-derive | 0.11.7 | Unicode-3.0 | alle | https://github.com/unicode-org/icu4x |
| zlib-rs | 0.6.9 | Zlib | alle | https://github.com/trifectatechfoundation/zlib-rs |
| zmij | 1.0.23 | MIT | alle | https://github.com/dtolnay/zmij |
| zocket | 0.3.0 | MIT | Linux | https://github.com/z-galaxy/zocket |
| zruntime | 0.2.5 | MIT | Linux | https://github.com/z-galaxy/zruntime |
| zruntime | 0.3.1 | MIT | Linux | https://github.com/z-galaxy/zruntime |
