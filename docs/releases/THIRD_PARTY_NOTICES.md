# Third-Party Software Attribution & Open-Source Notices

> **Product:** AlphaForge  
> **Generation Date:** 2026-12-12  
> **Document:** `THIRD_PARTY_NOTICES.md`  
> **License Compliance:** All third-party software licenses are honored according to their terms.

---

## 1. Primary Upstream Components

### 1.1 Goose Agentic Runtime
- **Component:** Goose (aaif-goose)
- **Governing Body:** Agentic AI Foundation (Linux Foundation)
- **License:** Apache License 2.0
- **Upstream Repository:** `https://github.com/aaif-goose/goose`
- **Notice:**
```text
Copyright 2024-2026 Agentic AI Foundation (AAIF), a Linux Foundation project.

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```

### 1.2 Wealthfolio Architectural Reference
- **Project:** Wealthfolio (Local Reference)
- **License:** GNU Affero General Public License v3.0 (AGPL-3.0)
- **Notice:** AlphaForge references domain modeling patterns from Wealthfolio. All financial services, SQLx migrations, Tauri commands, and React interfaces in AlphaForge are clean-room, panic-free reimplementations maintaining safe typing and local desktop isolation.

---

## 2. Bundled Internal Plugins
The following internal capability modules are built-in and distributed under the AlphaForge project license (MIT):
- **company-comparison:** Comparative multi-company fundamental metrics analysis plugin.
- **financial-analysis:** Portfolio asset breakdown, returns, and scenario analysis plugin.

---

## 3. Rust Dependencies (735 crate versions)

Each row reports the licence string the crate itself declares in its manifest.

