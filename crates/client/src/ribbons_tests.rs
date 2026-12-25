use super::*;
use openstar_vfs::m3::{Curve, Track};

const SCALE: f32 = 1.0;

/// A curve through `points` of `(age, value)`.
fn curve<T: Copy>(points: &[(f32, T)]) -> Curve<T> {
    let key = |i: usize| points.get(i).copied();
    Curve {
        points: points.len() as u16,
        values: std::array::from_fn(|i| key(i).map(|(_, v)| vec![(0, v)]).unwrap_or_default()),
        positions: std::array::from_fn(|i| key(i).map(|(p, _)| vec![(0, p)]).unwrap_or_default()),
    }
}

/// A trail in cross-section 0: a section every 20 ms living 100 ms, 2 m wide at birth and 1 m at death, 1 U a metre.
fn trail() -> Ribbon {
    Ribbon {
        interval: 20,
        life: 100,
        colour: [curve(&[(0.0, 0xFF8000), (1.0, 0x0080FF)]), curve(&[(0.0, 0x0000FF)])],
        opacity: curve(&[(0.0, 1.0), (1.0, 0.0)]),
        width: curve(&[(0.0, 2.0), (1.0, 1.0)]),
        u_per_metre: 1.0,
        ..Ribbon::default()
    }
}

fn effect(ribbon: Ribbon) -> Effect {
    Effect {
        bone: 0,
        field_02: 0xFFFF,
        kind: 1,
        mode: 2,
        fogged: false,
        lighting: 0,
        blend: 0,
        depth_state: 1,
        field_24: 0,
        ground_snap: 0,
        wind: 0.0,
        intensity: Vec::new(),
        enabled: vec![(0, 1), (10_000, 0)],
        force_mask: 0,
        inherit_motion: false,
        inherit_rate: 0.0,
        inherit_share: [0.0; 2],
        follow_emitter: false,
        follow_share: [0.0; 2],
        soft_distance: 0.0,
        emitter: None,
        ribbon: Some(ribbon),
    }
}

fn main_time(time: u32) -> At<'static> {
    At { main: time, layers: &[] }
}

/// A ribbon played with its bone where the test puts it.
struct Play {
    effect: Effect,
    sim: RibbonSim,
    time: u32,
    fields: Vec<Option<FieldPush>>,
}

impl Play {
    fn new(effect: Effect) -> Play {
        let sim = RibbonSim::new(&effect, 1).unwrap();
        Play { effect, sim, time: 0, fields: Vec::new() }
    }

    /// `dt_ms` with the bone at `bone` and the model at `world`.
    fn step_in(&mut self, dt_ms: u32, bone: Mat4, world: Mat4, bones: &[Mat4]) {
        self.time += dt_ms;
        let frame = Frame {
            space: Space::WORLD,
            bone,
            scale: SCALE,
            dt_ms,
            time_ms: self.time,
            layers: &[],
            model_motion: Vec3::ZERO,
            model_speed: 0.0,
            own: None,
            parent: None,
            trail: None,
        };
        self.sim.update(&self.effect, &frame, &Rig { world, bones, fields: &self.fields });
    }

    fn step(&mut self, dt_ms: u32, at: Vec3) {
        self.step_in(dt_ms, Mat4::from_translation(at), Mat4::IDENTITY, &[]);
    }

    fn strip(&self) -> Option<Strip> {
        self.sim.strip(&self.effect, main_time(self.time))
    }
}

fn near(a: Vec3, b: Vec3) {
    assert!(a.distance(b) < 1e-3, "{a} is not {b}");
}

#[test]
fn a_birth_comes_at_the_frame_nearest_its_time_and_keeps_the_average_rate() {
    // Half the interval, rounded up, after the last one's time.
    assert_eq!(birth(33, 116, 100), None);
    assert_eq!(birth(33, 117, 100), Some(133));
    // Late by more than half an interval: at most that is made up.
    assert_eq!(birth(33, 200, 100), Some(184));
    for (interval, dt) in [(33, 16), (20, 7), (33, 10)] {
        let mut last = -interval;
        let born = (0..3000).filter(|f| birth(interval, f * dt, last).map(|l| last = l).is_some()).count() as i64;
        let due = 3000 * dt / interval;
        assert!((born - due).abs() <= 1, "{born} born, {due} due every {interval} ms in frames of {dt}");
    }
    // One a frame at most.
    let mut last = -8;
    assert_eq!((0..60).filter(|f| birth(8, f * 16, last).map(|l| last = l).is_some()).count(), 60);
}

