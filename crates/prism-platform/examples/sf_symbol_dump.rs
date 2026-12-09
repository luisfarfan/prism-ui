//! Writes an SF Symbol rendered by `prism_platform::sf_symbol` to a PNG.
//! `cargo run -p prism-platform --example sf_symbol_dump -- star.fill out.png`
fn main() {
    let mut args = std::env::args().skip(1);
    let name = args.next().unwrap_or_else(|| "star.fill".into());
    let out = args.next().unwrap_or_else(|| "symbol.png".into());
    match prism_platform::sf_symbol(&name, 20.0, 0.0, [0.9, 0.2, 0.2, 1.0], 2.0) {
        Some(img) => {
            std::fs::write(&out, &img.png).expect("write png");
            println!("{name}: {}x{} -> {out}", img.width, img.height);
        }
        None => println!("{name}: unavailable"),
    }
}
