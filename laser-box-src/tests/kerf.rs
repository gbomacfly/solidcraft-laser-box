use laser_box::boxes::{build, Kind};
#[test]
fn kerf_grows_outline_and_shrinks_holes() {
    let pr = laser_box::plan::params_from(Kind::Hinge, &serde_json::json!({"breite": 100.0, "tiefe": 80.0, "hoehe": 60.0})).unwrap();
    let b = build(&pr).unwrap();
    for pn in &b.panels {
        let s = pn.shape();
        let k = s.with_kerf(0.1);
        let (a, z) = s.bbox();
        let (ka, kz) = k.bbox();
        assert!(((kz.x - ka.x) - (z.x - a.x) - 0.2).abs() < 1e-6, "{} Breite", pn.name);
        assert!(((kz.y - ka.y) - (z.y - a.y) - 0.2).abs() < 1e-6, "{} Höhe", pn.name);
        assert!(k.outer.area() > s.outer.area());
        for (h0, h1) in s.holes.iter().zip(&k.holes) {
            assert!(h1.area().abs() < h0.area().abs(), "{} Loch", pn.name);
        }
        for (c0, c1) in s.circles.iter().zip(&k.circles) {
            assert!((c0.1 - c1.1 - 0.1).abs() < 1e-9);
        }
        // jede gerade Kante wird um genau 0,1 verschoben: Fläche wächst um ≈ Umfang·0,1
        let per: f64 = { let p = s.outer.polyline(32); (0..p.len()).map(|i| p[i].dist(p[(i+1)%p.len()])).sum() };
        let grow = k.outer.area() - s.outer.area();
        assert!((grow - per * 0.1).abs() < per * 0.1 * 0.05, "{}: Zuwachs {} statt ≈{}", pn.name, grow, per * 0.1);
    }
}