#[test]
fn a_trail_is_left_behind_with_a_live_head() {
    let mut play = Play::new(effect(trail()));
    play.step(0, Vec3::ZERO);
    assert_eq!(play.sim.sections().len(), 1);
    assert!(play.strip().is_none(), "one section is not drawn");
    play.step(20, Vec3::X);
    play.step(5, Vec3::X * 1.25);
    let sections = play.sim.sections();
    assert_eq!(sections.len(), 2);
    near(sections[0].centre, Vec3::ZERO);
    near(sections[1].centre, Vec3::X);
    near(sections[1].direction, Vec3::X);
    near(play.sim.head.centre, Vec3::X * 1.25);
    // U grows with the length, up to the head between births.
    assert_eq!([sections[0].u, sections[1].u, play.sim.head.u], [0.0, 1.0, 1.25]);
}

#[test]
fn sections_take_the_curves_at_their_age_and_die_into_the_tail() {
    let mut play = Play::new(effect(trail()));
    play.step(0, Vec3::ZERO);
    // Alive for the frame its life runs out in; its age is taken before it ages.
    for i in 1..=5 {
        play.step(20, Vec3::X * i as f32);
    }
    let oldest = play.sim.sections()[0];
    assert_eq!((play.sim.sections().len(), oldest.remaining), (6, 0));
    assert!((oldest.opacity - 0.2).abs() < 1e-5 && (oldest.width - 1.2).abs() < 1e-5);
    near(oldest.colours[0], Vec3::new(1.0, 128.0 / 255.0, 0.0).lerp(Vec3::new(0.0, 128.0 / 255.0, 1.0), 0.8));
    near(oldest.colours[1], Vec3::Z);
    play.step(20, Vec3::X * 6.0);
    near(play.sim.tail.centre, Vec3::ZERO);
    near(play.sim.sections()[0].centre, Vec3::X);
    // The drawn end lies between the oldest and the one that died, at the age of death: here the one at 2 m has 5 ms
    // left and the one at 1 m has been dead for 5.
    play.step(10, Vec3::X * 6.5);
    play.step(5, Vec3::X * 6.75);
    let strip = play.strip().unwrap();
    near(strip.sections[0].centre, Vec3::X * 1.5);
    assert_eq!(strip.sections.len(), play.sim.sections().len() + 2);
}

#[test]
fn a_ribbon_switched_off_or_stopped_lives_out_its_sections() {
    let mut play = Play::new(effect(trail()));
    for i in 0..4 {
        play.step(20, Vec3::X * i as f32);
    }
    play.sim.stop();
    play.step(20, Vec3::X * 9.0);
    assert_eq!(play.sim.sections().len(), 4);
    near(play.sim.head.centre, Vec3::X * 3.0);
    assert!(!play.sim.is_empty(&play.effect));
    for _ in 0..6 {
        play.step(20, Vec3::X * 9.0);
    }
    assert!(play.sim.is_empty(&play.effect) && play.strip().is_none());
}

#[test]
fn whole_turns_come_off_u() {
    let mut play = Play::new(effect(Ribbon { u_per_metre: 0.5, ..trail() }));
    for i in 0..60 {
        play.step(20, Vec3::X * i as f32);
        let sections = play.sim.sections();
        assert!(sections[0].u.abs() <= 2.0, "{}", sections[0].u);
        for (a, b) in sections.iter().zip(sections.iter().skip(1)) {
            assert!((b.u - a.u - 0.5).abs() < 1e-4);
        }
    }
}

