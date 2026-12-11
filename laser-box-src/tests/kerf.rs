use laser_box::boxes::{build, Kind, Params};
#[test]
fn kerf_grows_outline_and_shrinks_holes() {
    let pr = Params { kind: Kind::Hinge, x: 100.0, y: 80.0, h: 60.0, outside: false, t: 3.0, finger: 0.0,
        sx: vec![48.5, 48.5], sy: vec![], divider_h: 0.0, grip: true, clearance: 0.5, rail_h: 0.0, pin: 3.0, lid_h: 0.0, kerf_from: 0.0, kerf_to: 0.3, kerf_step: 0.05, strip: true };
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
