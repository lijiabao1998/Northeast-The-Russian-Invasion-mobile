//! The models built by `tools/models/` (Blender, from scripts): a shape in groups
//! (hull, turret, ...), with a place on its picture for every corner.
//!
//! No engine here, so the rules' tests can hold the hit boxes against the shapes.

use std::path::PathBuf;

/// One part that moves as a whole. +Z ahead, +Y up, +X to the left, metres.
#[derive(Clone, Debug, Default)]
pub struct Group {
    pub name: String,
    pub pos: Vec<[f32; 3]>,
    pub nor: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    /// The joints each corner hangs on, and the second one's share (people only;
    /// `figure::body`).
    pub bones: Vec<[u8; 2]>,
    pub share: Vec<f32>,
    pub idx: Vec<u16>,
    pub lo: [f32; 3],
    pub hi: [f32; 3],
}

#[derive(Clone, Debug, Default)]
pub struct Model {
    pub groups: Vec<Group>,
    /// Places the game asks for by name (a muzzle), in their group's frame.
    pub points: std::collections::BTreeMap<String, [f32; 3]>,
}

#[derive(serde::Deserialize)]
struct Head {
    groups: Vec<HeadGroup>,
    #[serde(default)]
    points: std::collections::BTreeMap<String, [f32; 3]>,
}

#[derive(serde::Deserialize)]
struct HeadGroup {
    name: String,
    verts: usize,
    tris: usize,
    lo: [f32; 3],
    hi: [f32; 3],
}

/// `assets/models/<file>`, beside the data folder.
pub fn path(file: &str) -> PathBuf {
    let data = crate::data_dir();
    data.parent().map(|p| p.join("assets")).unwrap_or_else(|| PathBuf::from("assets")).join("models").join(file)
}

impl Model {
    pub fn load(name: &str) -> Result<Model, String> {
        let p = path(&format!("{name}.nem"));
        let bytes = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        Model::read(&bytes).map_err(|e| format!("{}: {e}", p.display()))
    }

    /// The file `tools/models/build.py` writes (see `export` there).
    pub fn read(b: &[u8]) -> Result<Model, String> {
        if b.len() < 8 || &b[..4] != b"NEM1" {
            return Err("not a model".into());
        }
        let n = u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize;
        let text = b.get(8..8 + n).ok_or("the head is cut short")?;
        let head: Head = serde_json::from_slice(text).map_err(|e| e.to_string())?;
        let mut at = 8 + n;
        let mut groups = Vec::with_capacity(head.groups.len());
        for g in head.groups {
            let span = [g.hi[0] - g.lo[0], g.hi[1] - g.lo[1], g.hi[2] - g.lo[2]];
            let vs = b.get(at..at + g.verts * 16).ok_or("the corners are cut short")?;
            at += g.verts * 16;
            let is = b.get(at..at + g.tris * 6).ok_or("the triangles are cut short")?;
            at += g.tris * 6;
            let u = |v: &[u8], i: usize| u16::from_le_bytes([v[i], v[i + 1]]) as f32 / 65535.0;
            let mut out = Group { name: g.name, lo: g.lo, hi: g.hi, ..Default::default() };
            for v in vs.chunks_exact(16) {
                out.pos.push([g.lo[0] + span[0] * u(v, 0), g.lo[1] + span[1] * u(v, 2), g.lo[2] + span[2] * u(v, 4)]);
                let n = [v[8] as i8 as f32, v[9] as i8 as f32, v[10] as i8 as f32];
                let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1.0e-6);
                out.nor.push([n[0] / len, n[1] / len, n[2] / len]);
                out.bones.push([v[6], v[7]]);
                out.share.push(f32::from(v[11] as i8) / 127.0);
                out.uv.push([u(v, 12), u(v, 14)]);
            }
            out.idx = is.chunks_exact(2).map(|i| u16::from_le_bytes([i[0], i[1]])).collect();
            if out.idx.iter().any(|&i| usize::from(i) >= g.verts) {
                return Err(format!("{}: a triangle points outside its corners", out.name));
            }
            groups.push(out);
        }
        Ok(Model { groups, points: head.points })
    }

    pub fn group(&self, name: &str) -> Option<&Group> {
        self.groups.iter().find(|g| g.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every model there is faces outward, is closed up in its box and fits the
    /// numbers the file can hold.
    #[test]
    fn every_model_reads_and_faces_outward() {
        let dir = path("");
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|f| f.unwrap().file_name().to_str()?.strip_suffix(".nem").map(str::to_owned))
            .collect();
        names.sort();
        assert!(names.len() > 17, "{names:?}");
        for name in names {
            let m = Model::load(&name).unwrap();
            for p in ["jpg", "mask.jpg"] {
                assert!(path(&format!("{name}.{p}")).is_file(), "{name}.{p}");
            }
            for g in &m.groups {
                assert!(!g.idx.is_empty(), "{name} {}: nothing in it", g.name);
                assert!(g.uv.iter().all(|t| t.iter().all(|v| (0.0..=1.0).contains(v))), "{name} {}", g.name);
                let (mut with, mut against) = (0.0f32, 0.0f32);
                for t in g.idx.chunks_exact(3) {
                    let [a, b, c] = [t[0], t[1], t[2]].map(|i| g.pos[i as usize]);
                    let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
                    let x = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                    let area = (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
                    let n = [t[0], t[1], t[2]].map(|i| g.nor[i as usize]);
                    let dot: f32 = n.iter().map(|n| (0..3).map(|k| n[k] * x[k]).sum::<f32>()).sum();
                    if dot > 0.0 { with += area } else { against += area }
                }
                assert!(against < with * 0.01, "{name} {}: {against} m2 of {with} face the wrong way", g.name);
            }
        }
    }
}
