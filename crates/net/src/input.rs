//! A player's input between where it is pressed and the step that uses it.
//!
//! What is held (walking, running, holding E, holding fire) is the newest. What is
//! pressed once (a key, a throw at a spot) is kept until a step has used it, so a
//! press is neither lost when messages and frames do not line up nor used twice.

use sim::survival::SimInput;

/// Adds `new` to what `acc` already holds.
pub fn merge(acc: &mut SimInput, new: &SimInput) {
    acc.wish_move = new.wish_move;
    acc.sprinting = new.sprinting;
    acc.interact_held = new.interact_held;
    acc.fire_at = new.fire_at;
    // The height pointed at goes with whichever shot is fired: a rocket pressed
    // once and not yet used keeps its own.
    if acc.fire_rpg_at.is_none() || new.fire_rpg_at.is_some() {
        acc.aim_h = new.aim_h;
    }
    acc.clock_running = new.clock_running;

    acc.interact_just_pressed |= new.interact_just_pressed;
    acc.use_bandage |= new.use_bandage;
    acc.use_food |= new.use_food;
    acc.use_water |= new.use_water;
    acc.use_warmer |= new.use_warmer;
    acc.rally_resistance |= new.rally_resistance;
    acc.build_barricade |= new.build_barricade;
    acc.toggle_militia_order |= new.toggle_militia_order;
    acc.cycle_primary |= new.cycle_primary;
    acc.cycle_at |= new.cycle_at;
    acc.toggle_flashlight |= new.toggle_flashlight;
    acc.toggle_curtains |= new.toggle_curtains;
    acc.fortify_or_stove |= new.fortify_or_stove;
    acc.toggle_sleep |= new.toggle_sleep;
    acc.wipe_phone |= new.wipe_phone;
    acc.toggle_phone |= new.toggle_phone;
    acc.home.extend(new.home.iter().cloned());

    macro_rules! newest {
        ($($f:ident),*) => { $( if new.$f.is_some() { acc.$f = new.$f; } )* };
    }
    newest!(
        errand,
        select_barricade,
        build_at,
        command_militia_to,
        fire_rpg_at,
        throw_molotov_at,
        throw_grenade_at,
        throw_smoke_at,
        launch_fpv_at,
        call_radio_at,
        select_primary,
        select_at
    );
    if new.floor_delta != 0 {
        acc.floor_delta = new.floor_delta;
    }
}

/// Only what is held: for the steps after the first in a frame, and what is left
/// once a step has used the presses.
pub fn held(i: &SimInput) -> SimInput {
    SimInput {
        wish_move: i.wish_move,
        sprinting: i.sprinting,
        interact_held: i.interact_held,
        fire_at: i.fire_at,
        aim_h: i.aim_h,
        clock_running: i.clock_running,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::geom::P2;

    #[test]
    fn a_rocket_keeps_the_height_it_was_aimed_at() {
        let mut acc = SimInput::default();
        merge(&mut acc, &SimInput { fire_rpg_at: Some(P2::new(30.0, 0.0)), aim_h: Some(0.4), ..Default::default() });
        merge(&mut acc, &SimInput { wish_move: P2::new(0.0, 1.0), ..Default::default() });
        assert_eq!((acc.fire_rpg_at.is_some(), acc.aim_h), (true, Some(0.4)));
        merge(&mut acc, &SimInput { fire_at: Some(P2::new(9.0, 0.0)), aim_h: Some(1.0), ..Default::default() });
        assert_eq!(acc.aim_h, Some(0.4));
        let mut acc = held(&acc);
        merge(&mut acc, &SimInput { fire_at: Some(P2::new(9.0, 0.0)), aim_h: Some(1.0), ..Default::default() });
        assert_eq!(acc.aim_h, Some(1.0));
    }

    #[test]
    fn errands_fire_only_on_the_requested_frame() {
         use sim::district::{Place, Plan, Task};
         let mut input=SimInput::default();
         let plan=Plan {place:Place::Bicycle,task:Task::Store(1)};
         merge(&mut input,&SimInput{errand:Some(plan),..Default::default()});
         merge(&mut input,&SimInput::default());
         assert_eq!(input.errand,Some(plan));
         assert_eq!(held(&input).errand,None);
     }

     #[test]
     fn a_press_waits_for_a_step_and_what_is_held_is_the_newest() {
        let mut acc = SimInput::default();
        merge(&mut acc, &SimInput { use_bandage: true, throw_grenade_at: Some(P2::new(1.0, 2.0)), wish_move: P2::new(1.0, 0.0), ..Default::default() });
        merge(&mut acc, &SimInput { wish_move: P2::new(0.0, 1.0), ..Default::default() });
        assert!(acc.use_bandage);
        assert_eq!(acc.throw_grenade_at, Some(P2::new(1.0, 2.0)));
        assert_eq!(acc.wish_move, P2::new(0.0, 1.0));
        let after = held(&acc);
        assert!(!after.use_bandage && after.throw_grenade_at.is_none());
        assert_eq!(after.wish_move, P2::new(0.0, 1.0));
    }
}
