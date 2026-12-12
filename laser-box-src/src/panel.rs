//! Platten mit Fingerzinken: Kanten aus Segmenten, Ecken, Löcher und Lage im Raum.

use crate::geom::{Contour, Node, P, Shape, line, p};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub fn v3(x: f64, y: f64, z: f64) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn mul(self, k: f64) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
    pub fn dot(self, o: V3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn arr(self) -> [f64; 3] {
        let f = |v: f64| {
            let r = (v * 1e6).round() / 1e6;
            if r == 0.0 { 0.0 } else { r }
        };
        [f(self.x), f(self.y), f(self.z)]
    }
}

pub const X: V3 = V3 { x: 1.0, y: 0.0, z: 0.0 };
pub const Y: V3 = V3 { x: 0.0, y: 1.0, z: 0.0 };
pub const Z: V3 = V3 { x: 0.0, y: 0.0, z: 1.0 };

/// Lage einer Platte: Plattenpunkt (u, v) liegt bei `o + u·U + v·V`, das Material reicht von
/// dieser Ebene um die Stärke in Richtung `w`.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub o: V3,
    pub u: V3,
    pub v: V3,
    pub w: V3,
}

/// Affine Abbildung (lineare Matrix in Zeilen + Verschiebung).
#[derive(Clone, Copy, Debug)]
pub struct Xf {
    pub m: [V3; 3],
    pub t: V3,
}

impl Xf {
    pub fn translate(t: V3) -> Xf {
        Xf { m: [X, Y, Z], t }
    }
    pub fn lin(&self, a: V3) -> V3 {
        v3(self.m[0].dot(a), self.m[1].dot(a), self.m[2].dot(a))
    }
    pub fn pt(&self, a: V3) -> V3 {
        self.lin(a).add(self.t)
    }
    pub fn then(&self, b: &Xf) -> Xf {
        // erst self, dann b
        let col = |a: &Xf, j: usize| v3(a.m[0].dot(unit(j)), a.m[1].dot(unit(j)), a.m[2].dot(unit(j)));
        let cols: Vec<V3> = (0..3).map(|j| b.lin(col(self, j))).collect();
        let m = [
            v3(cols[0].x, cols[1].x, cols[2].x),
            v3(cols[0].y, cols[1].y, cols[2].y),
            v3(cols[0].z, cols[1].z, cols[2].z),
        ];
        Xf { m, t: b.pt(self.t) }
    }
}

fn unit(j: usize) -> V3 {
    match j {
        0 => X,
        1 => Y,
        _ => Z,
    }
}

