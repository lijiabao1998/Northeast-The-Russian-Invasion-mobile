//! Who wears what, and everybody's shape in every pose the street uses.
//!
//! A crowd shares its shapes: each pose of each look is bent once here, and
//! everyone standing like that is drawn from the same one. The players bend
//! live (`skin`).

use std::collections::HashMap;

use bevy::prelude::*;
use sim::{
    arsenal::PrimaryWeapon,
    figure::{body, rig, AnimState, FigureOpts, Frame, HeldItem, Role},
    model::{Group, Model},
};

use super::{
    living,
    models::{self, Models, Wear, PLAIN},
    motion, AtlasKey,
};

pub const BODIES: [&str; 7] = ["soldier", "militia", "survivor", "survivor2", "man", "woman", "elder"];
pub const HELD: [&str; 9] = ["ak74m", "type81", "qbz191", "qbu191", "pkm", "saiga12", "jammer", "molotov", "radio"];

/// One look: whose shape, in which colours, and what it carries.
#[derive(Clone, Copy)]
pub struct Dress {
    pub body: &'static str,
    pub wear: Wear,
    pub gun: Option<&'static str>,
    pub optics: bool,
}

/// The variants are the ones `AtlasKey` counts: 0 to 3 the player (a greatcoat
/// on the odd ones, a rifle from 2), 10 to 14 whoever is in the street.
pub fn dress(role: Role, variant: u8) -> Dress {
    let dyed = |body, coat, trousers| Dress { body, wear: Wear::Dyed(coat, trousers), gun: None, optics: false };
    match role {
        Role::RussianSoldier => Dress { body: "soldier", wear: PLAIN, gun: Some("ak74m"), optics: variant > 0 },
        Role::Militia => {
            let (coat, trousers) = [
                ([58, 60, 66], [64, 64, 70]),
                ([66, 76, 94], [58, 62, 74]),
                ([112, 56, 54], [62, 60, 64]),
                ([62, 80, 106], [70, 68, 64]),
            ][variant as usize % 4];
            let gun = Some(if variant.is_multiple_of(2) { "type81" } else { "qbz191" });
            Dress { gun, ..dyed("militia", coat, trousers) }
        }
        Role::Civilian => match variant {
            0..10 => {
                let gun = (variant & 2 != 0).then_some("qbz191");
                let trousers = [66, 68, 78];
                Dress { gun, ..if variant & 1 == 0 { dyed("survivor", [54, 58, 70], trousers) } else { dyed("survivor2", [0xa0; 3], trousers) } }
            }
            10 => dyed("man", [50, 52, 58], [60, 66, 82]),
            11 => dyed("woman", [158, 42, 42], [50, 48, 54]),
            12 => dyed("man", [160, 128, 82], [70, 66, 62]),
            13 => dyed("elder", [58, 78, 116], [60, 62, 70]),
            _ => dyed("woman", [112, 48, 60], [56, 56, 64]),
        },
    }
}

/// The gun a player has out.
pub fn gun(w: PrimaryWeapon) -> &'static str {
    match w {
        PrimaryWeapon::Qbz191 => "qbz191",
        PrimaryWeapon::Ak74m => "ak74m",
        PrimaryWeapon::Qbu191 => "qbu191",
        PrimaryWeapon::Pkm => "pkm",
        PrimaryWeapon::Saiga12 => "saiga12",
        PrimaryWeapon::EwJammer => "jammer",
    }
}

/// The parts of a body that are on: night vision is for those who have it.
pub fn parts(m: &Model, optics: bool) -> Vec<&Group> {
    m.groups.iter().filter(|g| optics || g.name != "optics").collect()
}

/// One mesh of all the parts: their places on the picture and their triangles.
pub fn joined(parts: &[&Group]) -> (Vec<[f32; 2]>, Vec<u16>) {
    let (mut uv, mut idx) = (Vec::new(), Vec::new());
    for g in parts {
        let base = uv.len();
        uv.extend_from_slice(&g.uv);
        idx.extend(g.idx.iter().map(|&i| u16::try_from(base + usize::from(i)).expect("a person has under 65,536 corners")));
    }
    (uv, idx)
}