#[test]
fn the_scroll_keeps_within_a_turn() {
    let mut play = Play::new(effect(Ribbon { scroll: [3.0, -2.0], ..trail() }));
    for i in 0..50 {
        play.step(30, Vec3::X * i as f32);
        assert!(play.sim.scroll.iter().all(|s| s.abs() <= 1.0), "{:?}", play.sim.scroll);
    }
}

#[test]
fn a_facing_strip_is_three_vertices_wide_across_the_view() {
    let mut play = Play::new(effect(Ribbon { flags: Ribbon::FLAG_TWO_COLOURS, ..trail() }));
    play.step(0, Vec3::NEG_X);
    play.step(20, Vec3::ZERO);
    // The head takes its direction from the second section on.
    play.step(5, Vec3::X);
    let strip = play.strip().unwrap();
    let eye = Vec3::new(1.0, 0.0, 10.0);
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    strip.build(eye, None, &mut vertices, &mut indices);
    // The end, two sections and the head; two quads between each pair.
    assert_eq!((vertices.len(), indices.len()), (12, 3 * 2 * 6));
    assert_eq!(strip.size(), (vertices.len(), indices.len()));
    assert!(indices.iter().all(|&i| (i as usize) < vertices.len()));
    // The head: straight ahead, running along X, seen along −Z: across it is −Y to +Y or back, 2 m wide.
    let head = &vertices[9..];
    let at = |v: &Vertex| Vec3::from(v.position) + eye;
    near(at(&head[1]), Vec3::X);
    near(at(&head[0]) - at(&head[1]), at(&head[1]) - at(&head[2]));
    near((at(&head[0]) - at(&head[1])).abs(), Vec3::Y);
    assert_eq!(head[0].uv, [2.0, 0.0]);
    assert_eq!(head[1].uv, [2.0, 0.5]);
    assert_eq!(head[2].uv, [2.0, 1.0]);
    assert_eq!(head[0].left, 1.0);
    // Colour A on one edge, B on the other, their mean between.
    assert_eq!(head[0].colour, [255, 128, 0, 255]);
    assert_eq!(head[1].colour, [128, 64, 128, 255]);
    assert_eq!(head[2].colour, [0, 0, 255, 255]);
}

#[test]
fn a_strip_seen_end_on_narrows_with_its_flag() {
    let width = |flags| {
        let mut play = Play::new(effect(Ribbon { flags, ..trail() }));
        // Until the first section has died the end has no direction, and the narrowing runs up from 0 there.
        for i in -12..=1 {
            play.step(20, Vec3::X * i as f32);
        }
        let (mut vertices, mut indices) = (Vec::new(), Vec::new());
        // The head is seen 30° off the ribbon's line.
        let eye = Vec3::X + 100.0 * Vec3::new(3f32.sqrt() / 2.0, 0.0, 0.5);
        play.strip().unwrap().build(eye, None, &mut vertices, &mut indices);
        let [.., a, _, b] = &vertices[..] else { unreachable!() };
        Vec3::from(a.position).distance(b.position.into())
    };
    assert!((width(0) - 2.0).abs() < 1e-3);
    assert!((width(Ribbon::FLAG_NARROWS) - 1.0).abs() < 0.05);
}

#[test]
fn the_alpha_blend_goes_from_far_to_near() {
    let mut play = Play::new(effect(trail()));
    for i in 0..4 {
        play.step(20, Vec3::NEG_Z * i as f32);
    }
    let strip = play.strip().unwrap();
    let first = |forward| {
        let (mut vertices, mut indices) = (Vec::new(), Vec::new());
        strip.build(Vec3::new(0.0, 5.0, 5.0), forward, &mut vertices, &mut indices);
        let depth = |i: u32| -vertices[i as usize].position[2];
        (depth(indices[0]), depth(indices[indices.len() - 1]))
    };
    let (unsorted, sorted) = (first(None), first(Some(Vec3::NEG_Z)));
    assert!(unsorted.0 < unsorted.1, "laid from the oldest, here the nearest");
    assert!(sorted.0 > sorted.1);
}

