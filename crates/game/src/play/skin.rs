//! The players. Each has a mesh of their own, bent anew whenever they move by what
//! bends the crowd (`figure::body`), so that a coat goes round the knees. What they
//! carry is a model of its own, a child of theirs.
use super::{
    driver::{Driver, Input},
    models::{self, Models, PLAIN},
    motion::Actor,
    people::{self, dress, joined, place},
    PlayState,
};
use bevy::prelude::*;
use sim::{
    figure::{body, rig, FigureOpts, Frame, HeldItem, Role},
    model::Model,
};

type Joints = [Frame; rig::BONES];

#[derive(Component, Default)]
pub(crate) struct Live {
    slot: Option<usize>,
    driver: Driver,
    gesture: super::living::Gesture,
    pub(super) trail: super::snow::Trail,
    feet: super::snow::Stride,
    /// The child that is what they carry.
    hand: Option<Entity>,
    /// The coat and the joints their mesh was last bent to.
    bent: Option<(usize, Joints)>,
}
impl Live {
    pub fn mate(slot: usize) -> Self {
        Self {
            slot: Some(slot),
            ..default()
        }
    }
}

/// What somebody has in hand.
#[derive(Component)]
pub(super) struct Hand;

/// The jacket, and the greatcoat found later, each with its paint; and how the
/// models stand.
#[derive(Resource)]
pub(super) struct Skins {
    coats: [(&'static str, Handle<StandardMaterial>); 2],
    stand: Joints,
}

/// The driver counts outfits: the odd ones wear the greatcoat; nothing, a gun,
/// the radio or a bottle in hand, in that order.
fn outfit(v: u8) -> FigureOpts {
    let item = [HeldItem::None, HeldItem::Rifle, HeldItem::Radio, HeldItem::Molotov][usize::from(v / 2)];
    FigureOpts { item, ..default() }
}

fn bent(m: &Model, stand: &Joints, joints: &Joints) -> Mesh {
    let parts = people::parts(m, false);
    let (pos, nor) = body::bend(&parts, stand, joints);
    let (uv, idx) = joined(&parts);
    models::shape(pos, nor, uv, idx)
}

pub(super) fn setup(
    mut commands: Commands,
    mut models: ResMut<Models>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut actors: Query<(Entity, &mut Live)>,
) {
    let stand = body::bind(false);
    let coats = std::array::from_fn(|v| {
        let d = dress(Role::Civilian, v as u8);
        models.ask(d.body, d.wear);
        (d.body, models.paint(d.body, d.wear, &mut materials))
    });
    for (entity, mut live) in &mut actors {
        let hand = commands
            .spawn((Mesh3d::default(), MeshMaterial3d::<StandardMaterial>::default(), Transform::IDENTITY, Visibility::Hidden, Hand))
            .id();
        live.hand = Some(hand);
        let body = models.bodies.get(coats[0].0).map(|m| meshes.add(bent(m, &stand, &stand)));
        commands.entity(entity).add_child(hand).insert((Mesh3d(body.unwrap_or_default()), MeshMaterial3d(coats[0].1.clone())));
    }
    commands.insert_resource(Skins { coats, stand });
}

pub(super) fn apply(
    play: Res<PlayState>,
    town: Res<crate::Heihe>,
    streets: Res<super::living::Streets>,
    mut tape: ResMut<super::take::Tape>,
    mut parcels:ResMut<super::errands::Hands>,
    (skins, models): (Res<Skins>, Res<Models>),
    mut actors: Query<(Entity, &mut Live, &Mesh3d, &mut MeshMaterial3d<StandardMaterial>, &Visibility), Without<Hand>>,
    mut hands: Query<(&mut Mesh3d, &mut MeshMaterial3d<StandardMaterial>, &mut Visibility), With<Hand>>,
    batch: Res<super::snow::Batch>,
    mut visible: Single<&mut Visibility, (With<super::snow::Marks>, Without<Live>, Without<Hand>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    surface: Res<super::snow::Surface>,
    season: Res<crate::SeasonShown>,
    mut transforms: Query<&mut Transform>,
    mut audio: ResMut<crate::audio::AudioQueue>,
) {
    let sim = &play.sim;
    parcels.0 = [None;4];
    let mut marks = sim::soup::Soup::default();
    let winter = season.0.snow != sim::look::SnowCover::None;
    for (entity, mut view, mesh, mut material, vis) in &mut actors {
        let mut outside = sim.active_interior.is_none();
        let input = if let Some(slot) = view.slot {
            if *vis == Visibility::Hidden {
                view.driver = Driver::default();
                view.trail = Default::default();
                continue;
            }
            let Some(m) = sim
                .mates
                .iter()
                .filter(|m| m.present && !m.seat.dead)
                .nth(slot)
            else {
                continue;
            };
            let s = &m.seat;
            outside = s.active_interior.is_none();
            Input {
                id: s.id,
                at: s.at,
                facing: s.facing,
                floor: s.floor,
                time: sim.sim_time,
                actor: Actor {
                    state: s.anim,
                    speed: s.speed,
                    phase: s.phase,
                    low: s.in_cover,
                    vault: s.vault_t,
                },
                body: &s.body,
                inv: &s.inv,
                search: s.search_hold,
                cooldown: s.shoot_cd,
            }
        } else {
            Input {
                id: 0,
                at: sim.player_at,
                facing: sim.player_facing,
                floor: sim.player_floor,
                time: sim.sim_time,
                actor: Actor {
                    state: sim.player_anim,
                    speed: sim.player_speed,
                    phase: sim.player_phase,
                    low: sim.player_in_cover,
                    vault: sim.player_vault_t,
                },
                body: &sim.body,
                inv: &sim.inv,
                search: sim.search_hold,
                cooldown: sim.player_shoot_cd,
            }
        };
        let (id, at, t, speed, vault) = (
            input.id,
            input.at,
            input.time,
            input.actor.speed,
            input.actor.vault,
        );
        let gun = people::gun(input.inv.active_primary);
        let alive = input.actor.state != sim::figure::AnimState::Dead;
        let state = input.actor.state;
        let (mut variant, mut pose) = view.driver.sample(input);
        let local = view.slot.is_none();
        let playback = if local { tape.sample().copied() } else { None };
        if let Some(frame) = playback {
            variant = frame.outfit;
        }
        let seat = if local {sim.life_seat()}else{id as usize};
         let errand = &sim.district.players[seat.min(3)];
         let busy = alive && playback.is_none() && (errand.bike.riding || errand.job.is_some());
         if busy {variant &= 1;}
         let yaw = if busy && errand.bike.riding {errand.bike.yaw}else{view.driver.heading};
        view.gesture.shape(
            sim,
            &town.ground,
            &surface,
            &mut pose,
            id,
            at,
            yaw,
            state,
            speed,
            variant < 2,
            outside,
        );
        if view.slot.is_none() && play.started && !busy && view.driver.landed {
            audio.footstep = Some(sim.player_speed > 4.2);
        }
        if busy {super::errands::pose(errand,&mut pose);}
         let opts = outfit(variant);
         let mut joints = rig::joints(&opts, &pose);
         let parcel = if busy {super::errands::hold(errand,&mut joints)}
         else {view.gesture.touch(&mut joints);None};
        let mut held = body::held(&joints, &pose, opts.item);
        // Diagnostic stills can place the camera actor away from the simulation.
        // In live play both local and replicated seats use the same surface and yaw.
        let mut root = transforms.get_mut(entity).expect("actor transform");
        if let Some(frame) = playback {
            joints = frame.joints;
            held = frame.held;
            root.set_if_neq(frame.root);
        } else if play.started
            && (root.translation.x - at.x).abs() < 0.001
            && (root.translation.z + at.y).abs() < 0.001
        {
            let facing = yaw;
            let contact = view.driver.strike;
            root.rotation = Quat::from_rotation_y(facing + std::f32::consts::FRAC_PI_2);
            if outside {
                root.translation.y = view.feet.on(at, surface.at(at), t) + super::vault_hop_y(vault);
            }
            if local && outside && alive && !play.paused && !crate::coop::active() {
                tape.record(super::take::Sample {
                    time: t,
                    root: *root,
                    joints,
                    outfit: variant,
                    held,
                });
            } else if local && !outside {
                *tape = default();
            }
            if let Some(at) = parcel {
                 parcels.0[seat.min(3)]=Some(Transform::from_translation(root.transform_point(at)).with_rotation(root.rotation));
             }
             let head = &joints[5];
            let rot = Mat3::from_cols_array_2d(&head.rot).transpose();
            let mouth = root
                .transform_point(Vec3::from_array(head.pos) + rot * Vec3::new(0., 0.056, 0.097));
            view.trail.draw(
                &mut marks,
                &surface,
                super::snow::Sample {
                    id,
                    at,
                    t,
                    mouth,
                    contact,
                    speed,
                    alive,
                    winter,
                    outdoors: outside,
                    on_ground: pose.grounded && !busy,
                    dir: sim::geom::P2::new(facing.cos(), facing.sin()),
                },
            );
        } else {
            view.trail = Default::default();
        }
        let coat = usize::from(variant & 1);
        if view.bent != Some((coat, joints)) {
            let (name, paint) = &skins.coats[coat];
            if material.0 != *paint {
                material.0 = paint.clone();
            }
            if let Some(m) = models.bodies.get(name) {
                meshes.insert(mesh.0.id(), bent(m, &skins.stand, &joints)).expect("a player's mesh is their own");
            }
            view.bent = Some((coat, joints));
        }
        let Some((hand, (mut thing, mut skin, mut shown))) = view.hand.and_then(|h| Some((h, hands.get_mut(h).ok()?))) else {
            continue;
        };
        let name = [None, Some(gun), Some("radio"), Some("molotov")][usize::from(variant / 2)];
        let model = name.and_then(|n| Some((models.mesh(n, "gun")?, models.skin(n, PLAIN)?)));
        if let (Some(at), Some((shape, paint))) = (held, model) {
            if thing.0 != *shape {
                thing.0 = shape.clone();
                skin.0 = paint.clone();
            }
            transforms.get_mut(hand).expect("the hand lives with its actor").set_if_neq(place(at));
            shown.set_if_neq(Visibility::Inherited);
        } else {
            shown.set_if_neq(Visibility::Hidden);
        }
    }
    if play.started {
        streets.air(&mut marks, sim, &surface);
    }
    if marks.pos.is_empty() {
        visible.set_if_neq(Visibility::Hidden);
    } else if !play.paused || **visible == Visibility::Hidden {
        meshes
            .insert(batch.0.id(), crate::to_mesh(&marks))
            .expect("the batch owns its mesh id");
        visible.set_if_neq(Visibility::Inherited);
    }
}
