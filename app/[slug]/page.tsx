type Post = { slug: string; title: string; excerpt: string; body: string };

export default function PostPage({ post }: { post: Post }) {
  return (
    <article>
      <p>
        <a data-rustjx-link href="/">Semua catatan</a>
      </p>
      <h1>{post.title}</h1>
      <p className="excerpt">{post.excerpt}</p>
      <p>{post.body}</p>
    </article>
  );
}