#[test]
fn a_turn_takes_a_section_every_fifteen_degrees_up_to_ten() {
    let bend = |degrees: f32| {
        // Steps of one length, each turned by `degrees` from the last.
        let mut path = [Vec3::ZERO; 4];
        for i in 1..4 {
            let (sin, cos) = (degrees.to_radians() * i as f32).sin_cos();
            path[i] = path[i - 1] + Vec3::new(cos, 0.0, sin);
        }
        turn_bend(path)
    };
    // The lines past the ends leave a middle step at half the turn each.
    assert!((bend(20.0).to_degrees() - 20.0).abs() < 1e-3);
    assert_eq!(bend(0.0), 0.0);
    assert_eq!(turn_bend([Vec3::ZERO; 4]), 0.0);
    assert_eq!(turn_sections(0.0, TURN, 50), 0);
    assert_eq!(turn_sections(14f32.to_radians(), TURN, 50), 1);
    assert_eq!(turn_sections(16f32.to_radians(), TURN, 50), 2);
    assert_eq!(turn_sections(16f32.to_radians(), TURN_WEAPON, 50), 4);
    assert_eq!(turn_sections(3.0, TURN, 50), MAX_TURN_SECTIONS);
    // The ring's room, never less than one.
    assert_eq!(turn_sections(3.0, TURN, 4), 4);
    assert_eq!(turn_sections(3.0, TURN, -3), 1);
}

#[test]
fn a_turning_strip_of_points_gets_extra_sections() {
    let lay = |flags| {
        let points = vec![[0.0, -1.0, 0.0], [0.0, 1.0, 0.0]];
        let ribbon = Ribbon { cross_section: 1, points, life: 1000, flags, ..trail() };
        let mut play = Play::new(effect(ribbon));
        for i in 0..8 {
            let (sin, cos) = (i as f32 * 0.6).sin_cos();
            play.step(20, Vec3::new(cos, 0.0, sin) * 3.0);
        }
        let ages: Vec<i32> = play.sim.sections().iter().map(|s| s.remaining).collect();
        assert!(ages.windows(2).all(|w| w[0] <= w[1]), "{ages:?}");
        for s in play.sim.sections() {
            assert!((s.centre.length() - 3.0).abs() < 0.05, "{} is off the circle", s.centre);
            near(s.points[1] - s.centre, Vec3::Y);
        }
        play.sim.sections().len()
    };
    assert_eq!(lay(0), 8);
    // From the fourth birth on, each replaces the step before it by three (0.6 rad, one for every 15°).
    assert_eq!(lay(Ribbon::FLAG_SMOOTH), 3 + 5 * 3);
}

#[test]
fn sections_accelerate_and_keep_their_texture() {
    let track: Track<[f32; 3]> = vec![(0, [0.0, -10.0, 0.0])];
    let mut play = Play::new(effect(Ribbon { acceleration: track, life: 1000, ..trail() }));
    play.step(0, Vec3::ZERO);
    play.step(100, Vec3::X);
    play.step(100, Vec3::X * 2.0);
    // Moved by the velocity of the frame before.
    near(play.sim.sections()[0].centre, Vec3::NEG_Y * 0.1);
    assert!((play.sim.sections()[0].u + 0.1).abs() < 1e-4);
    // Along the world's axes, though the bone lies on its side and is small.
    let track: Track<[f32; 3]> = vec![(0, [0.0, -10.0, 0.0])];
    let mut play = Play::new(effect(Ribbon { acceleration: track, life: 1000, ..trail() }));
    let bone = Mat4::from_rotation_x(1.5) * Mat4::from_scale(Vec3::splat(0.1));
    for (dt, x) in [(0, 0.0), (100, 1.0), (100, 2.0)] {
        play.step_in(dt, Mat4::from_translation(Vec3::X * x) * bone, Mat4::IDENTITY, &[]);
    }
    near(play.sim.sections()[0].centre, Vec3::NEG_Y * 0.1);
}

#[test]
fn a_ribbon_in_its_models_space_goes_with_it() {
    let mut play = Play::new(effect(trail()));
    play.step(0, Vec3::ZERO);
    play.step(20, Vec3::X);
    play.sim.space = Space { to_world: Mat4::from_translation(Vec3::Y * 5.0), from_world: Mat4::from_translation(Vec3::Y * -5.0) };
    play.sim.scale = 0.5;
    let strip = play.strip().unwrap();
    near(strip.sections.last().unwrap().centre, Vec3::new(1.0, 5.0, 0.0));
    assert_eq!(strip.scale, 0.5);
}

