//! 2D-Geometrie: geschlossene Konturen aus Linien und Kreisbögen, Kerf-Versatz und SVG-Ausgabe.

use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct P {
    pub x: f64,
    pub y: f64,
}

pub fn p(x: f64, y: f64) -> P {
    P { x, y }
}

impl P {
    pub fn add(self, o: P) -> P {
        p(self.x + o.x, self.y + o.y)
    }
    pub fn sub(self, o: P) -> P {
        p(self.x - o.x, self.y - o.y)
    }
    pub fn mul(self, k: f64) -> P {
        p(self.x * k, self.y * k)
    }
    pub fn dot(self, o: P) -> f64 {
        self.x * o.x + self.y * o.y
    }
    pub fn cross(self, o: P) -> f64 {
        self.x * o.y - self.y * o.x
    }
    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> P {
        let l = self.len();
        if l < 1e-12 { self } else { self.mul(1.0 / l) }
    }
    /// Rechte Normale (bei CCW-Umlauf zeigt sie nach außen).
    pub fn right(self) -> P {
        p(self.y, -self.x)
    }
    pub fn dist(self, o: P) -> f64 {
        self.sub(o).len()
    }
}

/// Ein Knoten einer Kontur. Die Kante zum nächsten Knoten ist eine Gerade oder,
/// mit `arc`, ein Kreisbogen um `center` (gegen den Uhrzeigersinn bei `ccw`).
#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub p: P,
    pub arc: Option<(P, bool)>,
}

pub fn line(pt: P) -> Node {
    Node { p: pt, arc: None }
}

pub fn arc(pt: P, center: P, ccw: bool) -> Node {
    Node { p: pt, arc: Some((center, ccw)) }
}

#[derive(Clone, Debug, Default)]
pub struct Contour {
    pub nodes: Vec<Node>,
}

impl Contour {
    /// Entfernt doppelte Punkte und Punkte auf einer Geraden zwischen zwei Nachbarn.
    pub fn cleaned(&self) -> Contour {
        let mut v: Vec<Node> = Vec::new();
        for n in &self.nodes {
            if let Some(last) = v.last_mut() {
                if last.p.dist(n.p) < 1e-9 {
                    // gleicher Punkt: der neue Bogen (falls vorhanden) ersetzt den alten
                    if n.arc.is_some() {
                        last.arc = n.arc;
                    }
                    continue;
                }
            }
            v.push(*n);
        }
        while v.len() > 1 && v[0].p.dist(v[v.len() - 1].p) < 1e-9 {
            let l = v.pop().unwrap();
            if l.arc.is_some() && v[0].arc.is_none() {
                // Bogen des letzten Knotens beginnt am ersten Punkt
                v[0].arc = l.arc;
            }
        }
        // kollineare Zwischenpunkte entfernen (nur zwischen zwei Geraden)
        let mut changed = true;
        while changed && v.len() > 3 {
            changed = false;
            let n = v.len();
            for i in 0..n {
                let prev = v[(i + n - 1) % n];
                let cur = v[i];
                let next = v[(i + 1) % n];
                if prev.arc.is_none() && cur.arc.is_none() {
                    let a = cur.p.sub(prev.p);
                    let b = next.p.sub(cur.p);
                    if a.cross(b).abs() < 1e-9 * (a.len() + b.len()).max(1.0) && a.dot(b) > 0.0 {
                        v.remove(i);
                        changed = true;
                        break;
                    }
                }
            }
        }
        Contour { nodes: v }
    }

    /// Vorzeichenbehaftete Fläche (Bögen als Sehnen angenähert genügt für die Orientierung).
    pub fn area(&self) -> f64 {
        let pts = self.polyline(8);
        let n = pts.len();
        let mut a = 0.0;
        for i in 0..n {
            a += pts[i].cross(pts[(i + 1) % n]);
        }
        a / 2.0
    }