| Crate | Version | Ecosystem | Declared License |
|-------|---------|-----------|------------------|
| `adler2` | `2.0.1` | Cargo | 0BSD OR MIT OR Apache-2.0 |
| `adobe-cmap-parser` | `0.4.1` | Cargo | MIT |
| `aes` | `0.8.4` | Cargo | MIT OR Apache-2.0 |
| `ahash` | `0.7.8` | Cargo | MIT OR Apache-2.0 |
| `ahash` | `0.8.15` | Cargo | MIT OR Apache-2.0 |
| `aho-corasick` | `1.1.4` | Cargo | Unlicense OR MIT |
| `alloc-no-stdlib` | `2.0.4` | Cargo | BSD-3-Clause |
| `alloc-stdlib` | `0.2.4` | Cargo | BSD-3-Clause |
| `allocator-api2` | `0.2.21` | Cargo | MIT OR Apache-2.0 |
| `android_system_properties` | `0.1.5` | Cargo | MIT/Apache-2.0 |
| `anes` | `0.1.6` | Cargo | MIT OR Apache-2.0 |
| `anstream` | `1.0.0` | Cargo | MIT OR Apache-2.0 |
| `anstyle` | `1.0.14` | Cargo | MIT OR Apache-2.0 |
| `anstyle-parse` | `1.0.0` | Cargo | MIT OR Apache-2.0 |
| `anstyle-query` | `1.1.5` | Cargo | MIT OR Apache-2.0 |
| `anstyle-wincon` | `3.0.11` | Cargo | MIT OR Apache-2.0 |
| `anyhow` | `1.0.104` | Cargo | MIT OR Apache-2.0 |
| `approx` | `0.5.1` | Cargo | Apache-2.0 |
| `arbitrary-chunks` | `0.4.1` | Cargo | Apache-2.0 OR MIT |
| `arrayvec` | `0.7.8` | Cargo | MIT OR Apache-2.0 |
| `async-broadcast` | `0.7.2` | Cargo | MIT OR Apache-2.0 |
| `async-channel` | `2.5.0` | Cargo | Apache-2.0 OR MIT |
| `async-executor` | `1.14.0` | Cargo | Apache-2.0 OR MIT |
| `async-io` | `2.6.0` | Cargo | Apache-2.0 OR MIT |
| `async-lock` | `3.4.2` | Cargo | Apache-2.0 OR MIT |
| `async-process` | `2.5.0` | Cargo | Apache-2.0 OR MIT |
| `async-recursion` | `1.1.1` | Cargo | MIT OR Apache-2.0 |
| `async-signal` | `0.2.14` | Cargo | Apache-2.0 OR MIT |
| `async-task` | `4.7.1` | Cargo | Apache-2.0 OR MIT |
| `async-trait` | `0.1.91` | Cargo | MIT OR Apache-2.0 |
| `atk` | `0.18.2` | Cargo | MIT |
| `atk-sys` | `0.18.2` | Cargo | MIT |
| `atoi` | `2.0.0` | Cargo | MIT |
| `atomic-waker` | `1.1.2` | Cargo | Apache-2.0 OR MIT |
| `autocfg` | `1.5.1` | Cargo | Apache-2.0 OR MIT |
| `base64` | `0.13.1` | Cargo | MIT/Apache-2.0 |
| `base64` | `0.21.7` | Cargo | MIT OR Apache-2.0 |
| `base64` | `0.22.1` | Cargo | MIT OR Apache-2.0 |
| `base64` | `0.23.1` | Cargo | MIT OR Apache-2.0 |
| `base64ct` | `1.8.3` | Cargo | Apache-2.0 OR MIT |
| `bit-set` | `0.8.0` | Cargo | Apache-2.0 OR MIT |
| `bit-vec` | `0.8.0` | Cargo | Apache-2.0 OR MIT |
| `bitcannon` | `0.1.0-rc.5` | Cargo | Apache-2.0 |
| `bitflags` | `1.3.2` | Cargo | MIT/Apache-2.0 |
| `bitflags` | `2.13.1` | Cargo | MIT OR Apache-2.0 |
| `bitvec` | `1.1.1` | Cargo | MIT |
| `block-buffer` | `0.10.4` | Cargo | MIT OR Apache-2.0 |
| `block-padding` | `0.3.3` | Cargo | MIT OR Apache-2.0 |
| `block-pseudorand` | `0.1.2` | Cargo | Apache-2.0 OR MIT |
| `block2` | `0.6.2` | Cargo | MIT |
| `blocking` | `1.6.2` | Cargo | Apache-2.0 OR MIT |
| `borsh` | `1.8.0` | Cargo | MIT OR Apache-2.0 |
| `borsh-derive` | `1.8.0` | Cargo | Apache-2.0 |
| `brotli` | `8.0.4` | Cargo | BSD-3-Clause AND MIT |
| `brotli-decompressor` | `5.0.3` | Cargo | BSD-3-Clause/MIT |
| `bs58` | `0.5.1` | Cargo | MIT/Apache-2.0 |
| `bumpalo` | `3.20.3` | Cargo | MIT OR Apache-2.0 |
| `bytecheck` | `0.6.12` | Cargo | MIT |
| `bytecheck_derive` | `0.6.12` | Cargo | MIT |
| `bytemuck` | `1.25.2` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `byteorder` | `1.5.0` | Cargo | Unlicense OR MIT |
| `bytes` | `1.12.1` | Cargo | MIT |
| `cairo-rs` | `0.18.5` | Cargo | MIT |
| `cairo-sys-rs` | `0.18.2` | Cargo | MIT |
| `camino` | `1.2.5` | Cargo | MIT OR Apache-2.0 |
| `cargo_metadata` | `0.19.2` | Cargo | MIT |
| `cargo_toml` | `0.22.3` | Cargo | Apache-2.0 OR MIT |
| `cargo-platform` | `0.1.9` | Cargo | MIT OR Apache-2.0 |
| `cast` | `0.3.0` | Cargo | MIT OR Apache-2.0 |
| `cbc` | `0.1.2` | Cargo | MIT OR Apache-2.0 |
| `cc` | `1.4.0` | Cargo | MIT OR Apache-2.0 |
| `cesu8` | `1.1.0` | Cargo | Apache-2.0/MIT |
| `cfb` | `0.7.3` | Cargo | MIT |
| `cff-parser` | `0.2.0` | Cargo | MIT OR Apache-2.0 |
| `cfg_aliases` | `0.2.2` | Cargo | MIT |
| `cfg-expr` | `0.15.8` | Cargo | MIT OR Apache-2.0 |
| `cfg-if` | `1.0.4` | Cargo | MIT OR Apache-2.0 |
| `chacha20` | `0.10.1` | Cargo | MIT OR Apache-2.0 |
| `chiapos-chacha8` | `0.1.0` | Cargo | Apache-2.0 OR MIT |
| `chrono` | `0.4.45` | Cargo | MIT OR Apache-2.0 |
| `ciborium` | `0.2.2` | Cargo | Apache-2.0 |
| `ciborium-io` | `0.2.2` | Cargo | Apache-2.0 |
| `ciborium-ll` | `0.2.2` | Cargo | Apache-2.0 |
| `cipher` | `0.4.4` | Cargo | MIT OR Apache-2.0 |
| `clap` | `4.6.5` | Cargo | MIT OR Apache-2.0 |
| `clap_builder` | `4.6.5` | Cargo | MIT OR Apache-2.0 |
| `clap_derive` | `4.6.4` | Cargo | MIT OR Apache-2.0 |
| `clap_lex` | `1.1.0` | Cargo | MIT OR Apache-2.0 |
| `colorchoice` | `1.0.5` | Cargo | MIT OR Apache-2.0 |
| `colored` | `3.1.1` | Cargo | MPL-2.0 |
| `combine` | `4.6.7` | Cargo | MIT |
| `concurrent-queue` | `2.5.0` | Cargo | Apache-2.0 OR MIT |
| `const-oid` | `0.9.6` | Cargo | Apache-2.0 OR MIT |
| `cookie` | `0.18.1` | Cargo | MIT OR Apache-2.0 |
| `cookie_store` | `0.22.1` | Cargo | MIT OR Apache-2.0 |
| `core-foundation` | `0.10.1` | Cargo | MIT OR Apache-2.0 |
| `core-foundation` | `0.9.4` | Cargo | MIT OR Apache-2.0 |
| `core-foundation-sys` | `0.8.7` | Cargo | MIT OR Apache-2.0 |
| `core-graphics` | `0.25.0` | Cargo | MIT OR Apache-2.0 |
| `core-graphics-types` | `0.2.0` | Cargo | MIT OR Apache-2.0 |
| `cpufeatures` | `0.2.17` | Cargo | MIT OR Apache-2.0 |
| `cpufeatures` | `0.3.0` | Cargo | MIT OR Apache-2.0 |
| `crc` | `3.4.0` | Cargo | MIT OR Apache-2.0 |
| `crc-catalog` | `2.5.0` | Cargo | MIT OR Apache-2.0 |
| `crc32fast` | `1.5.0` | Cargo | MIT OR Apache-2.0 |
| `criterion` | `0.5.1` | Cargo | Apache-2.0 OR MIT |
| `criterion-plot` | `0.5.0` | Cargo | MIT/Apache-2.0 |
| `crossbeam-channel` | `0.5.16` | Cargo | MIT OR Apache-2.0 |
| `crossbeam-deque` | `0.8.7` | Cargo | MIT OR Apache-2.0 |
| `crossbeam-epoch` | `0.9.20` | Cargo | MIT OR Apache-2.0 |
| `crossbeam-queue` | `0.3.13` | Cargo | MIT OR Apache-2.0 |
| `crossbeam-utils` | `0.8.22` | Cargo | MIT OR Apache-2.0 |
| `crunchy` | `0.2.4` | Cargo | MIT |
| `crypto-common` | `0.1.7` | Cargo | MIT OR Apache-2.0 |
| `cssparser` | `0.36.0` | Cargo | MPL-2.0 |
| `cssparser-macros` | `0.6.1` | Cargo | MPL-2.0 |
| `csv` | `1.4.0` | Cargo | Unlicense/MIT |
| `csv-core` | `0.1.13` | Cargo | Unlicense/MIT |
| `ctor` | `0.8.0` | Cargo | Apache-2.0 OR MIT |
| `ctor-proc-macro` | `0.0.7` | Cargo | Apache-2.0 OR MIT |
| `darling` | `0.23.0` | Cargo | MIT |
| `darling_core` | `0.23.0` | Cargo | MIT |
| `darling_macro` | `0.23.0` | Cargo | MIT |
| `dbus` | `0.9.12` | Cargo | Apache-2.0/MIT |
| `der` | `0.7.10` | Cargo | Apache-2.0 OR MIT |
| `der` | `0.8.3` | Cargo | Apache-2.0 OR MIT |
| `deranged` | `0.5.8` | Cargo | MIT OR Apache-2.0 |
| `derive_more` | `2.1.1` | Cargo | MIT |
| `derive_more-impl` | `2.1.1` | Cargo | MIT |
| `digest` | `0.10.7` | Cargo | MIT OR Apache-2.0 |
| `dirs` | `6.0.0` | Cargo | MIT OR Apache-2.0 |
| `dirs-sys` | `0.5.0` | Cargo | MIT OR Apache-2.0 |
| `dispatch2` | `0.3.1` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `displaydoc` | `0.2.7` | Cargo | MIT OR Apache-2.0 |
| `dlib` | `0.5.3` | Cargo | MIT |
| `dlopen2` | `0.8.2` | Cargo | MIT |
| `dlopen2_derive` | `0.4.3` | Cargo | MIT |
| `document-features` | `0.2.12` | Cargo | MIT OR Apache-2.0 |
| `dom_query` | `0.27.0` | Cargo | MIT |
| `dotenvy` | `0.15.7` | Cargo | MIT |
| `downcast-rs` | `1.2.1` | Cargo | MIT/Apache-2.0 |
| `dpi` | `0.1.2` | Cargo | Apache-2.0 AND MIT |
| `dtoa` | `1.0.11` | Cargo | MIT OR Apache-2.0 |
| `dtoa-short` | `0.3.5` | Cargo | MPL-2.0 |
| `dtor` | `0.3.0` | Cargo | Apache-2.0 OR MIT |
| `dtor-proc-macro` | `0.0.6` | Cargo | Apache-2.0 OR MIT |
| `dunce` | `1.0.5` | Cargo | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| `dyn-clone` | `1.0.20` | Cargo | MIT OR Apache-2.0 |
| `ecb` | `0.1.2` | Cargo | MIT |
| `either` | `1.17.0` | Cargo | MIT OR Apache-2.0 |
| `embed_plist` | `1.2.2` | Cargo | MIT OR Apache-2.0 |
| `embed-resource` | `3.0.11` | Cargo | MIT |
| `encoding_rs` | `0.8.35` | Cargo | (Apache-2.0 OR MIT) AND BSD-3-Clause |
| `endi` | `1.1.1` | Cargo | MIT |
| `enumflags2` | `0.7.12` | Cargo | MIT OR Apache-2.0 |
| `enumflags2_derive` | `0.7.12` | Cargo | MIT OR Apache-2.0 |
| `equivalent` | `1.0.2` | Cargo | Apache-2.0 OR MIT |
| `erased-serde` | `0.4.10` | Cargo | MIT OR Apache-2.0 |
| `errno` | `0.3.14` | Cargo | MIT OR Apache-2.0 |
| `etcetera` | `0.8.0` | Cargo | MIT OR Apache-2.0 |
| `euclid` | `0.20.14` | Cargo | MIT / Apache-2.0 |
| `event-listener` | `5.4.2` | Cargo | Apache-2.0 OR MIT |
| `event-listener-strategy` | `0.5.4` | Cargo | Apache-2.0 OR MIT |
| `fastrand` | `2.5.0` | Cargo | Apache-2.0 OR MIT |
| `fdeflate` | `0.3.7` | Cargo | MIT OR Apache-2.0 |
| `field-offset` | `0.3.6` | Cargo | MIT OR Apache-2.0 |
| `find-msvc-tools` | `0.1.9` | Cargo | MIT OR Apache-2.0 |
| `flate2` | `1.1.9` | Cargo | MIT OR Apache-2.0 |
| `flume` | `0.11.1` | Cargo | Apache-2.0/MIT |
| `fnv` | `1.0.7` | Cargo | Apache-2.0 / MIT |
| `foldhash` | `0.1.5` | Cargo | Zlib |
| `foldhash` | `0.2.0` | Cargo | Zlib |
| `foreign-types` | `0.3.2` | Cargo | MIT/Apache-2.0 |
| `foreign-types` | `0.5.0` | Cargo | MIT/Apache-2.0 |
| `foreign-types-macros` | `0.2.4` | Cargo | MIT/Apache-2.0 |
| `foreign-types-shared` | `0.1.1` | Cargo | MIT/Apache-2.0 |
| `foreign-types-shared` | `0.3.1` | Cargo | MIT/Apache-2.0 |
| `form_urlencoded` | `1.2.2` | Cargo | MIT OR Apache-2.0 |
| `funty` | `2.0.0` | Cargo | MIT |
| `futures` | `0.3.33` | Cargo | MIT OR Apache-2.0 |
| `futures-channel` | `0.3.33` | Cargo | MIT OR Apache-2.0 |
| `futures-core` | `0.3.33` | Cargo | MIT OR Apache-2.0 |
| `futures-executor` | `0.3.33` | Cargo | MIT OR Apache-2.0 |
| `futures-intrusive` | `0.5.0` | Cargo | MIT OR Apache-2.0 |
| `futures-io` | `0.3.33` | Cargo | MIT OR Apache-2.0 |
| `futures-lite` | `2.6.1` | Cargo | Apache-2.0 OR MIT |
| `futures-macro` | `0.3.33` | Cargo | MIT OR Apache-2.0 |
| `futures-sink` | `0.3.33` | Cargo | MIT OR Apache-2.0 |
| `futures-task` | `0.3.33` | Cargo | MIT OR Apache-2.0 |
| `futures-util` | `0.3.33` | Cargo | MIT OR Apache-2.0 |
| `fxhash` | `0.2.1` | Cargo | Apache-2.0/MIT |
| `gdk` | `0.18.2` | Cargo | MIT |
| `gdk-pixbuf` | `0.18.5` | Cargo | MIT |
| `gdk-pixbuf-sys` | `0.18.0` | Cargo | MIT |
| `gdk-sys` | `0.18.2` | Cargo | MIT |
| `gdkwayland-sys` | `0.18.2` | Cargo | MIT |
| `gdkx11` | `0.18.2` | Cargo | MIT |
| `gdkx11-sys` | `0.18.2` | Cargo | MIT |
| `generic-array` | `0.14.7` | Cargo | MIT |
| `getrandom` | `0.2.17` | Cargo | MIT OR Apache-2.0 |
| `getrandom` | `0.3.4` | Cargo | MIT OR Apache-2.0 |
| `getrandom` | `0.4.3` | Cargo | MIT OR Apache-2.0 |
| `gio` | `0.18.4` | Cargo | MIT |
| `gio-sys` | `0.18.1` | Cargo | MIT |
| `glib` | `0.18.5` | Cargo | MIT |
| `glib-macros` | `0.18.5` | Cargo | MIT |
| `glib-sys` | `0.18.1` | Cargo | MIT |
| `glob` | `0.3.4` | Cargo | MIT OR Apache-2.0 |
| `gobject-sys` | `0.18.0` | Cargo | MIT |
| `gtk` | `0.18.2` | Cargo | MIT |
| `gtk-sys` | `0.18.2` | Cargo | MIT |
| `gtk3-macros` | `0.18.2` | Cargo | MIT |
| `h2` | `0.4.15` | Cargo | MIT |
| `half` | `2.7.1` | Cargo | MIT OR Apache-2.0 |
| `hashbrown` | `0.12.3` | Cargo | MIT OR Apache-2.0 |
| `hashbrown` | `0.15.5` | Cargo | MIT OR Apache-2.0 |
| `hashbrown` | `0.16.1` | Cargo | MIT OR Apache-2.0 |
| `hashbrown` | `0.17.1` | Cargo | MIT OR Apache-2.0 |
| `hashlink` | `0.10.0` | Cargo | MIT OR Apache-2.0 |
| `heck` | `0.4.1` | Cargo | MIT OR Apache-2.0 |
| `heck` | `0.5.0` | Cargo | MIT OR Apache-2.0 |
| `hermit-abi` | `0.5.2` | Cargo | MIT OR Apache-2.0 |
| `hex` | `0.4.3` | Cargo | MIT OR Apache-2.0 |
| `hifijson` | `0.5.1` | Cargo | MIT |
| `hkdf` | `0.12.4` | Cargo | MIT OR Apache-2.0 |
| `hmac` | `0.12.1` | Cargo | MIT OR Apache-2.0 |
| `hmac-sha256` | `1.1.15` | Cargo | ISC |
| `home` | `0.5.12` | Cargo | MIT OR Apache-2.0 |
| `html5ever` | `0.38.0` | Cargo | MIT OR Apache-2.0 |
| `http` | `1.5.0` | Cargo | MIT OR Apache-2.0 |
| `http-body` | `1.1.0` | Cargo | MIT |
| `http-body-util` | `0.1.4` | Cargo | MIT |
| `httparse` | `1.10.1` | Cargo | MIT OR Apache-2.0 |
| `hyper` | `1.11.0` | Cargo | MIT |
| `hyper-rustls` | `0.27.9` | Cargo | Apache-2.0 OR ISC OR MIT |
| `hyper-tls` | `0.6.0` | Cargo | MIT/Apache-2.0 |
| `hyper-util` | `0.1.20` | Cargo | MIT |
| `iana-time-zone` | `0.1.65` | Cargo | MIT OR Apache-2.0 |
| `iana-time-zone-haiku` | `0.1.2` | Cargo | MIT OR Apache-2.0 |
| `ico` | `0.5.0` | Cargo | MIT |
| `icu_collections` | `2.2.0` | Cargo | Unicode-3.0 |
| `icu_locale_core` | `2.2.0` | Cargo | Unicode-3.0 |
| `icu_normalizer` | `2.2.0` | Cargo | Unicode-3.0 |
| `icu_normalizer_data` | `2.2.0` | Cargo | Unicode-3.0 |
| `icu_properties` | `2.2.0` | Cargo | Unicode-3.0 |
| `icu_properties_data` | `2.2.0` | Cargo | Unicode-3.0 |
| `icu_provider` | `2.2.0` | Cargo | Unicode-3.0 |
| `ident_case` | `1.0.1` | Cargo | MIT/Apache-2.0 |
| `idna` | `1.1.0` | Cargo | MIT OR Apache-2.0 |
| `idna_adapter` | `1.2.2` | Cargo | Apache-2.0 OR MIT |
| `indexmap` | `1.9.3` | Cargo | Apache-2.0 OR MIT |
| `indexmap` | `2.14.0` | Cargo | Apache-2.0 OR MIT |
| `infer` | `0.19.0` | Cargo | MIT |
| `inout` | `0.1.4` | Cargo | MIT OR Apache-2.0 |
| `ipnet` | `2.12.0` | Cargo | MIT OR Apache-2.0 |
| `is_terminal_polyfill` | `1.70.2` | Cargo | MIT OR Apache-2.0 |
| `is-docker` | `0.2.0` | Cargo | MIT |
| `is-terminal` | `0.4.17` | Cargo | MIT |
| `is-wsl` | `0.4.0` | Cargo | MIT |
| `itertools` | `0.10.5` | Cargo | MIT/Apache-2.0 |
| `itertools` | `0.15.0` | Cargo | MIT OR Apache-2.0 |
| `itoa` | `1.0.18` | Cargo | MIT OR Apache-2.0 |
| `javascriptcore-rs` | `1.1.2` | Cargo | MIT |
| `javascriptcore-rs-sys` | `1.1.1` | Cargo | MIT |
| `jni` | `0.21.1` | Cargo | MIT/Apache-2.0 |
| `jni-sys` | `0.3.1` | Cargo | MIT OR Apache-2.0 |
| `jni-sys` | `0.4.1` | Cargo | MIT OR Apache-2.0 |
| `jni-sys-macros` | `0.4.1` | Cargo | MIT OR Apache-2.0 |
| `js-sys` | `0.3.103` | Cargo | MIT OR Apache-2.0 |
| `json-patch` | `3.0.1` | Cargo | MIT/Apache-2.0 |
| `jsonptr` | `0.6.3` | Cargo | MIT OR Apache-2.0 |
| `keyboard-types` | `0.7.0` | Cargo | MIT OR Apache-2.0 |
| `keyring` | `3.6.3` | Cargo | MIT OR Apache-2.0 |
| `lazy_static` | `1.5.0` | Cargo | MIT OR Apache-2.0 |
| `libappindicator` | `0.9.0` | Cargo | Apache-2.0 OR MIT |
| `libappindicator-sys` | `0.9.0` | Cargo | Apache-2.0 OR MIT |
| `libc` | `0.2.189` | Cargo | MIT OR Apache-2.0 |
| `libdbus-sys` | `0.2.7` | Cargo | Apache-2.0/MIT |
| `libloading` | `0.7.4` | Cargo | ISC |
| `libm` | `0.2.16` | Cargo | MIT |
| `libredox` | `0.1.18` | Cargo | MIT |
| `libsqlite3-sys` | `0.30.1` | Cargo | MIT |
| `linux-raw-sys` | `0.12.1` | Cargo | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `litemap` | `0.8.2` | Cargo | Unicode-3.0 |
| `litrs` | `1.0.0` | Cargo | MIT OR Apache-2.0 |
| `lock_api` | `0.4.14` | Cargo | MIT OR Apache-2.0 |
| `log` | `0.4.33` | Cargo | MIT OR Apache-2.0 |
| `lopdf` | `0.42.0` | Cargo | MIT |
| `lru-slab` | `0.1.2` | Cargo | MIT OR Apache-2.0 OR Zlib |
| `lzma-rust2` | `0.15.8` | Cargo | Apache-2.0 |
| `markup5ever` | `0.38.0` | Cargo | MIT OR Apache-2.0 |
| `matchers` | `0.2.0` | Cargo | MIT |
| `matrixmultiply` | `0.3.11` | Cargo | MIT/Apache-2.0 |
| `md-5` | `0.10.6` | Cargo | MIT OR Apache-2.0 |
| `mem_dbg` | `0.4.4` | Cargo | Apache-2.0 OR MIT |
| `mem_dbg-derive` | `0.3.4` | Cargo | Apache-2.0 OR MIT |
| `memchr` | `2.8.3` | Cargo | Unlicense OR MIT |
| `memoffset` | `0.9.1` | Cargo | MIT |
| `mime` | `0.3.17` | Cargo | MIT OR Apache-2.0 |
| `minimal-lexical` | `0.2.1` | Cargo | MIT/Apache-2.0 |
| `miniz_oxide` | `0.8.9` | Cargo | MIT OR Zlib OR Apache-2.0 |
| `mio` | `1.2.2` | Cargo | MIT |
| `muda` | `0.19.3` | Cargo | Apache-2.0 OR MIT |
| `nalgebra` | `0.32.6` | Cargo | BSD-3-Clause |
| `nalgebra-macros` | `0.2.2` | Cargo | Apache-2.0 |
| `nanorand` | `0.6.1` | Cargo | Zlib |
| `native-tls` | `0.2.18` | Cargo | MIT OR Apache-2.0 |
| `ndarray` | `0.17.2` | Cargo | MIT OR Apache-2.0 |
| `ndk` | `0.9.0` | Cargo | MIT OR Apache-2.0 |
| `ndk-sys` | `0.6.0+11769913` | Cargo | MIT OR Apache-2.0 |
| `new_debug_unreachable` | `1.0.6` | Cargo | MIT |
| `nom` | `7.1.3` | Cargo | MIT |
| `nom` | `8.0.0` | Cargo | MIT |
| `nu-ansi-term` | `0.50.3` | Cargo | MIT |
| `num_enum` | `0.7.6` | Cargo | BSD-3-Clause OR MIT OR Apache-2.0 |
| `num_enum_derive` | `0.7.6` | Cargo | BSD-3-Clause OR MIT OR Apache-2.0 |
| `num-bigint-dig` | `0.8.6` | Cargo | MIT/Apache-2.0 |
| `num-complex` | `0.4.6` | Cargo | MIT OR Apache-2.0 |
| `num-conv` | `0.2.2` | Cargo | MIT OR Apache-2.0 |
| `num-integer` | `0.1.46` | Cargo | MIT OR Apache-2.0 |
| `num-iter` | `0.1.46` | Cargo | MIT OR Apache-2.0 |
| `num-rational` | `0.4.2` | Cargo | MIT OR Apache-2.0 |
| `num-traits` | `0.2.19` | Cargo | MIT OR Apache-2.0 |
| `objc2` | `0.6.4` | Cargo | MIT |
| `objc2-app-kit` | `0.3.2` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `objc2-cloud-kit` | `0.3.2` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `objc2-core-data` | `0.3.2` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `objc2-core-foundation` | `0.3.2` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `objc2-core-graphics` | `0.3.2` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `objc2-core-image` | `0.3.2` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `objc2-core-location` | `0.3.2` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `objc2-core-text` | `0.3.2` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `objc2-encode` | `4.1.0` | Cargo | MIT |
| `objc2-exception-helper` | `0.1.1` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `objc2-foundation` | `0.3.2` | Cargo | MIT |
| `objc2-io-surface` | `0.3.2` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `objc2-quartz-core` | `0.3.2` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `objc2-ui-kit` | `0.3.2` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `objc2-user-notifications` | `0.3.2` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `objc2-web-kit` | `0.3.2` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `once_cell` | `1.21.4` | Cargo | MIT OR Apache-2.0 |
| `once_cell_polyfill` | `1.70.2` | Cargo | MIT OR Apache-2.0 |
| `oorandom` | `11.1.5` | Cargo | MIT |
| `open` | `5.4.0` | Cargo | MIT |
| `openssl` | `0.10.81` | Cargo | Apache-2.0 |
| `openssl-macros` | `0.1.1` | Cargo | MIT/Apache-2.0 |
| `openssl-probe` | `0.2.1` | Cargo | MIT OR Apache-2.0 |
| `openssl-sys` | `0.9.117` | Cargo | MIT |
| `option-ext` | `0.2.0` | Cargo | MPL-2.0 |
| `ordered-stream` | `0.2.0` | Cargo | MIT OR Apache-2.0 |
| `ort` | `2.0.0-rc.15` | Cargo | MIT OR Apache-2.0 |
| `ort-sys` | `2.0.0-rc.15` | Cargo | MIT OR Apache-2.0 |
| `pango` | `0.18.3` | Cargo | MIT |
| `pango-sys` | `0.18.0` | Cargo | MIT |
| `parking` | `2.2.1` | Cargo | Apache-2.0 OR MIT |
| `parking_lot` | `0.12.5` | Cargo | MIT OR Apache-2.0 |
| `parking_lot_core` | `0.9.12` | Cargo | MIT OR Apache-2.0 |
| `partition` | `0.1.2` | Cargo | MIT OR Apache-2.0 |
| `paste` | `1.0.15` | Cargo | MIT OR Apache-2.0 |
| `pdf-extract` | `0.12.0` | Cargo | MIT |
| `pem-rfc7468` | `0.7.0` | Cargo | Apache-2.0 OR MIT |
| `pem-rfc7468` | `1.0.0` | Cargo | Apache-2.0 OR MIT |
| `percent-encoding` | `2.3.2` | Cargo | MIT OR Apache-2.0 |
| `phf` | `0.13.1` | Cargo | MIT |
| `phf_codegen` | `0.13.1` | Cargo | MIT |
| `phf_generator` | `0.13.1` | Cargo | MIT |
| `phf_macros` | `0.13.1` | Cargo | MIT |
| `phf_shared` | `0.13.1` | Cargo | MIT |
| `pin-project-lite` | `0.2.17` | Cargo | Apache-2.0 OR MIT |
| `piper` | `0.2.5` | Cargo | MIT OR Apache-2.0 |
| `pkcs1` | `0.7.5` | Cargo | Apache-2.0 OR MIT |
| `pkcs8` | `0.10.2` | Cargo | Apache-2.0 OR MIT |
| `pkg-config` | `0.3.33` | Cargo | MIT OR Apache-2.0 |
| `plain` | `0.2.3` | Cargo | MIT/Apache-2.0 |
| `plist` | `1.10.0` | Cargo | MIT |
| `plotters` | `0.3.7` | Cargo | MIT |
| `plotters-backend` | `0.3.7` | Cargo | MIT |
| `plotters-svg` | `0.3.7` | Cargo | MIT |
| `png` | `0.17.16` | Cargo | MIT OR Apache-2.0 |
| `png` | `0.18.1` | Cargo | MIT OR Apache-2.0 |
| `polling` | `3.11.0` | Cargo | Apache-2.0 OR MIT |
| `pollster` | `0.4.0` | Cargo | Apache-2.0/MIT |
| `pom` | `1.1.0` | Cargo | MIT |
| `portable-atomic` | `1.15.0` | Cargo | Apache-2.0 OR MIT |
| `portable-atomic-util` | `0.2.8` | Cargo | Apache-2.0 OR MIT |
| `postscript` | `0.14.1` | Cargo | Apache-2.0/MIT |
| `potential_utf` | `0.1.5` | Cargo | Unicode-3.0 |
| `powerfmt` | `0.2.0` | Cargo | MIT OR Apache-2.0 |
| `ppv-lite86` | `0.2.21` | Cargo | MIT OR Apache-2.0 |
| `precomputed-hash` | `0.1.1` | Cargo | MIT |
| `prefetch-index` | `0.2.1` | Cargo | MIT |
| `proc-macro-crate` | `1.3.1` | Cargo | MIT OR Apache-2.0 |
| `proc-macro-crate` | `2.0.2` | Cargo | MIT OR Apache-2.0 |
| `proc-macro-crate` | `3.5.0` | Cargo | MIT OR Apache-2.0 |
| `proc-macro-error` | `1.0.4` | Cargo | MIT OR Apache-2.0 |
| `proc-macro-error-attr` | `1.0.4` | Cargo | MIT OR Apache-2.0 |
| `proc-macro2` | `1.0.107` | Cargo | MIT OR Apache-2.0 |
| `psl-types` | `2.0.11` | Cargo | MIT/Apache-2.0 |
| `ptr_hash` | `2.1.5` | Cargo | MIT |
| `ptr_meta` | `0.1.4` | Cargo | MIT |
| `ptr_meta_derive` | `0.1.4` | Cargo | MIT |
| `publicsuffix` | `2.3.0` | Cargo | MIT/Apache-2.0 |
| `quick-xml` | `0.41.0` | Cargo | MIT |
| `quinn` | `0.11.11` | Cargo | MIT OR Apache-2.0 |
| `quinn-proto` | `0.11.16` | Cargo | MIT OR Apache-2.0 |
| `quinn-udp` | `0.5.15` | Cargo | MIT OR Apache-2.0 |
| `quote` | `1.0.47` | Cargo | MIT OR Apache-2.0 |
| `r-efi` | `5.3.0` | Cargo | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| `r-efi` | `6.0.0` | Cargo | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| `radium` | `0.7.0` | Cargo | MIT |
| `rand` | `0.10.2` | Cargo | MIT OR Apache-2.0 |
| `rand` | `0.8.7` | Cargo | MIT OR Apache-2.0 |
| `rand_chacha` | `0.10.0` | Cargo | MIT OR Apache-2.0 |
| `rand_chacha` | `0.3.1` | Cargo | MIT OR Apache-2.0 |
| `rand_core` | `0.10.1` | Cargo | MIT OR Apache-2.0 |
| `rand_core` | `0.6.4` | Cargo | MIT OR Apache-2.0 |
| `rand_distr` | `0.4.3` | Cargo | MIT OR Apache-2.0 |
| `rand_pcg` | `0.10.2` | Cargo | MIT OR Apache-2.0 |
| `rangemap` | `1.7.1` | Cargo | MIT/Apache-2.0 |
| `raw-window-handle` | `0.6.2` | Cargo | MIT OR Apache-2.0 OR Zlib |
| `rawpointer` | `0.2.1` | Cargo | MIT/Apache-2.0 |
| `rayon` | `1.12.0` | Cargo | MIT OR Apache-2.0 |
| `rayon-core` | `1.13.0` | Cargo | MIT OR Apache-2.0 |
| `rdst` | `0.20.14` | Cargo | Apache-2.0 OR MIT |
| `redox_syscall` | `0.5.18` | Cargo | MIT |
| `redox_syscall` | `0.9.1` | Cargo | MIT |
| `redox_users` | `0.5.2` | Cargo | MIT |
| `ref-cast` | `1.0.26` | Cargo | MIT OR Apache-2.0 |
| `ref-cast-impl` | `1.0.26` | Cargo | MIT OR Apache-2.0 |
| `regex` | `1.13.1` | Cargo | MIT OR Apache-2.0 |
| `regex-automata` | `0.4.16` | Cargo | MIT OR Apache-2.0 |
| `regex-syntax` | `0.8.11` | Cargo | MIT OR Apache-2.0 |
| `rend` | `0.4.2` | Cargo | MIT |
| `reqwest` | `0.12.28` | Cargo | MIT OR Apache-2.0 |
| `reqwest` | `0.13.4` | Cargo | MIT OR Apache-2.0 |
| `rfd` | `0.17.2` | Cargo | MIT |
| `ring` | `0.17.14` | Cargo | Apache-2.0 AND ISC |
| `rkyv` | `0.7.46` | Cargo | MIT |
| `rkyv_derive` | `0.7.46` | Cargo | MIT |
| `rpassword` | `7.5.5` | Cargo | Apache-2.0 |
| `rsa` | `0.9.10` | Cargo | MIT OR Apache-2.0 |
| `rtoolbox` | `0.0.6` | Cargo | Apache-2.0 |
| `rust_decimal` | `1.42.1` | Cargo | MIT |
| `rust_decimal_macros` | `1.40.0` | Cargo | MIT |
| `rustc_version` | `0.4.1` | Cargo | MIT OR Apache-2.0 |
| `rustc-hash` | `2.1.3` | Cargo | Apache-2.0 OR MIT |
| `rustix` | `1.1.4` | Cargo | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `rustls` | `0.23.43` | Cargo | Apache-2.0 OR ISC OR MIT |
| `rustls-pki-types` | `1.15.1` | Cargo | MIT OR Apache-2.0 |
| `rustls-webpki` | `0.103.13` | Cargo | ISC |
| `rustversion` | `1.0.23` | Cargo | MIT OR Apache-2.0 |
| `ryu` | `1.0.23` | Cargo | Apache-2.0 OR BSL-1.0 |
| `safe_arch` | `0.7.4` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `safe_arch` | `1.2.0` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `same-file` | `1.0.6` | Cargo | Unlicense/MIT |
| `schannel` | `0.1.29` | Cargo | MIT |
| `schemars` | `0.8.22` | Cargo | MIT |
| `schemars` | `0.9.0` | Cargo | MIT |
| `schemars` | `1.2.2` | Cargo | MIT |
| `schemars_derive` | `0.8.22` | Cargo | MIT |
| `scoped-tls` | `1.0.1` | Cargo | MIT/Apache-2.0 |
| `scopeguard` | `1.2.0` | Cargo | MIT OR Apache-2.0 |
| `seahash` | `4.1.0` | Cargo | MIT |
| `security-framework` | `3.7.0` | Cargo | MIT OR Apache-2.0 |
| `security-framework-sys` | `2.17.0` | Cargo | MIT OR Apache-2.0 |
| `selectors` | `0.36.1` | Cargo | MPL-2.0 |
| `semver` | `1.0.28` | Cargo | MIT OR Apache-2.0 |
| `serde` | `1.0.229` | Cargo | MIT OR Apache-2.0 |
| `serde_core` | `1.0.229` | Cargo | MIT OR Apache-2.0 |
| `serde_derive` | `1.0.229` | Cargo | MIT OR Apache-2.0 |
| `serde_derive_internals` | `0.29.1` | Cargo | MIT OR Apache-2.0 |
| `serde_json` | `1.0.151` | Cargo | MIT OR Apache-2.0 |
| `serde_repr` | `0.1.21` | Cargo | MIT OR Apache-2.0 |
| `serde_spanned` | `0.6.9` | Cargo | MIT OR Apache-2.0 |
| `serde_spanned` | `1.1.1` | Cargo | MIT OR Apache-2.0 |
| `serde_urlencoded` | `0.7.1` | Cargo | MIT/Apache-2.0 |
| `serde_with` | `3.21.0` | Cargo | MIT OR Apache-2.0 |
| `serde_with_macros` | `3.21.0` | Cargo | MIT OR Apache-2.0 |
| `serde_yaml` | `0.9.34+deprecated` | Cargo | MIT OR Apache-2.0 |
| `serde-untagged` | `0.1.9` | Cargo | MIT OR Apache-2.0 |
| `serialize-to-javascript` | `0.1.2` | Cargo | MIT OR Apache-2.0 |
| `serialize-to-javascript-impl` | `0.1.2` | Cargo | MIT OR Apache-2.0 |
| `servo_arc` | `0.4.3` | Cargo | MIT OR Apache-2.0 |
| `sha1` | `0.10.7` | Cargo | MIT OR Apache-2.0 |
| `sha2` | `0.10.9` | Cargo | MIT OR Apache-2.0 |
| `sharded-slab` | `0.1.7` | Cargo | MIT |
| `shlex` | `2.0.1` | Cargo | MIT OR Apache-2.0 |
| `signal-hook-registry` | `1.4.8` | Cargo | MIT OR Apache-2.0 |
| `signature` | `2.2.0` | Cargo | Apache-2.0 OR MIT |
| `simba` | `0.8.1` | Cargo | Apache-2.0 |
| `simd-adler32` | `0.3.10` | Cargo | MIT |
| `simdutf8` | `0.1.5` | Cargo | MIT OR Apache-2.0 |
| `siphasher` | `1.0.3` | Cargo | MIT/Apache-2.0 |
| `slab` | `0.4.12` | Cargo | MIT |
| `smallvec` | `1.15.2` | Cargo | MIT OR Apache-2.0 |
| `socket2` | `0.6.5` | Cargo | MIT OR Apache-2.0 |
| `softbuffer` | `0.4.8` | Cargo | MIT OR Apache-2.0 |
| `soup3` | `0.5.0` | Cargo | MIT |
| `soup3-sys` | `0.5.0` | Cargo | MIT |
| `spin` | `0.9.9` | Cargo | MIT |
| `spki` | `0.7.3` | Cargo | Apache-2.0 OR MIT |
| `spm_precompiled` | `0.1.4` | Cargo | Apache-2.0 |
| `sqlx` | `0.8.6` | Cargo | MIT OR Apache-2.0 |
| `sqlx-core` | `0.8.6` | Cargo | MIT OR Apache-2.0 |
| `sqlx-macros` | `0.8.6` | Cargo | MIT OR Apache-2.0 |
| `sqlx-macros-core` | `0.8.6` | Cargo | MIT OR Apache-2.0 |
| `sqlx-mysql` | `0.8.6` | Cargo | MIT OR Apache-2.0 |
| `sqlx-postgres` | `0.8.6` | Cargo | MIT OR Apache-2.0 |
| `sqlx-sqlite` | `0.8.6` | Cargo | MIT OR Apache-2.0 |
| `stable_deref_trait` | `1.2.1` | Cargo | MIT OR Apache-2.0 |
| `statrs` | `0.17.1` | Cargo | MIT |
| `string_cache` | `0.9.0` | Cargo | MIT OR Apache-2.0 |
| `string_cache_codegen` | `0.6.1` | Cargo | MIT OR Apache-2.0 |
| `stringprep` | `0.1.5` | Cargo | MIT/Apache-2.0 |
| `strsim` | `0.11.1` | Cargo | MIT |
| `subtle` | `2.6.1` | Cargo | BSD-3-Clause |
| `swift-rs` | `1.0.7` | Cargo | MIT OR Apache-2.0 |
| `syn` | `1.0.109` | Cargo | MIT OR Apache-2.0 |
| `syn` | `2.0.119` | Cargo | MIT OR Apache-2.0 |
| `syn` | `3.0.3` | Cargo | MIT OR Apache-2.0 |
| `sync_wrapper` | `1.0.2` | Cargo | Apache-2.0 |
| `synstructure` | `0.13.2` | Cargo | MIT |
| `system-configuration` | `0.7.0` | Cargo | MIT OR Apache-2.0 |
| `system-configuration-sys` | `0.6.0` | Cargo | MIT OR Apache-2.0 |
| `system-deps` | `6.2.2` | Cargo | MIT OR Apache-2.0 |
| `tao` | `0.35.3` | Cargo | Apache-2.0 |
| `tao-macros` | `0.1.4` | Cargo | MIT OR Apache-2.0 |
| `tap` | `1.0.1` | Cargo | MIT |
| `target-lexicon` | `0.12.16` | Cargo | Apache-2.0 WITH LLVM-exception |
| `tauri` | `2.11.5` | Cargo | Apache-2.0 OR MIT |
| `tauri-build` | `2.6.3` | Cargo | Apache-2.0 OR MIT |
| `tauri-codegen` | `2.6.3` | Cargo | Apache-2.0 OR MIT |
| `tauri-macros` | `2.6.3` | Cargo | Apache-2.0 OR MIT |
| `tauri-plugin` | `2.6.3` | Cargo | Apache-2.0 OR MIT |
| `tauri-plugin-opener` | `2.5.4` | Cargo | Apache-2.0 OR MIT |
| `tauri-plugin-store` | `2.4.4` | Cargo | Apache-2.0 OR MIT |
| `tauri-runtime` | `2.11.3` | Cargo | Apache-2.0 OR MIT |
| `tauri-runtime-wry` | `2.11.4` | Cargo | Apache-2.0 OR MIT |
| `tauri-utils` | `2.9.3` | Cargo | Apache-2.0 OR MIT |
| `tauri-winres` | `0.3.6` | Cargo | MIT |
| `tempfile` | `3.27.0` | Cargo | MIT OR Apache-2.0 |
| `tendril` | `0.5.1` | Cargo | MIT OR Apache-2.0 |
| `thiserror` | `1.0.69` | Cargo | MIT OR Apache-2.0 |
| `thiserror` | `2.0.19` | Cargo | MIT OR Apache-2.0 |
| `thiserror-impl` | `1.0.69` | Cargo | MIT OR Apache-2.0 |
| `thiserror-impl` | `2.0.19` | Cargo | MIT OR Apache-2.0 |
| `thread_local` | `1.1.10` | Cargo | MIT OR Apache-2.0 |
| `tikv-jemalloc-sys` | `0.5.4+5.3.0-patched` | Cargo | MIT/Apache-2.0 |
| `tikv-jemallocator` | `0.5.4` | Cargo | MIT/Apache-2.0 |
| `time` | `0.3.54` | Cargo | MIT OR Apache-2.0 |
| `time-core` | `0.1.9` | Cargo | MIT OR Apache-2.0 |
| `time-macros` | `0.2.32` | Cargo | MIT OR Apache-2.0 |
| `tinystr` | `0.8.3` | Cargo | Unicode-3.0 |
| `tinytemplate` | `1.2.1` | Cargo | Apache-2.0 OR MIT |
| `tinyvec` | `1.12.0` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `tinyvec_macros` | `0.1.1` | Cargo | MIT OR Apache-2.0 OR Zlib |
| `tk-convert` | `0.1.0-rc.5` | Cargo | Apache-2.0 |
| `tk-encode` | `0.1.0-rc.5` | Cargo | Apache-2.0 |
| `tk-serialize` | `0.1.0-rc.5` | Cargo | Apache-2.0 |
| `tokenizers` | `1.0.0-rc.5` | Cargo | Apache-2.0 |
| `tokio` | `1.53.1` | Cargo | MIT |
| `tokio-macros` | `2.7.2` | Cargo | MIT |
| `tokio-native-tls` | `0.3.1` | Cargo | MIT |
| `tokio-rustls` | `0.26.4` | Cargo | MIT OR Apache-2.0 |
| `tokio-stream` | `0.1.19` | Cargo | MIT |
| `tokio-util` | `0.7.19` | Cargo | MIT |
| `toml` | `0.8.2` | Cargo | MIT OR Apache-2.0 |
| `toml` | `0.9.12+spec-1.1.0` | Cargo | MIT OR Apache-2.0 |
| `toml` | `1.1.4+spec-1.1.0` | Cargo | MIT OR Apache-2.0 |
| `toml_datetime` | `0.6.3` | Cargo | MIT OR Apache-2.0 |
| `toml_datetime` | `0.7.5+spec-1.1.0` | Cargo | MIT OR Apache-2.0 |
| `toml_datetime` | `1.1.1+spec-1.1.0` | Cargo | MIT OR Apache-2.0 |
| `toml_edit` | `0.19.15` | Cargo | MIT OR Apache-2.0 |
| `toml_edit` | `0.20.2` | Cargo | MIT OR Apache-2.0 |
| `toml_edit` | `0.25.13+spec-1.1.0` | Cargo | MIT OR Apache-2.0 |
| `toml_parser` | `1.1.3+spec-1.1.0` | Cargo | MIT OR Apache-2.0 |
| `toml_writer` | `1.1.2+spec-1.1.0` | Cargo | MIT OR Apache-2.0 |
| `tower` | `0.5.3` | Cargo | MIT |
| `tower-http` | `0.6.11` | Cargo | MIT |
| `tower-layer` | `0.3.3` | Cargo | MIT |
| `tower-service` | `0.3.3` | Cargo | MIT |
| `tracing` | `0.1.44` | Cargo | MIT |
| `tracing-attributes` | `0.1.31` | Cargo | MIT |
| `tracing-core` | `0.1.36` | Cargo | MIT |
| `tracing-log` | `0.2.0` | Cargo | MIT |
| `tracing-subscriber` | `0.3.23` | Cargo | MIT |
| `tray-icon` | `0.24.2` | Cargo | MIT OR Apache-2.0 |
| `try-lock` | `0.2.5` | Cargo | MIT |
| `ttf-parser` | `0.25.1` | Cargo | MIT OR Apache-2.0 |
| `type1-encoding-parser` | `0.1.1` | Cargo | MIT |
| `typeid` | `1.0.3` | Cargo | MIT OR Apache-2.0 |
| `typenum` | `1.20.1` | Cargo | MIT OR Apache-2.0 |
| `uds_windows` | `1.2.1` | Cargo | MIT |
| `unic-char-property` | `0.9.0` | Cargo | MIT/Apache-2.0 |
| `unic-char-range` | `0.9.0` | Cargo | MIT/Apache-2.0 |
| `unic-common` | `0.9.0` | Cargo | MIT/Apache-2.0 |
| `unic-ucd-ident` | `0.9.0` | Cargo | MIT/Apache-2.0 |
| `unic-ucd-version` | `0.9.0` | Cargo | MIT/Apache-2.0 |
| `unicode_categories` | `0.1.1` | Cargo | MIT OR Apache-2.0 |
| `unicode-bidi` | `0.3.18` | Cargo | MIT OR Apache-2.0 |
| `unicode-ident` | `1.0.24` | Cargo | (MIT OR Apache-2.0) AND Unicode-3.0 |
| `unicode-normalization` | `0.1.25` | Cargo | MIT OR Apache-2.0 |
| `unicode-properties` | `0.1.4` | Cargo | MIT/Apache-2.0 |
| `unicode-segmentation` | `1.13.3` | Cargo | MIT OR Apache-2.0 |
| `unsafe-libyaml` | `0.2.11` | Cargo | MIT |
| `untrusted` | `0.9.0` | Cargo | ISC |
| `ureq` | `3.5.2` | Cargo | MIT OR Apache-2.0 |
| `ureq-proto` | `0.7.1` | Cargo | MIT OR Apache-2.0 |
| `url` | `2.5.8` | Cargo | MIT OR Apache-2.0 |
| `urlencoding` | `2.1.3` | Cargo | MIT |
| `urlpattern` | `0.3.0` | Cargo | MIT |
| `utf8_iter` | `1.0.4` | Cargo | Apache-2.0 OR MIT |
| `utf8-zero` | `0.8.1` | Cargo | MIT OR Apache-2.0 |
| `utf8parse` | `0.2.2` | Cargo | Apache-2.0 OR MIT |
| `uuid` | `1.24.0` | Cargo | Apache-2.0 OR MIT |
| `valuable` | `0.1.1` | Cargo | MIT |
| `vcpkg` | `0.2.15` | Cargo | MIT/Apache-2.0 |
| `version_check` | `0.9.5` | Cargo | MIT/Apache-2.0 |
| `version-compare` | `0.2.1` | Cargo | MIT |
| `voracious_radix_sort` | `1.2.2` | Cargo | MIT |
| `vswhom` | `0.1.0` | Cargo | MIT |
| `vswhom-sys` | `0.1.3` | Cargo | MIT |
| `walkdir` | `2.5.0` | Cargo | Unlicense/MIT |
| `want` | `0.3.1` | Cargo | MIT |
| `wasi` | `0.11.1+wasi-snapshot-preview1` | Cargo | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `wasip2` | `1.0.4+wasi-0.2.12` | Cargo | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `wasite` | `0.1.0` | Cargo | Apache-2.0 OR BSL-1.0 OR MIT |
| `wasm-bindgen` | `0.2.126` | Cargo | MIT OR Apache-2.0 |
| `wasm-bindgen-futures` | `0.4.76` | Cargo | MIT OR Apache-2.0 |
| `wasm-bindgen-macro` | `0.2.126` | Cargo | MIT OR Apache-2.0 |
| `wasm-bindgen-macro-support` | `0.2.126` | Cargo | MIT OR Apache-2.0 |
| `wasm-bindgen-shared` | `0.2.126` | Cargo | MIT OR Apache-2.0 |
| `wasm-streams` | `0.4.2` | Cargo | MIT OR Apache-2.0 |
| `wasm-streams` | `0.5.0` | Cargo | MIT OR Apache-2.0 |
| `wayland-backend` | `0.3.16` | Cargo | MIT |
| `wayland-client` | `0.31.15` | Cargo | MIT |
| `wayland-protocols` | `0.32.13` | Cargo | MIT |
| `wayland-scanner` | `0.31.11` | Cargo | MIT |
| `wayland-sys` | `0.31.11` | Cargo | MIT |
| `web_atoms` | `0.2.5` | Cargo | MIT OR Apache-2.0 |
| `web-sys` | `0.3.103` | Cargo | MIT OR Apache-2.0 |
| `web-time` | `1.1.0` | Cargo | MIT OR Apache-2.0 |
| `webkit2gtk` | `2.0.2` | Cargo | MIT |
| `webkit2gtk-sys` | `2.0.2` | Cargo | MIT |
| `webpki-root-certs` | `1.0.12` | Cargo | CDLA-Permissive-2.0 |
| `webpki-roots` | `1.0.9` | Cargo | CDLA-Permissive-2.0 |
| `webview2-com` | `0.38.2` | Cargo | MIT |
| `webview2-com-macros` | `0.8.1` | Cargo | MIT |
| `webview2-com-sys` | `0.38.2` | Cargo | MIT |
| `weezl` | `0.1.12` | Cargo | MIT OR Apache-2.0 |
| `whoami` | `1.6.1` | Cargo | Apache-2.0 OR BSL-1.0 OR MIT |
| `wide` | `0.7.33` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `wide` | `1.7.1` | Cargo | Zlib OR Apache-2.0 OR MIT |
| `winapi` | `0.3.9` | Cargo | MIT/Apache-2.0 |
| `winapi-i686-pc-windows-gnu` | `0.4.0` | Cargo | MIT/Apache-2.0 |
| `winapi-util` | `0.1.11` | Cargo | Unlicense OR MIT |
| `winapi-x86_64-pc-windows-gnu` | `0.4.0` | Cargo | MIT/Apache-2.0 |
| `window-vibrancy` | `0.6.0` | Cargo | Apache-2.0 OR MIT |
| `windows` | `0.61.3` | Cargo | MIT OR Apache-2.0 |
| `windows_aarch64_gnullvm` | `0.42.2` | Cargo | MIT OR Apache-2.0 |
| `windows_aarch64_gnullvm` | `0.48.5` | Cargo | MIT OR Apache-2.0 |
| `windows_aarch64_gnullvm` | `0.52.6` | Cargo | MIT OR Apache-2.0 |
| `windows_aarch64_msvc` | `0.42.2` | Cargo | MIT OR Apache-2.0 |
| `windows_aarch64_msvc` | `0.48.5` | Cargo | MIT OR Apache-2.0 |
| `windows_aarch64_msvc` | `0.52.6` | Cargo | MIT OR Apache-2.0 |
| `windows_i686_gnu` | `0.42.2` | Cargo | MIT OR Apache-2.0 |
| `windows_i686_gnu` | `0.48.5` | Cargo | MIT OR Apache-2.0 |
| `windows_i686_gnu` | `0.52.6` | Cargo | MIT OR Apache-2.0 |
| `windows_i686_gnullvm` | `0.52.6` | Cargo | MIT OR Apache-2.0 |
| `windows_i686_msvc` | `0.42.2` | Cargo | MIT OR Apache-2.0 |
| `windows_i686_msvc` | `0.48.5` | Cargo | MIT OR Apache-2.0 |
| `windows_i686_msvc` | `0.52.6` | Cargo | MIT OR Apache-2.0 |
| `windows_x86_64_gnu` | `0.42.2` | Cargo | MIT OR Apache-2.0 |
| `windows_x86_64_gnu` | `0.48.5` | Cargo | MIT OR Apache-2.0 |
| `windows_x86_64_gnu` | `0.52.6` | Cargo | MIT OR Apache-2.0 |
| `windows_x86_64_gnullvm` | `0.42.2` | Cargo | MIT OR Apache-2.0 |
| `windows_x86_64_gnullvm` | `0.48.5` | Cargo | MIT OR Apache-2.0 |
| `windows_x86_64_gnullvm` | `0.52.6` | Cargo | MIT OR Apache-2.0 |
| `windows_x86_64_msvc` | `0.42.2` | Cargo | MIT OR Apache-2.0 |
| `windows_x86_64_msvc` | `0.48.5` | Cargo | MIT OR Apache-2.0 |
| `windows_x86_64_msvc` | `0.52.6` | Cargo | MIT OR Apache-2.0 |
| `windows-collections` | `0.2.0` | Cargo | MIT OR Apache-2.0 |
| `windows-core` | `0.61.2` | Cargo | MIT OR Apache-2.0 |
| `windows-core` | `0.62.2` | Cargo | MIT OR Apache-2.0 |
| `windows-future` | `0.2.1` | Cargo | MIT OR Apache-2.0 |
| `windows-implement` | `0.60.2` | Cargo | MIT OR Apache-2.0 |
| `windows-interface` | `0.59.3` | Cargo | MIT OR Apache-2.0 |
| `windows-link` | `0.1.3` | Cargo | MIT OR Apache-2.0 |
| `windows-link` | `0.2.1` | Cargo | MIT OR Apache-2.0 |
| `windows-numerics` | `0.2.0` | Cargo | MIT OR Apache-2.0 |
| `windows-registry` | `0.6.1` | Cargo | MIT OR Apache-2.0 |
| `windows-result` | `0.3.4` | Cargo | MIT OR Apache-2.0 |
| `windows-result` | `0.4.1` | Cargo | MIT OR Apache-2.0 |
| `windows-strings` | `0.4.2` | Cargo | MIT OR Apache-2.0 |
| `windows-strings` | `0.5.1` | Cargo | MIT OR Apache-2.0 |
| `windows-sys` | `0.45.0` | Cargo | MIT OR Apache-2.0 |
| `windows-sys` | `0.48.0` | Cargo | MIT OR Apache-2.0 |
| `windows-sys` | `0.52.0` | Cargo | MIT OR Apache-2.0 |
| `windows-sys` | `0.59.0` | Cargo | MIT OR Apache-2.0 |
| `windows-sys` | `0.61.2` | Cargo | MIT OR Apache-2.0 |
| `windows-targets` | `0.42.2` | Cargo | MIT OR Apache-2.0 |
| `windows-targets` | `0.48.5` | Cargo | MIT OR Apache-2.0 |
| `windows-targets` | `0.52.6` | Cargo | MIT OR Apache-2.0 |
| `windows-threading` | `0.1.0` | Cargo | MIT OR Apache-2.0 |
| `windows-version` | `0.1.7` | Cargo | MIT OR Apache-2.0 |
| `winnow` | `0.5.40` | Cargo | MIT |
| `winnow` | `0.7.15` | Cargo | MIT |
| `winnow` | `1.0.4` | Cargo | MIT |
| `winreg` | `0.55.0` | Cargo | MIT |
| `wit-bindgen` | `0.57.1` | Cargo | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `writeable` | `0.6.3` | Cargo | Unicode-3.0 |
| `wry` | `0.55.1` | Cargo | Apache-2.0 OR MIT |
| `wyz` | `0.5.1` | Cargo | MIT |
| `x11` | `2.21.0` | Cargo | MIT |
| `x11-dl` | `2.21.0` | Cargo | MIT |
| `xxhash-rust` | `0.8.21` | Cargo | BSL-1.0 |
| `yada` | `0.7.0` | Cargo | MIT OR Apache-2.0 |
| `yahoo_finance_api` | `4.1.0` | Cargo | MIT OR Apache-2.0 |
| `yoke` | `0.8.3` | Cargo | Unicode-3.0 |
| `yoke-derive` | `0.8.2` | Cargo | Unicode-3.0 |
| `zbus` | `5.18.0` | Cargo | MIT |
| `zbus_macros` | `5.18.0` | Cargo | MIT |
| `zbus_names` | `4.3.4` | Cargo | MIT |
| `zerocopy` | `0.8.55` | Cargo | BSD-2-Clause OR Apache-2.0 OR MIT |
| `zerocopy-derive` | `0.8.55` | Cargo | BSD-2-Clause OR Apache-2.0 OR MIT |
| `zerofrom` | `0.1.8` | Cargo | Unicode-3.0 |
| `zerofrom-derive` | `0.1.7` | Cargo | Unicode-3.0 |
| `zeroize` | `1.9.0` | Cargo | Apache-2.0 OR MIT |
| `zerotrie` | `0.2.4` | Cargo | Unicode-3.0 |
| `zerovec` | `0.11.6` | Cargo | Unicode-3.0 |
| `zerovec-derive` | `0.11.3` | Cargo | Unicode-3.0 |
| `zmij` | `1.0.23` | Cargo | MIT |
| `zvariant` | `5.13.1` | Cargo | MIT |
| `zvariant_derive` | `5.13.1` | Cargo | MIT |
| `zvariant_utils` | `3.5.0` | Cargo | MIT |

