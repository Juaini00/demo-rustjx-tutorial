mod posts;

fn main() -> std::io::Result<()> {
    rustjx::app!().serve()
}