    pub fn reversed(&self) -> Contour {
        let n = self.nodes.len();
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            // Knoten i in umgekehrter Reihenfolge; Kante von nodes[i+1] nach nodes[i]
            let j = (n - i) % n;
            let from = self.nodes[j];
            let prev = self.nodes[(j + n - 1) % n];
            out.push(Node { p: from.p, arc: prev.arc.map(|(c, ccw)| (c, !ccw)) });
        }
        Contour { nodes: out }
    }

    pub fn oriented(&self, ccw: bool) -> Contour {
        if (self.area() > 0.0) == ccw { self.clone() } else { self.reversed() }
    }

    /// Punkte entlang der Kontur, Bögen in `seg` Stücke zerlegt.
    pub fn polyline(&self, seg: usize) -> Vec<P> {
        let n = self.nodes.len();
        let mut out = Vec::new();
        for i in 0..n {
            let a = self.nodes[i];
            let b = self.nodes[(i + 1) % n];
            out.push(a.p);
            if let Some((c, ccw)) = a.arc {
                let r = a.p.dist(c);
                let a0 = (a.p.y - c.y).atan2(a.p.x - c.x);
                let mut a1 = (b.p.y - c.y).atan2(b.p.x - c.x);
                if ccw {
                    while a1 <= a0 {
                        a1 += std::f64::consts::TAU;
                    }
                } else {
                    while a1 >= a0 {
                        a1 -= std::f64::consts::TAU;
                    }
                }
                for k in 1..seg {
                    let t = a0 + (a1 - a0) * k as f64 / seg as f64;
                    out.push(p(c.x + r * t.cos(), c.y + r * t.sin()));
                }
            }
        }
        out
    }

    /// Umschließendes Rechteck, Bögen exakt (Knoten plus die Extrempunkte, die ein Bogen überstreicht).
    pub fn bbox(&self) -> (P, P) {
        let mut lo = p(f64::MAX, f64::MAX);
        let mut hi = p(f64::MIN, f64::MIN);
        let mut add = |q: P| {
            lo = p(lo.x.min(q.x), lo.y.min(q.y));
            hi = p(hi.x.max(q.x), hi.y.max(q.y));
        };
        let n = self.nodes.len();
        for i in 0..n {
            let a = self.nodes[i];
            add(a.p);
            if let Some((c, ccw)) = a.arc {
                let b = self.nodes[(i + 1) % n].p;
                let r = a.p.dist(c);
                let a0 = (a.p.y - c.y).atan2(a.p.x - c.x);
                let a1 = (b.y - c.y).atan2(b.x - c.x);
                let mut sweep = if ccw { a1 - a0 } else { a0 - a1 };
                while sweep <= 1e-9 {
                    sweep += std::f64::consts::TAU;
                }
                for k in 0..4 {
                    let ang = k as f64 * std::f64::consts::FRAC_PI_2;
                    let d = if ccw { ang - a0 } else { a0 - ang }.rem_euclid(std::f64::consts::TAU);
                    if d <= sweep {
                        add(p(c.x + r * ang.cos(), c.y + r * ang.sin()));
                    }
                }
            }
        }
        (lo, hi)
    }

    pub fn translated(&self, d: P) -> Contour {
        Contour {
            nodes: self.nodes.iter().map(|n| Node { p: n.p.add(d), arc: n.arc.map(|(c, w)| (c.add(d), w)) }).collect(),
        }
    }

    /// Versatz um `k` nach rechts (bei CCW nach außen, bei CW nach innen).
    pub fn offset_right(&self, k: f64) -> Contour {
        if k.abs() < 1e-12 {
            return self.clone();
        }
        let n = self.nodes.len();
        // Primitive: Gerade (Punkt, Richtung) oder Kreis (Mittelpunkt, Radius)
        #[derive(Clone, Copy)]
        enum Prim {
            L(P, P),
            C(P, f64),
        }
        let mut prims = Vec::with_capacity(n);
        for i in 0..n {
            let a = self.nodes[i];
            let b = self.nodes[(i + 1) % n];
            match a.arc {
                None => {
                    let d = b.p.sub(a.p).norm();
                    prims.push(Prim::L(a.p.add(d.right().mul(k)), d));
                }
                Some((c, ccw)) => {
                    let r = a.p.dist(c);
                    // CCW-Bogen: rechts liegt außen
                    prims.push(Prim::C(c, if ccw { r + k } else { r - k }));
                }
            }
        }
        fn tangent_point(pr: &Prim, near: P) -> P {
            match *pr {
                Prim::L(q, d) => q.add(d.mul(near.sub(q).dot(d))),
                Prim::C(c, r) => c.add(near.sub(c).norm().mul(r)),
            }
        }
        fn inter(a: &Prim, b: &Prim, near: P) -> Option<P> {
            match (*a, *b) {
                (Prim::L(p1, d1), Prim::L(p2, d2)) => {
                    let den = d1.cross(d2);
                    if den.abs() < 1e-9 {
                        return None;
                    }
                    let t = p2.sub(p1).cross(d2) / den;
                    Some(p1.add(d1.mul(t)))
                }
                (Prim::L(q, d), Prim::C(c, r)) | (Prim::C(c, r), Prim::L(q, d)) => {
                    let f = q.sub(c);
                    let bq = f.dot(d);
                    let cq = f.dot(f) - r * r;
                    let disc = bq * bq - cq;
                    if disc < -1e-9 {
                        return None;
                    }
                    let s = disc.max(0.0).sqrt();
                    let x1 = q.add(d.mul(-bq + s));
                    let x2 = q.add(d.mul(-bq - s));
                    Some(if x1.dist(near) < x2.dist(near) { x1 } else { x2 })
                }
                (Prim::C(c1, r1), Prim::C(c2, r2)) => {
                    let dv = c2.sub(c1);
                    let d = dv.len();
                    if d < 1e-9 {
                        return None;
                    }
                    let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
                    let h2 = r1 * r1 - a * a;
                    if h2 < -1e-9 {
                        return None;
                    }
                    let h = h2.max(0.0).sqrt();
                    let m = c1.add(dv.mul(a / d));
                    let perp = p(-dv.y / d, dv.x / d);
                    let x1 = m.add(perp.mul(h));
                    let x2 = m.sub(perp.mul(h));
                    Some(if x1.dist(near) < x2.dist(near) { x1 } else { x2 })
                }
            }
        }
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let prev = &prims[(i + n - 1) % n];
            let cur = &prims[i];
            let v = self.nodes[i].p;
            // Näherungspunkt: Versatz entlang der gemittelten Normalen
            let guess = tangent_point(cur, v);
            let q = match inter(prev, cur, guess) {
                Some(x) if x.dist(v) < 4.0 * k.abs() + 1e-6 => x,
                _ => guess,
            };
            let arc = match (self.nodes[i].arc, cur) {
                (Some((c, ccw)), _) => Some((c, ccw)),
                _ => None,
            };
            out.push(Node { p: q, arc });
        }
        Contour { nodes: out }
    }

    /// SVG-Pfad. Die y-Achse wird gespiegelt, weil SolidCraft beim SVG-Import y nach unten liest.
    pub fn svg_path(&self, s: &mut String) {
        let n = self.nodes.len();
        if n == 0 {
            return;
        }
        let f = |v: f64| {
            let r = (v * 1_000_000.0).round() / 1_000_000.0;
            if r == 0.0 { 0.0 } else { r }
        };
        let _ = write!(s, "M{} {}", f(self.nodes[0].p.x), f(-self.nodes[0].p.y));
        for i in 0..n {
            let a = self.nodes[i];
            let b = self.nodes[(i + 1) % n];
            match a.arc {
                None => {
                    if i + 1 < n {
                        let _ = write!(s, " L{} {}", f(b.p.x), f(-b.p.y));
                    }
                }
                Some((c, ccw)) => {
                    let r = a.p.dist(c);
                    // Winkel des Bogens bestimmen (für das large-arc-Flag)
                    let a0 = (a.p.y - c.y).atan2(a.p.x - c.x);
                    let a1 = (b.p.y - c.y).atan2(b.p.x - c.x);
                    let mut sweep = if ccw { a1 - a0 } else { a0 - a1 };
                    while sweep <= 1e-9 {
                        sweep += std::f64::consts::TAU;
                    }
                    let large = if sweep > std::f64::consts::PI { 1 } else { 0 };
                    // y gespiegelt: CCW wird im SVG zu sweep-flag 0
                    let sw = if ccw { 0 } else { 1 };
                    let _ = write!(s, " A{} {} 0 {} {} {} {}", f(r), f(r), large, sw, f(b.p.x), f(-b.p.y));
                }
            }
        }
        s.push_str(" Z");
    }
}