---

## 4. Node.js & Web Dependencies (42 packages)

| Package | Version | Ecosystem | Common License |
|---------|---------|-----------|----------------|
| `@eslint/js` | `^9` | npm | MIT / Apache-2.0 / ISC |
| `@radix-ui/react-dialog` | `^1.1` | npm | MIT / Apache-2.0 / ISC |
| `@radix-ui/react-dropdown-menu` | `^2.1` | npm | MIT / Apache-2.0 / ISC |
| `@radix-ui/react-popover` | `^1.1` | npm | MIT / Apache-2.0 / ISC |
| `@radix-ui/react-select` | `^2.1` | npm | MIT / Apache-2.0 / ISC |
| `@radix-ui/react-slot` | `^1.1` | npm | MIT / Apache-2.0 / ISC |
| `@radix-ui/react-toast` | `^1.2` | npm | MIT / Apache-2.0 / ISC |
| `@radix-ui/react-toggle` | `^1.1` | npm | MIT / Apache-2.0 / ISC |
| `@radix-ui/react-tooltip` | `^1.1` | npm | MIT / Apache-2.0 / ISC |
| `@tailwindcss/vite` | `^4` | npm | MIT / Apache-2.0 / ISC |
| `@tanstack/react-query` | `^5` | npm | MIT / Apache-2.0 / ISC |
| `@tauri-apps/api` | `^2` | npm | MIT / Apache-2.0 / ISC |
| `@tauri-apps/cli` | `^2` | npm | MIT / Apache-2.0 / ISC |
| `@tauri-apps/plugin-opener` | `^2` | npm | MIT / Apache-2.0 / ISC |
| `@tauri-apps/plugin-store` | `^2` | npm | MIT / Apache-2.0 / ISC |
| `@testing-library/jest-dom` | `^6` | npm | MIT / Apache-2.0 / ISC |
| `@testing-library/react` | `^16` | npm | MIT / Apache-2.0 / ISC |
| `@types/react` | `^19` | npm | MIT / Apache-2.0 / ISC |
| `@types/react-dom` | `^19` | npm | MIT / Apache-2.0 / ISC |
| `@vitejs/plugin-react` | `^4` | npm | MIT / Apache-2.0 / ISC |
| `class-variance-authority` | `^0.7` | npm | MIT / Apache-2.0 / ISC |
| `clsx` | `^2` | npm | MIT / Apache-2.0 / ISC |
| `eslint` | `^9` | npm | MIT / Apache-2.0 / ISC |
| `eslint-plugin-react-hooks` | `^5` | npm | MIT / Apache-2.0 / ISC |
| `eslint-plugin-react-refresh` | `^0.4` | npm | MIT / Apache-2.0 / ISC |
| `jsdom` | `^25` | npm | MIT / Apache-2.0 / ISC |
| `lucide-react` | `^0.400` | npm | MIT / Apache-2.0 / ISC |
| `next-themes` | `^0.4.6` | npm | MIT / Apache-2.0 / ISC |
| `prettier` | `^3` | npm | MIT / Apache-2.0 / ISC |
| `react` | `^19` | npm | MIT / Apache-2.0 / ISC |
| `react-dom` | `^19` | npm | MIT / Apache-2.0 / ISC |
| `react-hook-form` | `^7` | npm | MIT / Apache-2.0 / ISC |
| `react-router-dom` | `^7` | npm | MIT / Apache-2.0 / ISC |
| `recharts` | `^3.10.1` | npm | MIT / Apache-2.0 / ISC |
| `tailwind-merge` | `^2` | npm | MIT / Apache-2.0 / ISC |
| `tailwindcss` | `^4` | npm | MIT / Apache-2.0 / ISC |
| `typescript` | `^5.7` | npm | MIT / Apache-2.0 / ISC |
| `typescript-eslint` | `^8` | npm | MIT / Apache-2.0 / ISC |
| `vite` | `^6` | npm | MIT / Apache-2.0 / ISC |
| `vitest` | `^3` | npm | MIT / Apache-2.0 / ISC |
| `zod` | `^3` | npm | MIT / Apache-2.0 / ISC |
| `zustand` | `^5` | npm | MIT / Apache-2.0 / ISC |

---

## 5. License Text and Non-Permissive Components

Most bundled third-party libraries are provided under the MIT, Apache 2.0, or a
dual MIT/Apache-2.0 license. Full copies of upstream license declarations are
distributed inside each crate's source package.

Not every dependency is MIT or Apache-2.0. Section 3 reports each crate's own
declaration, which includes:

- **MPL-2.0** (file-level copyleft) — e.g. `selectors`, `cssparser`,
  `option-ext`. MPL-2.0 permits combination with AGPL-3.0 code provided the
  MPL-covered files themselves remain available in source form; they are
  unmodified crates from crates.io.
- **BSL-1.0** and **Unlicense** — permissive; no obligations beyond notice.
- **`r-efi`**, **`wasite`**, **`whoami`** and **`ryu`** — dual/triple licensed
  with a permissive option; AlphaForge relies on that option.
- **Unicode-3.0** — used by the Unicode tables vendored in `unicode-*` crates.

No GPL-only or AGPL-only third-party crate is present. This file is generated,
so do not edit it by hand: run `pnpm attribution:generate`.
