//! Courbes : valeurs → commandes de tracé (façon SVG) dans une boîte de 1000 × 1000, et
//! échelles rondes. `LineChart` (kit/line-chart.slint) étire la boîte sur la zone du graphique.
//!
//! Les nombres sont écrits par Rust (`format!`), donc toujours avec un point décimal :
//! le piège de la virgule française ne concerne que les tracés composés en Slint.

/// Un nombre rond ≥ v : 1, 2, 2,5, 5 × 10ⁿ.
pub fn nice_ceil(v: f64) -> f64 {
    if v <= 0.0 {
        return 1.0;
    }
    let p = 10f64.powf(v.log10().floor());
    for m in [1.0, 2.0, 2.5, 5.0, 10.0] {
        if m * p >= v {
            return m * p;
        }
    }
    10.0 * p
}

/// Un nombre rond d'octets ≥ v, pour des graduations en 1, 2, 4, 8 Go.
pub fn nice_bytes_ceil(v: f64) -> f64 {
    if v <= 0.0 {
        return 1024.0;
    }
    let p = 1024f64.powf((v.ln() / 1024f64.ln()).floor());
    for m in [
        1.0, 2.0, 4.0, 8.0, 16.0, 20.0, 40.0, 80.0, 100.0, 200.0, 400.0, 800.0, 1024.0,
    ] {
        if m * p >= v {
            return m * p;
        }
    }
    1024.0 * p
}

/// Commandes de tracé d'une série (interrompue là où une valeur manque).
pub fn path(values: &[Option<f64>], top: f64) -> String {
    let n = values.len();
    let mut out = String::with_capacity(n * 14);
    let mut pen = false;
    for (i, v) in values.iter().enumerate() {
        let Some(v) = v else {
            pen = false;
            continue;
        };
        let x = if n <= 1 {
            1000.0
        } else {
            i as f64 * 1000.0 / (n - 1) as f64
        };
        let y = 1000.0 - (v.min(top).max(0.0) / top) * 1000.0;
        out.push_str(if pen { "L" } else { "M" });
        out.push_str(&format!("{x:.1} {y:.1} "));
        pen = true;
    }
    out
}

/// Comme [`path`], découpé en tirets le long de x (dans la boîte large de 1000) : `on`
/// unités tracées, `off` unités sautées. Le `Path` de Slint n'a pas de pointillés.
pub fn dashed_path(values: &[Option<f64>], top: f64, on: f64, off: f64) -> String {
    let n = values.len();
    let at = |i: usize, v: f64| {
        let x = if n <= 1 {
            1000.0
        } else {
            i as f64 * 1000.0 / (n - 1) as f64
        };
        (x, 1000.0 - (v.min(top).max(0.0) / top) * 1000.0)
    };
    let mut out = String::with_capacity(n * 16);
    // Où l'on en est du motif : trait ou blanc, et ce qu'il en reste.
    let (mut drawing, mut left) = (true, on);
    let mut pen = false;
    for i in 1..n {
        let (Some(a), Some(b)) = (values[i - 1], values[i]) else {
            pen = false;
            continue;
        };
        let ((x0, y0), (x1, y1)) = (at(i - 1, a), at(i, b));
        let dx = x1 - x0;
        let mut done = 0.0;
        while done < dx {
            let step = left.min(dx - done);
            let (xa, ya) = (x0 + done, y0 + (y1 - y0) * done / dx);
            let (xb, yb) = (x0 + done + step, y0 + (y1 - y0) * (done + step) / dx);
            if drawing {
                if !pen {
                    out.push_str(&format!("M{xa:.1} {ya:.1} "));
                }
                out.push_str(&format!("L{xb:.1} {yb:.1} "));
                pen = true;
            }
            done += step;
            left -= step;
            if left <= 1e-9 {
                drawing = !drawing;
                left = if drawing { on } else { off };
                pen = false;
            }
        }
    }
    out
}

/// Position (0 en haut – 1 en bas) d'une valeur sur l'échelle.
pub fn y(v: f64, top: f64) -> f32 {
    (1.0 - (v.min(top).max(0.0) / top)) as f32
}

/// Cinq libellés de graduation, du haut de l'échelle jusqu'à 0.
pub fn ticks(top: f64, format: impl Fn(f64) -> String) -> Vec<String> {
    [1.0, 0.75, 0.5, 0.25, 0.0].iter().map(|f| format(top * f)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_break_on_gaps() {
        let p = path(&[Some(0.0), Some(50.0), None, Some(100.0)], 100.0);
        assert_eq!(p, "M0.0 1000.0 L333.3 500.0 M1000.0 0.0 ");
    }

    #[test]
    fn dashes_alternate() {
        let p = dashed_path(&[Some(0.0), Some(0.0)], 100.0, 400.0, 200.0);
        assert_eq!(p, "M0.0 1000.0 L400.0 1000.0 M600.0 1000.0 L1000.0 1000.0 ");
    }

    #[test]
    fn scales_are_round() {
        assert_eq!(nice_ceil(73.0), 100.0);
        assert_eq!(nice_ceil(2.2), 2.5);
        assert_eq!(
            nice_bytes_ceil(3.5 * 1024.0 * 1024.0 * 1024.0),
            4.0 * 1024.0 * 1024.0 * 1024.0
        );
    }

    #[test]
    fn les_valeurs_sont_bornees() {
        assert_eq!(y(150.0, 100.0), 0.0);
        assert_eq!(y(-5.0, 100.0), 1.0);
        assert_eq!(y(25.0, 100.0), 0.75);
        assert_eq!(path(&[Some(250.0)], 100.0), "M1000.0 0.0 ");
    }

    #[test]
    fn les_pointilles_s_arretent_aux_trous() {
        let p = dashed_path(&[Some(0.0), None, Some(0.0)], 100.0, 100.0, 100.0);
        assert!(p.is_empty(), "{p}");
    }

    #[test]
    fn graduations_du_haut_vers_zero() {
        assert_eq!(ticks(100.0, |v| format!("{v}")), ["100", "75", "50", "25", "0"]);
        assert_eq!(nice_ceil(0.0), 1.0);
        assert_eq!(nice_bytes_ceil(0.0), 1024.0);
    }

    #[test]
    fn jamais_de_virgule_decimale() {
        let p = path(&[Some(1.0), Some(33.3), Some(66.6)], 100.0);
        assert!(!p.contains(','), "{p}");
    }
}