impl Place {
    pub fn map(&self, xf: &Xf) -> Place {
        Place { o: xf.pt(self.o), u: xf.lin(self.u), v: xf.lin(self.v), w: xf.lin(self.w) }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub len: f64,
    /// Abstand von der Innenlinie nach außen (t = Zinken, 0 = bündig, negativ = Schlitz).
    pub n: f64,
}

/// Zusatzkontur, die an der Stelle `s0` der Kante eingefügt wird (Punkte in Plattenkoordinaten).
#[derive(Clone, Debug)]
pub struct Bump {
    pub s0: f64,
    pub nodes: Vec<Node>,
}

#[derive(Clone, Debug, Default)]
pub struct Edge {
    pub segs: Vec<Seg>,
    pub bumps: Vec<Bump>,
}

impl Edge {
    pub fn plain(len: f64, n: f64) -> Edge {
        Edge { segs: vec![Seg { len, n }], bumps: vec![] }
    }
    pub fn len(&self) -> f64 {
        self.segs.iter().map(|s| s.len).sum()
    }
    pub fn then(mut self, other: Edge) -> Edge {
        self.segs.extend(other.segs);
        self.bumps.extend(other.bumps);
        self
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Corner {
    /// Ecke bis zur Außenecke gefüllt (Eckwürfel gehört zu dieser Platte)
    pub fill: bool,
    /// Rundung (nur für ungefüllte Ecken zwischen bündigen Kanten)
    pub radius: f64,
}

/// Zinkenmuster einer Kante zwischen zwei Platten A und B, entlang der Raumachse von 0 bis `len`.
#[derive(Clone, Debug)]
pub struct Strip {
    pub segs: Vec<(f64, bool)>, // (Länge, gehört A)
}

impl Strip {
    /// `f`: gewünschte Fingerbreite. Ungerade Segmentzahl, gerade Indizes gehören A.
    /// `forced`: Bereiche (von, bis, gehört A), die unabhängig vom Muster einer Platte gehören.
    pub fn new(len: f64, f: f64, forced: &[(f64, f64, bool)]) -> Strip {
        let mut n = (len / f).floor() as i64;
        if n < 3 && len / 3.0 >= f * 0.5 {
            n = 3;
        }
        if n % 2 == 0 {
            n -= 1;
        }
        let n = n.max(1) as usize;
        let sl = len / n as f64;
        let mut raw: Vec<(f64, f64, bool)> = (0..n).map(|i| (i as f64 * sl, (i + 1) as f64 * sl, i % 2 == 0)).collect();
        // erzwungene Bereiche einarbeiten: Segmente aufteilen
        for &(a, b, owner) in forced {
            let mut out = Vec::new();
            for (s0, s1, o) in raw {
                if s1 <= a + 1e-9 || s0 >= b - 1e-9 {
                    out.push((s0, s1, o));
                    continue;
                }
                if s0 < a {
                    out.push((s0, a, o));
                }
                out.push((s0.max(a), s1.min(b), owner));
                if s1 > b {
                    out.push((b, s1, o));
                }
            }
            raw = out;
        }
        // benachbarte Segmente gleicher Zuordnung zusammenfassen
        let mut segs: Vec<(f64, bool)> = Vec::new();
        for (s0, s1, o) in raw {
            if let Some(l) = segs.last_mut() {
                if l.1 == o {
                    l.0 += s1 - s0;
                    continue;
                }
            }
            segs.push((s1 - s0, o));
        }
        Strip { segs }
    }

    /// Kante für Platte A (`is_a`) oder B; `rev` bei Kanten, die gegen die Raumachse laufen.
    pub fn edge(&self, is_a: bool, rev: bool, t: f64) -> Edge {
        let mut segs: Vec<Seg> = self.segs.iter().map(|&(l, a)| Seg { len: l, n: if a == is_a { t } else { 0.0 } }).collect();
        if rev {
            segs.reverse();
        }
        Edge { segs, bumps: vec![] }
    }

    /// Bereiche (von, bis), die Platte A gehören, entlang der Raumachse.
    pub fn owned(&self, is_a: bool) -> Vec<(f64, f64)> {
        let mut s = 0.0;
        let mut out = Vec::new();
        for &(l, a) in &self.segs {
            if a == is_a {
                out.push((s, s + l));
            }
            s += l;
        }
        out
    }
}

/// Welche Wand der Box eine Platte ist (für Ausschnitte).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wall {
    Bottom,
    Top,
    Front,
    Back,
    Left,
    Right,
}

#[derive(Clone, Debug)]
pub struct Panel {
    pub name: String,
    /// Innenmaß in u und v
    pub w: f64,
    pub h: f64,
    pub t: f64,
    /// unten, rechts, oben, links (gegen den Uhrzeigersinn)
    pub edges: [Edge; 4],
    pub corners: [Corner; 4],
    pub holes: Vec<Contour>,
    pub circles: Vec<(P, f64)>,
    pub place: Place,
    /// fertige Form statt Rechteck mit Kanten (z. B. Kerf-Prüfkamm)
    pub custom: Option<Shape>,
    /// Wand der Box (für Ausschnitte); None bei Deckeln, Teilern, Schienen …
    pub role: Option<Wall>,
    /// 3D-Körper, wenn er nicht die flach extrudierte Laserform ist (z. B. gebogene Flex-Wand):
    /// je Stück Ebene, Profile und Extrusionstiefe entlang `w`; das erste ist der Körper, die
    /// weiteren werden angefügt.
    pub solid: Option<Vec<(Place, Vec<Shape>, f64)>>,
}

impl Panel {
    pub fn new(name: &str, w: f64, h: f64, t: f64, place: Place) -> Panel {
        Panel {
            name: name.to_string(),
            w,
            h,
            t,
            edges: [Edge::plain(w, 0.0), Edge::plain(h, 0.0), Edge::plain(w, 0.0), Edge::plain(h, 0.0)],
            corners: [Corner::default(); 4],
            holes: vec![],
            circles: vec![],
            place,
            custom: None,
            role: None,
            solid: None,
        }
    }

