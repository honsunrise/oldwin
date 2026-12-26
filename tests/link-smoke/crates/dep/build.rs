fn main() {
    // Library-only crates must not call oldwin::overwrite_subsystem, which emits
    // cargo:rustc-link-arg-bins and is rejected by Cargo without a binary target.
    oldwin::inject();
}
