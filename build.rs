//! sqlx bindet die Migrationen beim Übersetzen ein. Eine neue oder geänderte Migration muss den
//! Bau deshalb erneuern, damit Werkstatt und Tests dasselbe Schema prüfen.

fn main() {
    println!("cargo:rerun-if-changed=migrationen");
    println!("cargo:rerun-if-changed=build.rs");
}