    /// Ein einfaches Rechteck ohne Zinken.
    pub fn plate(name: &str, w: f64, h: f64, t: f64, place: Place) -> Panel {
        Panel::new(name, w, h, t, place)
    }

    /// Die Stücke des 3D-Körpers: (Ebene, Profile, Tiefe entlang w).
    pub fn solids(&self) -> Vec<(Place, Vec<Shape>, f64)> {
        match &self.solid {
            Some(v) => v.iter().map(|(pl, sh, d)| (*pl, sh.iter().map(Shape::normalized).collect(), *d)).collect(),
            None => vec![(self.place, vec![self.shape()], self.t)],
        }
    }

    pub fn shape(&self) -> Shape {
        if let Some(s) = &self.custom {
            return s.normalized();
        }
        let (w, h, t) = (self.w, self.h, self.t);
        let starts = [p(0.0, 0.0), p(w, 0.0), p(w, h), p(0.0, h)];
        let dirs = [p(1.0, 0.0), p(0.0, 1.0), p(-1.0, 0.0), p(0.0, -1.0)];
        let outs = [p(0.0, -1.0), p(1.0, 0.0), p(0.0, 1.0), p(-1.0, 0.0)];
        let lens = [w, h, w, h];
        let mut nodes: Vec<Node> = Vec::new();
        let level = |c: &Corner| if c.fill { t } else { 0.0 };
        for k in 0..4 {
            let (s, d, o, l) = (starts[k], dirs[k], outs[k], lens[k]);
            let at = |ss: f64, nn: f64| s.add(d.mul(ss)).add(o.mul(nn));
            let c = self.corners[k];
            let prev_d = dirs[(k + 3) % 4];
            // Ecke
            if c.radius > 0.0 && !c.fill {
                let r = c.radius;
                let a = s.sub(prev_d.mul(r));
                let b = s.add(d.mul(r));
                let center = a.add(d.mul(r));
                nodes.push(crate::geom::arc(a, center, true));
                nodes.push(line(b));
            } else if c.fill {
                nodes.push(line(at(-t, t)));
            } else {
                nodes.push(line(s));
            }
            // Kante
            let edge = &self.edges[k];
            debug_assert!((edge.len() - l).abs() < 1e-6, "{}: Kante {} hat Länge {} statt {}", self.name, k, edge.len(), l);
            let mut pts: Vec<(f64, Node)> = Vec::new();
            let mut cur = level(&c);
            let mut pos = 0.0;
            for sg in &edge.segs {
                if (sg.n - cur).abs() > 1e-9 {
                    pts.push((pos, line(at(pos, cur))));
                    pts.push((pos, line(at(pos, sg.n))));
                    cur = sg.n;
                }
                pos += sg.len;
            }
            let nxt = &self.corners[(k + 1) % 4];
            let nl = level(nxt);
            if (cur - nl).abs() > 1e-9 {
                pts.push((l, line(at(l, cur))));
                pts.push((l, line(at(l, nl))));
            }
            for b in &edge.bumps {
                let idx = pts.iter().position(|(ss, _)| *ss > b.s0 + 1e-9).unwrap_or(pts.len());
                for (i, nd) in b.nodes.iter().enumerate() {
                    pts.insert(idx + i, (b.s0, *nd));
                }
            }
            nodes.extend(pts.into_iter().map(|(_, n)| n));
        }
        Shape { outer: Contour { nodes }, holes: self.holes.clone(), circles: self.circles.clone(), lines: vec![] }.normalized()
    }
}