/// Ein flaches Teil: Außenkontur (CCW), Löcher (CW) und runde Löcher.
#[derive(Clone, Debug, Default)]
pub struct Shape {
    pub outer: Contour,
    pub holes: Vec<Contour>,
    pub circles: Vec<(P, f64)>,
    /// offene Schnittlinien (nur im Laser-Layout, z. B. Trennschnitte des Messstreifens)
    pub lines: Vec<(P, P)>,
}

impl Shape {
    pub fn normalized(&self) -> Shape {
        Shape {
            outer: self.outer.cleaned().oriented(true),
            holes: self.holes.iter().map(|h| h.cleaned().oriented(false)).collect(),
            circles: self.circles.clone(),
            lines: self.lines.clone(),
        }
    }

    /// Kerf-Ausgleich: Material wächst um `k` (Außenkontur größer, Löcher kleiner).
    pub fn with_kerf(&self, k: f64) -> Shape {
        let s = self.normalized();
        Shape {
            outer: s.outer.offset_right(k),
            holes: s.holes.iter().map(|h| h.offset_right(k)).collect(),
            circles: s.circles.iter().map(|&(c, r)| (c, (r - k).max(0.05))).collect(),
            lines: s.lines.clone(),
        }
    }

    pub fn bbox(&self) -> (P, P) {
        self.outer.bbox()
    }