#[test]
fn a_moving_model_carries_and_ages_its_sections() {
    let mut fx = effect(trail());
    (fx.inherit_motion, fx.inherit_share) = (true, [1.0, 1.0]);
    let world = |x: f32| Mat4::from_translation(Vec3::X * x);
    let mut play = Play::new(fx.clone());
    play.step_in(0, world(0.0), world(0.0), &[]);
    play.step_in(20, world(1.0), world(1.0), &[]);
    near(play.sim.sections()[0].centre, Vec3::X);
    // With no share it lags by the rate: 20 m/s × 20 ms of the metre.
    (fx.inherit_share, fx.inherit_rate) = ([0.0; 2], 20.0);
    let mut play = Play::new(fx);
    play.step_in(0, world(0.0), world(0.0), &[]);
    play.step_in(20, world(1.0), world(1.0), &[]);
    near(play.sim.sections()[0].centre, Vec3::X * 0.6);

    // At the reference speed a section born ages 1 + 2 times as fast.
    let ribbon = Ribbon {
        flags: Ribbon::FLAG_SPEED_AGES,
        reference_speed: 50.0,
        speed_ageing: [2.0, 2.0],
        ..trail()
    };
    let mut play = Play::new(effect(ribbon));
    play.step_in(0, world(0.0), world(0.0), &[]);
    play.step_in(20, world(1.0), world(1.0), &[]);
    assert!((40..=41).contains(&play.sim.sections()[0].remaining));
}

#[test]
fn force_fields_push_toward_a_point_and_a_plane() {
    let field = |kind| ForceField { bone: 0, kind, strength: vec![(0, 6.0)], radii: [vec![(0, 1.0)], vec![(0, 3.0)]] };
    let bone = Mat4::from_translation(Vec3::Y * 10.0);
    let point = FieldPush::new(&field(0), bone, main_time(0)).unwrap();
    near(point.at(Vec3::Y * 9.5), Vec3::Y * 6.0);
    near(point.at(Vec3::Y * 12.0), Vec3::NEG_Y * 3.0);
    near(point.at(Vec3::Y * 14.0), Vec3::ZERO);
    let plane = FieldPush::new(&field(1), bone, main_time(0)).unwrap();
    near(plane.at(Vec3::new(50.0, 12.0, 0.0)), Vec3::NEG_Y * 3.0);
    near(plane.at(Vec3::new(50.0, 9.5, 0.0)), Vec3::Y * 6.0);
    assert!(FieldPush::new(&field(2), bone, main_time(0)).is_none());

    // Only the fields in the mask are felt.
    let mut fx = effect(Ribbon { life: 1000, ..trail() });
    fx.force_mask = 2;
    let mut play = Play::new(fx);
    play.fields = vec![Some(point), None];
    play.step(0, Vec3::ZERO);
    play.step(100, Vec3::ZERO);
    near(play.sim.sections()[0].velocity, Vec3::ZERO);
    play.fields = vec![None, Some(FieldPush { source: FieldSource::Point(Vec3::Y * 0.5), ..point })];
    play.step(100, Vec3::ZERO);
    near(play.sim.sections()[0].velocity, Vec3::Y * 0.6);
}

