fn main() {
    // Cargo can't watch a directory for the `migrations!` macro, so rebuild when one is added.
    println!("cargo::rerun-if-changed=database/migrations");
}