    pub fn translated(&self, d: P) -> Shape {
        Shape {
            outer: self.outer.translated(d),
            holes: self.holes.iter().map(|h| h.translated(d)).collect(),
            circles: self.circles.iter().map(|&(c, r)| (c.add(d), r)).collect(),
            lines: self.lines.iter().map(|&(a, b)| (a.add(d), b.add(d))).collect(),
        }
    }

    pub fn svg_paths(&self, s: &mut String) {
        let mut d = String::new();
        self.outer.svg_path(&mut d);
        for h in &self.holes {
            d.push(' ');
            h.svg_path(&mut d);
        }
        let _ = write!(s, "<path d=\"{d}\"/>");
        for &(a, b) in &self.lines {
            let _ = write!(s, "<path d=\"M{:.6} {:.6} L{:.6} {:.6}\"/>", a.x, -a.y, b.x, -b.y);
        }
        for &(c, r) in &self.circles {
            let _ = write!(s, "<circle cx=\"{:.6}\" cy=\"{:.6}\" r=\"{:.6}\"/>", c.x, -c.y, r);
        }
    }

    pub fn svg_document(&self) -> String {
        svg_document(std::slice::from_ref(self))
    }
}

/// SVG-Dokument und die Skizzenposition (`at`) seiner linken oberen Ecke.
pub fn svg_document_at(shapes: &[Shape]) -> (String, [f64; 2]) {
    let doc = svg_document(shapes);
    let mut lo = p(f64::MAX, f64::MAX);
    let mut hi = p(f64::MIN, f64::MIN);
    for sh in shapes {
        let (a, b) = sh.bbox();
        lo = p(lo.x.min(a.x), lo.y.min(a.y));
        hi = p(hi.x.max(b.x), hi.y.max(b.y));
    }
    let r = |v: f64| (v * 10000.0).round() / 10000.0;
    (doc, [r(lo.x), r(hi.y)])
}

pub fn svg_document(shapes: &[Shape]) -> String {
    let mut lo = p(f64::MAX, f64::MAX);
    let mut hi = p(f64::MIN, f64::MIN);
    for sh in shapes {
        let (a, b) = sh.bbox();
        lo = p(lo.x.min(a.x), lo.y.min(a.y));
        hi = p(hi.x.max(b.x), hi.y.max(b.y));
    }
    let w = (hi.x - lo.x).max(1.0);
    let h = (hi.y - lo.y).max(1.0);
    let mut s = String::new();
    let _ = write!(
        s,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.4}mm\" height=\"{h:.4}mm\" viewBox=\"{:.4} {:.4} {w:.4} {h:.4}\" fill=\"none\" stroke=\"#ff0000\" stroke-width=\"0.05\">",
        lo.x, -hi.y
    );
    for sh in shapes {
        sh.svg_paths(&mut s);
    }
    s.push_str("</svg>");
    s
}

pub fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Contour {
    Contour { nodes: vec![line(p(x0, y0)), line(p(x1, y0)), line(p(x1, y1)), line(p(x0, y1))] }
}

/// Langloch (Stadion) zwischen zwei Mittelpunkten auf einer waagrechten Linie.
pub fn slot_h(cx: f64, cy: f64, len: f64, height: f64) -> Contour {
    let r = height / 2.0;
    let a = cx - len / 2.0 + r;
    let b = cx + len / 2.0 - r;
    Contour {
        nodes: vec![
            line(p(a, cy - r)),
            arc(p(b, cy - r), p(b, cy), true),
            line(p(b, cy + r)),
            arc(p(a, cy + r), p(a, cy), true),
        ],
    }
}
