// Data contoh saja. Tidak berasal dari sistem klien atau data pribadi.
use serde::Serialize;

#[derive(Serialize, Clone)]
pub struct Post {
    pub slug: &'static str,
    pub title: &'static str,
    pub excerpt: &'static str,
    pub body: &'static str,
}

#[derive(Serialize)]
pub struct PostSummary {
    pub slug: &'static str,
    pub title: &'static str,
    pub excerpt: &'static str,
}

const POSTS: &[Post] = &[
    Post {
        slug: "mulai-dengan-rustjx",
        title: "Mulai dengan RustJX",
        excerpt: "Satu halaman React, dirender oleh server Rust.",
        body: "Halaman daftar ini memuat datanya dari Rust sebelum React menampilkannya.",
    },
    Post {
        slug: "halaman-detail",
        title: "Halaman detail",
        excerpt: "Rute [slug] membaca parameter dari URL.",
        body: "Loader Rust mencari catatan berdasarkan slug. Jika tidak ada, server mengirim 404.",
    },
    Post {
        slug: "satu-executable",
        title: "Satu executable",
        excerpt: "Build menghasilkan satu file yang bisa langsung dijalankan.",
        body: "Bundel React dan stylesheet disematkan ke dalam binary Rust.",
    },
];

pub fn summaries() -> Vec<PostSummary> {
    POSTS
        .iter()
        .map(|p| PostSummary { slug: p.slug, title: p.title, excerpt: p.excerpt })
        .collect()
}

pub fn find(slug: &str) -> Option<Post> {
    POSTS.iter().find(|p| p.slug == slug).cloned()
}
