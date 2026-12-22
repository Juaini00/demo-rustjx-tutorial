type PostSummary = { slug: string; title: string; excerpt: string };

export default function Home({ posts }: { posts: PostSummary[] }) {
  return (
    <main>
      <h1>Catatan</h1>
      <p>Daftar catatan contoh. Data dimuat dari Rust di <code>app/page.rs</code>.</p>
      <ul className="posts">
        {posts.map((post) => (
          <li key={post.slug}>
            <a data-rustjx-link href={`/${post.slug}`}>{post.title}</a>
            <p>{post.excerpt}</p>
          </li>
        ))}
      </ul>
    </main>
  );
}
