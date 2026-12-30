//! Une carte plus haute que 32 767 pixels (une longue liste dedans) se dessine sans
//! faire paniquer le rendu logiciel de Slint : plantage de Vigil à l'affichage de
//! l'arbre d'un disque, dès 125 % d'échelle.

use std::rc::Rc;

use i_slint_core::graphics::Rgb8Pixel;
use i_slint_core::platform::{Platform, PlatformError};
use i_slint_core::window::WindowAdapter;
use i_slint_renderer_software::{MinimalSoftwareWindow, RepaintBufferType};
use slint_interpreter::{Compiler, ComponentHandle, Value};

struct SansEcran(Rc<MinimalSoftwareWindow>);

impl Platform for SansEcran {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.0.clone())
    }
}

const SOURCE: &str = r#"
import { Card } from "@bestiaire/kit.slint";
export component Essai inherits Window {
    in property <length> defilement;
    width: 200px;
    height: 200px;
    Flickable {
        viewport-height: 45000px;
        viewport-y: root.defilement;
        Card { x: 10px; y: 10px; width: 180px; height: 44000px; surface: #336699; Text { text: "a"; } }
    }
}
"#;

#[test]
fn une_carte_tres_haute_se_dessine() {
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    window.set_size(slint_interpreter::PhysicalSize::new(200, 200));
    i_slint_core::platform::set_platform(Box::new(SansEcran(window.clone()))).unwrap();

    let mut compiler = Compiler::default();
    compiler.set_library_paths(bestiaire_slint::library_paths());
    let result = spin_on(compiler.build_from_source(SOURCE.into(), Default::default()));
    let essai = result.component("Essai").expect("compile").create().unwrap();
    essai.show().unwrap();

    // Le haut, une jonction entre deux morceaux, le milieu, et le bas.
    for y in [0.0, -7_900.0, -20_000.0, -33_000.0, -43_800.0] {
        essai.set_property("defilement", Value::Number(y)).unwrap();
        i_slint_core::platform::update_timers_and_animations();
        window.request_redraw();
        let mut pixels = vec![Rgb8Pixel::default(); 200 * 200];
        window.draw_if_needed(|r| {
            r.render(&mut pixels, 200);
        });
        // Le fond de la carte, au centre, sans trou.
        for ligne in 60..140 {
            assert_eq!(
                pixels[ligne * 200 + 150],
                Rgb8Pixel::new(0x33, 0x66, 0x99),
                "défilement {y}, ligne {ligne}"
            );
        }
    }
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
