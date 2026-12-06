def main [article: string, level: string] {
    cargo build --release --bin $article --features $level;
    cp $"./target/riscv32imc-esp-espidf/release/($article)" bin
}
