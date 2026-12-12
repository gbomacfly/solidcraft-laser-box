//! „Maße sind Außenmaße“: das ganze Teil passt genau in Breite × Tiefe × Höhe.
use laser_box::boxes::{Kind, build, extent};

#[test]
fn outer_size_matches_request() {
    for kind in [
        Kind::Closed, Kind::Open, Kind::Sliding, Kind::Hinge, Kind::TwoPiece, Kind::Based, Kind::Crate,
        Kind::Half, Kind::Uneven, Kind::Enclosure,
    ] {
        let v = serde_json::json!({"breite": 150.0, "tiefe": 120.0, "hoehe": 90.0, "eckhoehen": "90, 90, 50, 50", "aussenmasse": true});
        let pr = laser_box::plan::params_from(kind, &v).unwrap();
        let b = build(&pr).unwrap_or_else(|e| panic!("{kind:?}: {e}"));
        let (lo, hi) = extent(&b.panels);
        let size = [hi.x - lo.x, hi.y - lo.y, hi.z - lo.z];
        for (got, want) in size.iter().zip([150.0, 120.0, 90.0]) {
            assert!((got - want).abs() < 1e-6, "{kind:?}: außen {size:?} statt 150 × 120 × 90");
        }
    }
}

#[test]
fn outer_size_too_small_is_reported() {
    let v = serde_json::json!({"breite": 20.0, "tiefe": 20.0, "hoehe": 20.0, "aussenmasse": true});
    let pr = laser_box::plan::params_from(Kind::Hinge, &v).unwrap();
    assert!(build(&pr).is_err());
}