#[test]
fn a_chain_spans_its_bones_on_a_curve() {
    let ribbon = Ribbon { mode: 1, interval: 4, chain_bones: [0, 1], chain_bend: 1.0, ..trail() };
    let mut play = Play::new(effect(ribbon));
    let bones = [Mat4::from_translation(Vec3::X * 4.0), Mat4::IDENTITY];
    play.step_in(16, Mat4::IDENTITY, Mat4::from_translation(Vec3::Y), &bones);
    let sections = play.sim.sections();
    // An even count is made odd; the oldest is at the second bone, the newest at the first.
    assert_eq!(sections.len(), 5);
    near(sections[0].centre, Vec3::Y);
    near(sections[2].centre, Vec3::new(2.0, 1.0, 0.0));
    near(sections[4].centre, Vec3::new(4.0, 1.0, 0.0));
    // The oldest section, a fifth of its life left, is opaque by as much.
    let opacity: Vec<f32> = sections.iter().map(|s| s.opacity).collect();
    assert!((opacity[0] - 0.2).abs() < 1e-5 && opacity[4] == 1.0, "{opacity:?}");
    assert!((sections[4].u - sections[0].u - 4.0).abs() < 1e-4);
    assert!(play.strip().is_some());
    // The curves' ages stay: time does not fade it.
    play.step_in(500, Mat4::IDENTITY, Mat4::from_translation(Vec3::Y), &bones);
    assert_eq!(play.sim.sections()[4].opacity, 1.0);
    play.sim.stop();
    assert!(play.strip().is_none() && play.sim.is_empty(&play.effect));
}

#[test]
fn a_chains_tangents_follow_its_bones() {
    // Both ends along their Z axis, the first toward +Z, the second toward −Z: the chain bows to one side.
    let ribbon =
        Ribbon { mode: 1, interval: 9, chain_bones: [0, 1], chain_bend: 1.0, chain_tangents: [1, 1], ..trail() };
    let mut play = Play::new(effect(ribbon));
    let bones = [Mat4::from_translation(Vec3::X * 4.0), Mat4::from_rotation_x(std::f32::consts::PI)];
    play.step_in(16, Mat4::IDENTITY, Mat4::IDENTITY, &bones);
    // s = 1/2: (T_A − T_B) / 8, T_A = −Z × 4 and T_B = +Z × 4.
    near(play.sim.sections()[4].centre, Vec3::new(2.0, 0.0, -1.0));
}

#[test]
fn the_wave_fades_toward_its_ends() {
    let wave = Wave {
        across: true,
        amplitude: 2.0,
        phase: 0.0,
        turned: std::f32::consts::FRAC_PI_2,
        random: false,
        fade: 1.0,
        fades: [true, true],
        ends: [4.0, 0.0],
        metres_per_u: 1.0,
    };
    let at = |u: f32| wave.at(&Section { u, ..Section::default() }, 1.0);
    assert_eq!([at(0.0), at(0.5), at(2.0), at(3.75), at(4.0)], [0.0, 1.0, 2.0, 0.5, 0.0]);
    // A random one keeps its own mix by its birth, within the amplitude.
    let random = Wave { random: true, fades: [false; 2], turned: 40.0, ..wave };
    let born = |born_ms| random.at(&Section { born_ms, ..Section::default() }, 1.0);
    assert_eq!(born(7), born(7));
    assert_ne!(born(7), born(8));
    assert!((0..100).all(|b| born(b).abs() <= 2.0));
}

#[test]
fn pairs_of_points_leave_their_gap_open() {
    let points = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [5.0, 0.0, 0.0], [6.0, 0.0, 0.0]];
    assert_eq!(shares(&points, true), [0.0, 0.5, 0.5, 1.0]);
    let all = shares(&points, false);
    assert!((all[1] - 1.0 / 6.0).abs() < 1e-6 && (all[2] - 5.0 / 6.0).abs() < 1e-6 && all[3] == 1.0);
    let mut play = Play::new(effect(Ribbon { cross_section: 2, points, v_repeat: 2.0, ..trail() }));
    play.step(0, Vec3::ZERO);
    play.step(20, Vec3::Z);
    let strip = play.strip().unwrap();
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    strip.build(Vec3::ZERO, None, &mut vertices, &mut indices);
    assert_eq!((vertices.len(), indices.len()), (16, 3 * 2 * 6));
    assert_eq!(strip.size(), (vertices.len(), indices.len()));
    for t in indices.chunks(3) {
        let columns: Vec<u32> = t.iter().map(|i| i % 4).collect();
        assert!(columns.iter().all(|c| *c < 2) || columns.iter().all(|c| *c >= 2), "{columns:?}");
    }
    // The width, 2 here, scales the points about the centre; V repeats across.
    assert_eq!(vertices[15].position, [12.0, 0.0, 1.0]);
    assert_eq!(vertices[15].uv[1], 2.0);
}

