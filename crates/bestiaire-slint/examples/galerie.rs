//! Galerie du kit Slint : `cargo run -p bestiaire-slint --example galerie [-- --clair]`.
//!
//! L'interpréteur de Slint lit `galerie.slint` à l'exécution, avec la bibliothèque
//! « bestiaire » déclarée comme dans le build.rs d'une application.

use slint_interpreter::{Compiler, ComponentHandle, Value};

fn main() {
    let mut compiler = Compiler::default();
    compiler.set_library_paths(bestiaire_slint::library_paths());
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/galerie.slint");
    let result = spin_on(compiler.build_from_path(path));
    for d in result.diagnostics() {
        eprintln!("{d}");
    }
    let definition = result.component("Galerie").expect("la galerie ne compile pas");
    let instance = definition.create().expect("fenêtre impossible à créer");
    let clair = std::env::args().any(|a| a == "--clair");
    instance
        .set_global_property("Theme", "dark", Value::Bool(!clair))
        .expect("Theme.dark");
    instance.run().expect("boucle d'événements");
}

/// La compilation est un futur sans attente réelle : on le fait tourner sur place.
fn spin_on<F: std::future::Future>(future: F) -> F::Output {
    use std::task::{Context, Poll, Waker};
    let mut future = std::pin::pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = future.as_mut().poll(&mut cx) {
            return v;
        }
    }
}
