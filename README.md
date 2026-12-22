# demo-rustjx-tutorial

A small example app for a RustJX tutorial: a list page, a `[slug]` detail page, a layout, and a 404 page. Pages are React (TSX), and their data is loaded in Rust (`page.rs`). **All data is sample data.**

Contoh aplikasi kecil untuk tutorial RustJX: halaman daftar, halaman detail `[slug]`, layout, dan halaman 404. Halaman ditulis di React (TSX), dan datanya dimuat di Rust (`page.rs`). **Semua data hanya contoh.**

## Requirements / Prasyarat

- Rust toolchain. Tested on macOS (Apple M4) with rustc 1.97.1. On rustc 1.94.1, `cargo install cargo-rustjx --locked` failed because dependencies require rustc 1.97.0.
- Node.js (tested with v24.19.0).

## Run / Jalankan

```sh
cargo install cargo-rustjx --locked
cargo rustjx dev            # http://127.0.0.1:3000
```

Build one executable / Build satu executable:

```sh
cargo rustjx build
cargo build --locked --release
./target/release/demo-rustjx-tutorial
```

Pages / Halaman:

| URL | File | Data |
|---|---|---|
| `/` | `app/page.tsx`, `app/page.rs` | list from `src/posts.rs` / daftar dari `src/posts.rs` |
| `/<slug>` | `app/[slug]/page.tsx`, `app/[slug]/page.rs` | one post, 404 if the slug is unknown / satu catatan, 404 jika slug tidak ada |
| anything else / lainnya | `app/not-found.tsx` | 404 page / halaman 404 |

## Structure / Struktur

```
app/
  layout.tsx          root layout (navigation) / layout utama
  not-found.tsx       404 page / halaman 404
  page.tsx, page.rs   list page and its Rust loader / halaman daftar dan loader Rust
  [slug]/page.tsx     detail page / halaman detail
  [slug]/page.rs      detail loader / loader detail
src/
  main.rs
  posts.rs            sample data (not real data) / data contoh (bukan data nyata)
.rustjx.config        default language `id` / bahasa default `id`
```

## License / Lisensi

MIT. See / Lihat [LICENSE](LICENSE).