#[test]
fn a_weapon_trail_is_laid_over_the_hosts_points() {
    let mut play = Play::new(effect(Ribbon { cross_section: 4, ..trail() }));
    let mut step = |x: f32| {
        play.time += 20;
        // The hilt and three points up the blade.
        let points = std::array::from_fn(|i| Some(Vec3::new(x, i as f32, 0.0)));
        let blade = crate::particles::Trail { points, center: Some(Vec3::X * x) };
        let frame = Frame {
            space: Space::WORLD,
            bone: Mat4::IDENTITY,
            scale: SCALE,
            dt_ms: 20,
            time_ms: play.time,
            layers: &[],
            model_motion: Vec3::ZERO,
            model_speed: 0.0,
            own: None,
            parent: None,
            trail: Some(&blade),
        };
        play.sim.update(&play.effect, &frame, &Rig { world: Mat4::IDENTITY, bones: &[], fields: &[] });
    };
    step(0.0);
    step(1.0);
    near(play.sim.sections()[0].points[3], Vec3::Y * 3.0);
    near(play.sim.sections()[1].points[0], Vec3::X);
    let strip = play.strip().unwrap();
    assert_eq!(strip.size(), (4 * 4, 3 * 3 * 6));
    // Without a host's points there is nothing to lay it over.
    let mut none = Play::new(effect(Ribbon { cross_section: 4, ..trail() }));
    none.step(20, Vec3::ZERO);
    none.step(20, Vec3::X);
    assert!(none.sim.sections().is_empty());
}

#[test]
fn the_texture_turns_about_its_centre() {
    let at = |m: [[f32; 3]; 2], u: f32, v: f32| m.map(|[a, b, c]| ((a * u + b * v + c) * 1e4).round() / 1e4);
    assert_eq!(at(texture_matrix([false; 2], 0.0), 0.2, 0.7), [0.2, 0.7]);
    assert_eq!(at(texture_matrix([true, false], 0.0), 0.2, 0.7), [0.8, 0.7]);
    assert_eq!(at(texture_matrix([false, true], 0.0), 0.2, 0.7), [0.2, 0.3]);
    // A quarter turn: U' = −V, V' = U about (0.5, 0.5).
    assert_eq!(at(texture_matrix([false; 2], std::f32::consts::FRAC_PI_2), 1.0, 0.5), [0.5, 1.0]);
}

#[test]
fn the_sheet_applies_only_stretched() {
    let sheet = |flags| {
        let ribbon = Ribbon {
            flags,
            sheet_first_frame: [5, 5],
            sheet_frame_ms: 30,
            sheet_frame_size: [0.25, 0.25],
            sheet_columns_log2: 2,
            sheet_frames: 16,
            ..trail()
        };
        let mut play = Play::new(effect(ribbon));
        play.step(0, Vec3::ZERO);
        play.step(31, Vec3::X);
        play.strip().unwrap().sheet
    };
    let animates = Ribbon::FLAG_SHEET_ANIMATES;
    assert_eq!(sheet(animates | Ribbon::FLAG_STRETCH), [0.5, 0.25, 0.25, 0.25]);
    assert_eq!(sheet(animates | Ribbon::FLAG_STRETCH_DISTORTION), [0.5, 0.25, 0.25, 0.25]);
    assert_eq!(sheet(animates), [0.0, 0.0, 1.0, 1.0]);
}

#[test]
fn an_animated_sheet_loops_or_holds() {
    let last = |loops| {
        let flags = Ribbon::FLAG_SHEET_ANIMATES | loops;
        let mut play = Play::new(effect(Ribbon { flags, sheet_frame_ms: 10, sheet_frames: 4, ..trail() }));
        for i in 0..8 {
            play.step(10, Vec3::X * i as f32);
        }
        // 80 ms: the clock passes a frame's end once it is past it.
        play.sim.frame
    };
    assert_eq!((last(Ribbon::FLAG_SHEET_LOOPS), last(0)), (3, 3));
}
