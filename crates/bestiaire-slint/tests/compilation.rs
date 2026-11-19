//! Le kit compile seul, sans erreur ni avertissement, avec la bibliothèque « bestiaire »
//! déclarée comme dans une application (la galerie importe chaque composant).

use slint_interpreter::{Compiler, DiagnosticLevel};

#[test]
fn la_galerie_et_le_kit_compilent() {
    let mut compiler = Compiler::default();
    compiler.set_library_paths(bestiaire_slint::library_paths());
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/galerie.slint");
    let result = spin_on(compiler.build_from_path(path));
    let messages: Vec<String> = result
        .diagnostics()
        .filter(|d| matches!(d.level(), DiagnosticLevel::Error | DiagnosticLevel::Warning))
        .map(|d| d.to_string())
        .collect();
    assert!(messages.is_empty(), "{messages:#?}");
    assert!(result.component("Galerie").is_some());
}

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