pub fn place(f: Frame) -> Transform {
    let turn = Mat3::from_cols_array_2d(&f.rot).transpose();
    Transform::from_translation(Vec3::from_array(f.pos)).with_rotation(Quat::from_mat3(&turn).normalize())
}

/// A gun and where it is, in the figure's own space.
pub struct Held {
    pub mesh: Handle<Mesh>,
    pub skin: Handle<StandardMaterial>,
    pub at: Transform,
}

pub struct Posed {
    pub mesh: Handle<Mesh>,
    pub skin: Handle<StandardMaterial>,
    pub held: Option<Held>,
}

/// Bend one look into every frame of these movements.
pub fn pose_all(
    models: &mut Models,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    out: &mut HashMap<AtlasKey, Posed>,
    role: Role,
    variant: u8,
    cycles: &[(AnimState, f32)],
) {
    let d = dress(role, variant);
    let skin = models.paint(d.body, d.wear, materials);
    models.ask(d.body, d.wear);
    let Some(model) = models.bodies.get(d.body) else { return };
    let parts = parts(model, d.optics);
    let (uv, idx) = joined(&parts);
    let female = d.body == "woman";
    let item = if d.gun.is_some() { HeldItem::Rifle } else { HeldItem::None };
    let opts = FigureOpts { item, female };
    let bind = body::bind(female);
    let gun = d.gun.and_then(|g| Some((models.mesh(g, "gun")?.clone(), models.skin(g, PLAIN)?.clone())));
    for &(anim, speed) in cycles {
        for frame in 0..motion::frames(anim) {
            let key = AtlasKey { role, variant, anim, frame };
            let carry = |at: Transform| gun.clone().map(|(mesh, skin)| Held { mesh, skin, at });
            // The militia are one shape in four sets of colours.
            let first = AtlasKey { variant: 0, ..key };
            if let Some(p) = out.get(&first).filter(|_| role == Role::Militia) {
                let alike = Posed { mesh: p.mesh.clone(), skin: skin.clone(), held: p.held.as_ref().and_then(|h| carry(h.at)) };
                out.insert(key, alike);
                continue;
            }
            let mut p = motion::sample(anim, speed, frame);
            if role == Role::Civilian && variant >= 10 {
                living::civilian(&mut p, variant - 10, anim, frame);
            }
            let joints = rig::joints(&opts, &p);
            let (pos, nor) = body::bend(&parts, &bind, &joints);
            let held = body::held(&joints, &p, item).and_then(|f| carry(place(f)));
            let mesh = meshes.add(models::shape(pos, nor, uv.clone(), idx.clone()));
            out.insert(key, Posed { mesh, skin: skin.clone(), held });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_has_a_body_a_picture_and_what_they_carry() {
        let looks = (0..2)
            .map(|v| (Role::RussianSoldier, v))
            .chain((0..4).map(|v| (Role::Militia, v)))
            .chain((0..4).chain(10..15).map(|v| (Role::Civilian, v)));
        for (role, v) in looks {
            let d = dress(role, v);
            assert!(BODIES.contains(&d.body), "{role:?} {v}");
            assert!(d.gun.is_none_or(|g| HELD.contains(&g)), "{role:?} {v}");
        }
        for w in PrimaryWeapon::ALL {
            assert!(HELD.contains(&gun(w)), "{w:?}");
        }
        for name in BODIES {
            let m = Model::load(name).unwrap();
            let (uv, idx) = joined(&parts(&m, true));
            assert!(idx.iter().all(|&i| usize::from(i) < uv.len()), "{name}");
            assert!((1500..6000).contains(&(idx.len() / 3)), "{name}: {} triangles", idx.len() / 3);
        }
        for name in HELD {
            assert!(Model::load(name).unwrap().group("gun").is_some(), "{name}");
        }
        for name in BODIES.into_iter().chain(HELD) {
            for file in [format!("{name}.jpg"), format!("{name}.mask.jpg")] {
                assert!(sim::model::path(&file).is_file(), "{file}");
            }
        }
    }
}
