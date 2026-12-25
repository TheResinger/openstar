//! The ribbons of effect models (`spec/rules/particles.md` §11): strips of cross-sections, here **sections**, left
//! behind by a moving bone (mode 0, a trail) or laid between two bones (mode 1, a beam).
//!
//! A [`RibbonSim`] belongs to one effect record of one model instance, as an
//! [`EmitterSim`](crate::particles::EmitterSim) does, and is advanced beside it: `FUN_14031ee60` ages, moves and adds the sections. Its [`Strip`] is what the draw
//! turns into triangles for the camera ([`Strip::build`], `FUN_140323d50` and its builders); `scene/ribbon_pass.rs`
//! draws them. The sections are kept in the effect's space ([`Space`]), as the particles are.
//!
//! Not built: cross-section 3 (no shipped model has one), the lighting, the normal and distortion maps (§11.8), the
//! fog and the water, none of which the particles have either, the wind (0 in every ribbon) and the snap to the ground.

use std::collections::VecDeque;

use glam::{Mat4, Vec3};
use openstar_vfs::m3::{Effect, ForceField, Ribbon};

use crate::particles::{colour_points, curve_at, curve_points, lerp, sample_u8, At, Frame, Rng, Space, TrailPath, Values};

/// The most points a section has: 2 or 4 in every shipped ribbon.
pub const MAX_POINTS: usize = 4;
/// The most sections a turn is rounded with (§11.4).
const MAX_TURN_SECTIONS: u32 = 10;
/// Sections per radian of a turn: one for 5° in cross-section 4 and for 15° in the rest (`DAT_140c79de4`).
const TURN_WEAPON: f32 = 11.459156;
const TURN: f32 = 3.819_718_6;
/// A turn's sample nearer than this to the one before it, squared, is left out.
const TURN_STEP_SQUARED: f32 = 0.001;
/// How fast a trail's narrowing (flag `0x2`) forgets the section before it, per second between them
/// (`DAT_140c42250`).
const NARROW_RATE: f32 = 50.0;

/// Cross-section 4's kind: the parent's `WEAPONTRAIL` points.
const CROSS_WEAPON: u8 = 4;
/// Cross-section 2's: the point list as two strips.
const CROSS_PAIR: u8 = 2;

/// One section of a ribbon (§11.2).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Section {
    pub opacity: f32,
    pub width: f32,
    /// The texture's U along the ribbon, growing toward the newest.
    pub u: f32,
    /// When it was born, on the ribbon's clock.
    pub born_ms: u32,
    /// Remaining life, ms.
    pub remaining: i32,
    pub colours: [Vec3; 2],
    velocity: Vec3,
    pub centre: Vec3,
    /// Its centre less the older section's.
    pub direction: Vec3,
    pub points: [Vec3; MAX_POINTS],
}

impl Section {
    /// Taken through `to`.
    fn place(&mut self, to: &Mat4) {
        self.centre = to.transform_point3(self.centre);
        self.points = self.points.map(|p| to.transform_point3(p));
        self.direction = to.transform_vector3(self.direction);
    }

    /// Moved by `by`, its points with it.
    fn shift(&mut self, by: Vec3) {
        self.centre += by;
        for p in &mut self.points {
            *p += by;
        }
    }

    /// `FUN_14031e5e0`: `t` seconds of its velocity, which the acceleration then adds to. The texture stays where it
    /// was in the world.
    fn step(&mut self, t: f32, acceleration: Vec3, u_per_metre: f32) {
        let by = self.velocity * t;
        self.shift(by);
        self.u -= by.length() * u_per_metre;
        self.velocity += acceleration * t;
    }

    fn lerp(&self, to: &Section, t: f32) -> Section {
        Section {
            opacity: lerp(self.opacity, to.opacity, t),
            width: lerp(self.width, to.width, t),
            u: lerp(self.u, to.u, t),
            born_ms: self.born_ms,
            remaining: lerp(self.remaining as f32, to.remaining as f32, t).round() as i32,
            colours: std::array::from_fn(|i| self.colours[i].lerp(to.colours[i], t)),
            velocity: self.velocity,
            centre: self.centre.lerp(to.centre, t),
            direction: self.direction.lerp(to.direction, t),
            points: std::array::from_fn(|i| self.points[i].lerp(to.points[i], t)),
        }
    }
}

/// The ribbon's life curves this frame: colour A and B, opacity and width by the section's age.
struct LifeCurves {
    colours: [[Vec<(f32, f32)>; 3]; 2],
    opacity: Vec<(f32, f32)>,
    width: Vec<(f32, f32)>,
}

impl LifeCurves {
    fn new(r: &Ribbon, at: At) -> LifeCurves {
        let scalar = |c: &openstar_vfs::m3::Curve<f32>, values| match c.points {
            0 => Vec::new(),
            _ => curve_points(c, at, values, 0.0),
        };
        LifeCurves {
            colours: [colour_points(&r.colour[0], at.main), colour_points(&r.colour[1], at.main)],
            opacity: scalar(&r.opacity, Values::Byte),
            width: scalar(&r.width, Values::Half),
        }
    }

    /// Give `s` the curves' values at `age` (`FUN_140318930`, `FUN_140318840`). A curve without points leaves the
    /// value as it was.
    fn apply(&self, s: &mut Section, age: f32) {
        for (colour, channels) in s.colours.iter_mut().zip(&self.colours) {
            *colour = Vec3::from_array(std::array::from_fn(|k| curve_at(&channels[k], age, colour[k])));
        }
        s.opacity = curve_at(&self.opacity, age, s.opacity);
        s.width = curve_at(&self.width, age, s.width);
    }
}

/// A force field of the model as it stands this frame (§7.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldPush {
    /// Toward a point, or toward the plane `n · x + w = 0`.
    source: FieldSource,
    strength: f32,
    radii: [f32; 2],
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum FieldSource {
    Point(Vec3),
    Plane(Vec3, f32),
}

impl FieldPush {
    /// `field` with its bone at `bone` in the effect's space; `None` for a kind that does nothing.
    pub fn new(field: &ForceField, bone: Mat4, at: At) -> Option<FieldPush> {
        let source = match field.kind {
            0 => FieldSource::Point(bone.w_axis.truncate()),
            // The plane is the bone's Y = 0: its inverse's second row (`FUN_1401afc20`).
            1 => {
                let row = bone.inverse().row(1);
                FieldSource::Plane(row.truncate(), row.w)
            }
            _ => return None,
        };
        let radii = [at.f32(&field.radii[0]), at.f32(&field.radii[1])];
        Some(FieldPush { source, strength: at.f32(&field.strength), radii })
    }

    /// The acceleration it gives at `x` (`FUN_14031e6b0`).
    fn at(&self, x: Vec3) -> Vec3 {
        let (toward, distance) = match self.source {
            FieldSource::Point(p) => ((p - x).normalize_or_zero(), (p - x).length()),
            FieldSource::Plane(n, w) => {
                let d = n.dot(x) + w;
                (if d >= 0.0 { -n } else { n }, d.abs())
            }
        };
        let [inner, outer] = self.radii;
        let share = if outer == inner {
            if distance < inner { 1.0 } else { 0.0 }
        } else {
            1.0 - ((distance - inner) / (outer - inner)).clamp(0.0, 1.0)
        };
        toward * self.strength * share
    }
}

/// What a ribbon needs of its model each frame besides the emitters' [`Frame`].
#[derive(Debug, Clone, Copy)]
pub struct Rig<'a> {
    /// The model in the effect's space.
    pub world: Mat4,
    /// Its bones' skinning matrices, in its own space.
    pub bones: &'a [Mat4],
    /// Its force fields, by their bit in the effects' masks.
    pub fields: &'a [Option<FieldPush>],
}

/// Where a section is laid: its centre and points in the effect's space.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Place {
    centre: Vec3,
    points: [Vec3; MAX_POINTS],
}

/// How the sections move this frame.
struct Motion<'a> {
    dt_ms: u32,
    /// `dt_ms` in seconds.
    t: f32,
    acceleration: Vec3,
    /// How far the model and the effect's bone moved.
    model: Vec3,
    bone: Vec3,
    /// The model's speed ÷ the block's reference speed (object `+0x5CC`).
    ratio: f32,
    fields: &'a [Option<FieldPush>],
}

impl Motion<'_> {
    /// How far a section of `age` is carried with the model and the emitter (`FUN_14031ea00`, the rules of §7.3).
    fn carried(&self, effect: &Effect, age: f32) -> Vec3 {
        let mut by = Vec3::ZERO;
        let distance = self.model.length();
        if effect.inherit_motion && distance > 0.0 {
            let share = 1.0 - lerp(effect.inherit_share[0], effect.inherit_share[1], age);
            by += self.model * (1.0 - self.t * effect.inherit_rate / distance * share).max(0.0);
        }
        if effect.follow_emitter {
            // With mode 2 the bone's motion is taken relative to the model's (object `+0xC0`, `FUN_14032fe20`).
            let bone = if effect.mode == 2 { self.bone - self.model } else { self.bone };
            by += bone * lerp(effect.follow_share[0], effect.follow_share[1], age).max(0.0);
        }
        by
    }

    /// What the force fields `effect` feels add to the velocity of a section at `x`.
    fn push(&self, effect: &Effect, x: Vec3) -> Vec3 {
        let felt = |(i, _): &(usize, &Option<FieldPush>)| *i < 16 && effect.force_mask >> i & 1 != 0;
        let fields = self.fields.iter().enumerate().filter(felt);
        fields.filter_map(|(_, f)| f.as_ref()).map(|f| f.at(x) * self.t).sum()
    }

    /// How much life goes by, ms: with flag `0x40` more by `extra` × the model's speed.
    fn ageing(&self, r: &Ribbon, extra: f32) -> i32 {
        match r.flags & Ribbon::FLAG_SPEED_AGES {
            0 => self.dt_ms as i32,
            _ => (self.dt_ms as f32 * (1.0 + extra * self.ratio)) as i32,
        }
    }
}

/// One ribbon of a playing model.
pub struct RibbonSim {
    /// The living sections, the oldest first (object `+0x518`, a ring of `capacity`).
    sections: VecDeque<Section>,
    capacity: usize,
    /// The live end at the emitter, and the last section that died (`+0x588`, `+0x590`).
    head: Section,
    tail: Section,
    /// Points in a section, and each one's share of the way across (`+0x55C`, `+0x560`).
    points: usize,
    shares: [f32; MAX_POINTS],
    /// The ribbon's clock, ms (the client's is the scene's, `+0x538`), and the last birth on it.
    clock_ms: u32,
    last_birth: i64,
    /// Whether it was emitting last frame (a chain: whether it was laid yet), and the births since it began, up to 3
    /// (`+0x544`, `+0x6A4`).
    emitting: bool,
    births: u32,
    /// Where the last three were born, the newest first.
    history: [Place; 3],
    /// The texture's scroll so far, U and V (`+0x574`, `+0x578`).
    scroll: [f32; 2],
    /// The sheet's frame, and when it last changed (`+0x57C`, `+0x580`).
    frame: u32,
    frame_ms: u32,
    /// The length laid, m (`+0x570`), which the wave's phase runs over.
    laid: f32,
    /// How many sections have left the ring, which keeps the quads' diagonals in place.
    dropped: u32,
    /// The model's and the bone's origins last frame.
    model_was: Option<Vec3>,
    bone_was: Option<Vec3>,
    /// The space the sections live in and the size of the bone, as last updated.
    space: Space,
    scale: f32,
    /// The on switch this frame, and whether its model was stopped.
    on: bool,
    stopped: bool,
}

impl RibbonSim {
    /// The ribbon of `effect` (`FUN_14031d490`), `None` for a record without one or of a shape not built.
    pub fn new(effect: &Effect, seed: u64) -> Option<RibbonSim> {
        let r = effect.ribbon.as_ref()?;
        let points = match r.cross_section {
            0 => 1,
            1 | CROSS_PAIR if (2..=MAX_POINTS).contains(&r.points.len()) => r.points.len(),
            CROSS_WEAPON if r.mode == 0 => MAX_POINTS,
            kind => {
                log::debug!("ribbons: cross-section {kind} of {} points not built", r.points.len());
                return None;
            }
        };
        let mut rng = Rng::new(seed);
        let life = i32::from(r.life);
        let at = At { main: 0, layers: &[] };
        let curves = LifeCurves::new(r, at);
        let (mut head, mut tail) = (Section::default(), Section::default());
        head.remaining = life;
        curves.apply(&mut head, 0.0);
        curves.apply(&mut tail, 1.0);
        let mut sections = VecDeque::new();
        let capacity = if r.mode == 0 {
            let interval = usize::from(r.interval.max(1));
            (interval + 999) / interval * usize::from(r.life) / 1000 * 2 + 0x20
        } else {
            // The client makes an even count odd.
            let count = u32::from(r.interval | 1);
            sections.extend((0..count).map(|i| Section {
                remaining: (life as u32 * (i + 1) / count) as i32,
                born_ms: 0u32.wrapping_sub(i + 1),
                ..Section::default()
            }));
            count as usize + 1
        };
        let mut sim = RibbonSim {
            sections,
            capacity,
            head,
            tail,
            points,
            shares: [0.0; MAX_POINTS],
            clock_ms: 0,
            last_birth: 0,
            emitting: false,
            births: 0,
            history: [Place::default(); 3],
            scroll: [0.0; 2],
            frame: rng.randi(r.sheet_first_frame[0], r.sheet_first_frame[1]),
            frame_ms: 0,
            laid: 0.0,
            dropped: 0,
            model_was: None,
            bone_was: None,
            space: Space::WORLD,
            scale: 1.0,
            on: false,
            stopped: false,
        };
        if matches!(r.cross_section, 1 | CROSS_PAIR) {
            sim.shares = shares(&r.points, r.cross_section == CROSS_PAIR);
        }
        Some(sim)
    }

    /// Stop laying sections; those laid live out their lives. A beam is gone at once.
    ///
    /// **PROVISIONAL**: which call of the client's stop reaches a ribbon (its slot 8) is not traced (§11.10); taken as
    /// the emitters'.
    pub fn stop(&mut self) {
        self.stopped = true;
    }

    /// Whether nothing of it is left once stopped.
    pub fn is_empty(&self, effect: &Effect) -> bool {
        match effect.ribbon.as_ref() {
            Some(r) if r.mode != 0 => self.stopped || !self.on,
            _ => self.sections.is_empty(),
        }
    }

    /// The living sections, the oldest first (tests).
    #[cfg(test)]
    pub fn sections(&self) -> &VecDeque<Section> {
        &self.sections
    }

    /// Advance one frame (`FUN_14031ee60`). `effect` must be the one this ribbon was made for.
    pub fn update(&mut self, effect: &Effect, frame: &Frame, rig: &Rig) {
        let Some(r) = effect.ribbon.as_ref() else { return };
        (self.space, self.scale) = (frame.space, frame.scale);
        let at = At::of(frame);
        self.clock_ms = self.clock_ms.wrapping_add(frame.dt_ms);
        let dt_ms = if r.flags & Ribbon::FLAG_CLAMP_TIME != 0 { frame.dt_ms.min(100) } else { frame.dt_ms };
        let t = dt_ms as f32 * 0.001;
        for (scroll, speed) in self.scroll.iter_mut().zip(r.scroll) {
            *scroll += speed * t;
        }
        self.turn_sheet(r);

        let model = rig.world.w_axis.truncate();
        let bone = frame.bone.w_axis.truncate();
        // **PROVISIONAL**: the instance's motion (`+0xB0`) and the length its vtable `+0x58` gives are taken as how
        // far the model moved this frame.
        let moved = self.model_was.map_or(Vec3::ZERO, |was| model - was);
        let reach = t * r.reference_speed;
        let motion = Motion {
            dt_ms,
            t,
            // Along the world's axes, as the emitters' (`FUN_14031ee60`'s fourth argument).
            acceleration: frame.space.from_world.transform_vector3(at.vec3(&r.acceleration)),
            model: moved,
            bone: self.bone_was.map_or(Vec3::ZERO, |was| bone - was),
            ratio: if reach > 0.0 { moved.length() / reach } else { 0.0 },
            fields: rig.fields,
        };
        (self.model_was, self.bone_was) = (Some(model), Some(bone));

        let curves = LifeCurves::new(r, at);
        self.on = sample_u8(&effect.enabled, frame.time_ms) != 0 && !self.stopped;
        if r.mode == 0 {
            self.age(effect, r, &curves, &motion);
            match self.place(r, frame).filter(|_| self.on) {
                Some(place) => self.emit(r, &place, &curves),
                None => self.emitting = false,
            }
        } else {
            self.lay_chain(r, rig, &curves);
        }
        // Whole turns of the texture do not show and come off, which keeps the scroll small: 1, or in U the ribbon's
        // length with a stretched texture.
        let length = match (r.flags & Ribbon::FLAG_STRETCH, self.sections.front()) {
            (0, _) => 1.0,
            (_, oldest) => (self.head.u - oldest.map_or(self.head.u, |s| s.u)).abs(),
        };
        for (scroll, turn) in self.scroll.iter_mut().zip([length, 1.0]) {
            if turn > 1e-4 && scroll.abs() > turn {
                *scroll -= turn.copysign(*scroll);
            }
        }
    }

    /// The texture sheet's frame: one on every `+0x3E8` ms, round again with flag `0x400`, else held at the last.
    fn turn_sheet(&mut self, r: &Ribbon) {
        if r.flags & Ribbon::FLAG_SHEET_ANIMATES == 0 || r.sheet_frame_ms == 0 {
            return;
        }
        // As the client's loop: a frame has passed once the clock is past its end.
        let passed = self.clock_ms.wrapping_sub(self.frame_ms).saturating_sub(1) / r.sheet_frame_ms;
        self.frame += passed;
        self.frame_ms = self.frame_ms.wrapping_add(passed * r.sheet_frame_ms);
        if self.frame >= r.sheet_frames {
            self.frame = match r.flags & Ribbon::FLAG_SHEET_LOOPS {
                0 => r.sheet_frames.saturating_sub(1),
                _ => self.frame % r.sheet_frames.max(1),
            };
        }
    }

    /// Where the emitter lays a section this frame, `None` for cross-section 4 without the parent's points.
    fn place(&mut self, r: &Ribbon, frame: &Frame) -> Option<Place> {
        if r.cross_section == CROSS_WEAPON {
            let trail = frame.trail?;
            let path = TrailPath::new(trail)?;
            // **PROVISIONAL**: past the first point the parent lacks its last one stands in; the client asks the
            // parent for each.
            let last = path.points.len() - 1;
            let points = std::array::from_fn(|i| path.points[i.min(last)]);
            if self.shares == [0.0; MAX_POINTS] && last > 0 {
                self.shares = std::array::from_fn(|i| path.lengths[i.min(last)]);
            }
            return Some(Place { centre: trail.center.unwrap_or(points[0]), points });
        }
        let centre = frame.bone.transform_point3(r.centre.into());
        let point = |i: usize| r.points.get(i).map_or(centre, |&p| frame.bone.transform_point3(p.into()));
        Some(Place { centre, points: std::array::from_fn(point) })
    }

    /// Age and move the ends and the sections (§11.5), and drop those whose life is over.
    fn age(&mut self, effect: &Effect, r: &Ribbon, curves: &LifeCurves, motion: &Motion) {
        let age_of = |s: &Section| age(s, r.life);
        let living = !self.sections.is_empty();
        for (end, extra) in [(&mut self.head, r.speed_ageing[0]), (&mut self.tail, r.speed_ageing[1])] {
            curves.apply(end, age_of(end));
            end.step(motion.t, motion.acceleration, r.u_per_metre);
            end.velocity += motion.push(effect, end.centre);
            if living {
                end.remaining -= motion.ageing(r, extra);
                end.shift(motion.carried(effect, age_of(end)));
            }
        }
        let Some(oldest) = self.sections.front().map(|s| s.u) else { return };
        // A whole turn off every U keeps them small, the texture where it was.
        let turn = if oldest > 1.0 { -1.0 } else if oldest < -1.0 { 1.0 } else { 0.0 };
        self.head.u += turn;
        self.tail.u += turn;
        let mut dead = 0;
        for i in 0..self.sections.len() {
            let before = i.checked_sub(1).map(|b| self.sections[b].centre);
            let s = &mut self.sections[i];
            s.u += turn;
            let age = age_of(s);
            s.shift(motion.carried(effect, age));
            if age >= 1.0 {
                self.tail = *s;
                dead = i + 1;
                continue;
            }
            s.step(motion.t, motion.acceleration, r.u_per_metre);
            if let (0, Some(before)) = (r.cross_section, before) {
                let direction = s.centre - before;
                s.direction = direction;
                if i == 1 {
                    self.sections[0].direction = direction;
                }
            }
            let s = &mut self.sections[i];
            s.velocity += motion.push(effect, s.centre);
            curves.apply(s, age);
            s.remaining -= motion.ageing(r, lerp(r.speed_ageing[0], r.speed_ageing[1], age));
        }
        self.sections.drain(..dead);
        self.dropped = self.dropped.wrapping_add(dead as u32);
    }

    /// Fill `s` at `place` (`FUN_14031e170`): no velocity, `remaining` ms to live, its U the one of `before` plus the
    /// step's length. The step is between the sections' first points; cross-section 0's is the first of the list the
    /// block still carries, not the centre.
    fn fill(&mut self, s: &mut Section, r: &Ribbon, place: &Place, remaining: i32, before: Option<Section>) {
        s.velocity = Vec3::ZERO;
        s.born_ms = self.clock_ms;
        s.remaining = remaining;
        (s.centre, s.points) = (place.centre, place.points);
        (s.u, s.direction) = (0.0, Vec3::ZERO);
        if let Some(before) = before {
            let step = (s.points[0] - before.points[0]).length();
            s.u = before.u + step * r.u_per_metre;
            let d = s.centre - before.centre;
            s.direction = Vec3::select(d.abs().cmplt(Vec3::splat(1e-5)), Vec3::ZERO, d);
            self.laid += step;
        }
    }

    /// A new section at `place`, the curves at its age.
    fn push(&mut self, r: &Ribbon, place: &Place, remaining: i32, curves: &LifeCurves) {
        let mut s = Section::default();
        self.fill(&mut s, r, place, remaining, self.sections.back().copied());
        let age = age(&s, r.life);
        curves.apply(&mut s, age);
        self.sections.push_back(s);
    }

    /// The emitter's frame while it is on (§11.4): the head at `place`, and a section when its time has come.
    fn emit(&mut self, r: &Ribbon, place: &Place, curves: &LifeCurves) {
        let life = i32::from(r.life);
        let before = self.sections.back().copied().filter(|_| self.sections.len() >= 2);
        let mut head = self.head;
        self.fill(&mut head, r, place, life, before);
        self.head = head;
        let interval = i64::from(r.interval);
        let now = i64::from(self.clock_ms);
        if !self.emitting {
            let mut tail = self.tail;
            self.fill(&mut tail, r, place, life, None);
            self.tail = tail;
            self.births = 0;
            self.last_birth = now - interval;
            self.emitting = true;
        }
        let Some(last) = birth(interval, now, self.last_birth) else { return };
        if self.births < 3 {
            self.births += 1;
        } else if r.flags & Ribbon::FLAG_SMOOTH != 0 {
            self.round_turn(r, place, curves);
        }
        if self.sections.len() >= self.capacity {
            if let Some(oldest) = self.sections.pop_front() {
                self.tail = oldest;
                self.dropped = self.dropped.wrapping_add(1);
            }
        }
        self.push(r, place, life, curves);
        self.last_birth = last;
        self.history.rotate_right(1);
        self.history[0] = *place;
    }

    /// Flag `0x8`: replace the last step with several along a curve, as many as the path bends there (§11.4).
    ///
    /// The bend is that of the second point's path. Cross-section 0 has one point: the client then reads history
    /// entries its births never write, so it sees no bend as long as they start at 0. **PROVISIONAL**: their
    /// allocator (`FUN_1402626b0`) is not read.
    fn round_turn(&mut self, r: &Ribbon, place: &Place, curves: &LifeCurves) {
        let (Some(oldest), true) = (self.sections.front(), self.points > 1 && self.sections.len() > 1) else { return };
        let [newest, older, first] = self.history;
        let bend = turn_bend([first.points[1], older.points[1], newest.points[1], place.points[1]]);
        let interval = i32::from(r.interval.max(1));
        let left = ((oldest.remaining + interval - 1) / interval).max(0);
        let room = self.capacity as i32 - left - self.sections.len() as i32 - 16;
        let n = turn_sections(bend, if r.cross_section == CROSS_WEAPON { TURN_WEAPON } else { TURN }, room);
        if n < 2 {
            return;
        }
        self.sections.pop_back();
        let from = self.sections.back().map_or(0, |s| s.remaining);
        let mut centres = [first.centre, older.centre, newest.centre, place.centre];
        let pull = outer_pull(centres);
        let points: [[Vec3; 4]; MAX_POINTS] = std::array::from_fn(|i| {
            pulled([first.points[i], older.points[i], newest.points[i], place.points[i]], pull)
        });
        let mut last = first.centre;
        for j in 1..=n {
            // The client pulls the centres' outer points in again at every sample.
            centres = pulled(centres, pull);
            let t = j as f32 / n as f32;
            let centre = catmull_rom(centres, t);
            if centre.distance_squared(last) <= TURN_STEP_SQUARED {
                continue;
            }
            last = centre;
            let at = Place { centre, points: std::array::from_fn(|i| catmull_rom(points[i], t)) };
            let remaining = from + (i32::from(r.life) - from) * j as i32 / n as i32;
            self.push(r, &at, remaining, curves);
        }
    }

    /// Mode 1: lay the chain on its curve between the two bones (§11.4), the oldest section at bone B.
    fn lay_chain(&mut self, r: &Ribbon, rig: &Rig, curves: &LifeCurves) {
        let bone = |i: u16| rig.world * rig.bones.get(usize::from(i)).copied().unwrap_or(Mat4::IDENTITY);
        let ends = r.chain_bones.map(bone);
        let [a, b] = ends.map(|m| m.w_axis.truncate());
        let length = (a - b).length();
        self.laid = length;
        let line = (a - b).normalize_or_zero();
        let tangent = |i: usize| {
            let along = if r.chain_tangents[i] == 1 { ends[i].z_axis.truncate().normalize_or_zero() } else { line };
            -along * r.chain_bend * length
        };
        let tangents = [tangent(0), tangent(1)];
        let place = |m: &Mat4| Place {
            centre: m.transform_point3(r.centre.into()),
            points: std::array::from_fn(|i| r.points.get(i).map_or(Vec3::ZERO, |&p| m.transform_point3(p.into()))),
        };
        let [from, to] = [place(&ends[0]), place(&ends[1])];

        curves.apply(&mut self.head, 0.0);
        curves.apply(&mut self.tail, 1.0);
        (self.head.centre, self.head.points) = (a, from.points);
        (self.tail.centre, self.tail.points) = (b, to.points);
        let count = self.sections.len();
        let step = if count > 1 { 1.0 / (count - 1) as f32 } else { 0.0 };
        // The texture slides with the end at B. **PROVISIONAL**: the remainder's divisor is lost, 1 leaves the
        // texture where it is.
        let oldest = self.sections[0];
        let was = if self.emitting { oldest.centre } else { b };
        self.emitting = true;
        let mut u = (oldest.u - (b - was).length() * r.u_per_metre) % 1.0;
        let mut before = b;
        for (i, s) in self.sections.iter_mut().enumerate() {
            curves.apply(s, age(s, r.life));
            let along = 1.0 - i as f32 * step;
            s.centre = hermite(a, b, tangents, along);
            s.direction = s.centre - before;
            let shift = s.centre - from.centre.lerp(to.centre, along);
            s.points = std::array::from_fn(|k| from.points[k].lerp(to.points[k], along) + shift);
            u += (s.centre - before).length() * r.u_per_metre;
            s.u = u;
            before = s.centre;
        }
        if r.flags & Ribbon::FLAG_POINTED != 0 {
            self.sections[count - 1].direction = Vec3::ZERO;
        } else if count > 1 {
            self.sections[0].direction = self.sections[1].centre - self.sections[0].centre;
        }
        self.head.u = self.sections[count - 1].u;
        self.tail.u = self.sections[0].u;
    }

    /// What the draw needs of the ribbon this frame, `None` with nothing to draw. `at` is the instance's playing
    /// sequences.
    pub fn strip(&self, effect: &Effect, at: At) -> Option<Strip> {
        let r = effect.ribbon.as_ref()?;
        let chain = r.mode != 0;
        if self.sections.len() < 2 || (chain && (!self.on || self.stopped)) {
            return None;
        }
        let oldest = self.sections[0];
        let (age_oldest, age_tail) = (age(&oldest, r.life), age(&self.tail, r.life));
        // The end shrinks smoothly toward the last section that died.
        let t = if oldest.remaining == self.tail.remaining {
            1.0
        } else {
            ((1.0 - age_oldest) / (age_tail - age_oldest)).clamp(0.0, 1.0)
        };
        let end = oldest.lerp(&self.tail, t);
        let newest = self.sections[self.sections.len() - 1];
        let length = [self.head.u - end.u, newest.u - end.u].into_iter().find(|&l| l > 1e-4);
        let sheet = r.flags & Ribbon::FLAG_SHEET_ANIMATES != 0
            && r.flags & (Ribbon::FLAG_STRETCH | Ribbon::FLAG_STRETCH_DISTORTION) != 0;
        let columns = 1u32 << r.sheet_columns_log2.min(16);
        let [w, h] = r.sheet_frame_size;
        let sheet = match sheet {
            true => [(self.frame % columns) as f32 * w, (self.frame / columns) as f32 * h, w, h],
            false => [0.0, 0.0, 1.0, 1.0],
        };
        let flag = |f: u32| r.flags & f != 0;
        let mut sections = Vec::with_capacity(self.sections.len() + 2);
        sections.push(end);
        sections.extend(&self.sections);
        sections.push(self.head);
        if self.space != Space::WORLD {
            sections.iter_mut().for_each(|s| s.place(&self.space.to_world));
        }
        Some(Strip {
            sections,
            cross_section: r.cross_section,
            points: self.points,
            shares: self.shares,
            chain,
            narrows: flag(Ribbon::FLAG_NARROWS),
            two_colours: flag(Ribbon::FLAG_TWO_COLOURS),
            v_repeat: r.v_repeat,
            scroll: self.scroll,
            life: r.life,
            scale: self.scale,
            dropped: self.dropped,
            wave: (r.wave != 0).then(|| Wave {
                across: r.wave == 2,
                amplitude: at.f32(&r.wave_amplitude),
                phase: at.f32(&r.wave_length) * if flag(Ribbon::FLAG_WAVE_ONCE) { 1.0 } else { self.laid },
                turned: self.clock_ms as f32 * at.f32(&r.wave_speed),
                random: flag(Ribbon::FLAG_WAVE_RANDOM),
                fade: at.f32(&r.wave_fade),
                fades: Ribbon::FLAG_WAVE_FADES.map(flag),
                ends: [self.head.u, self.tail.u],
                metres_per_u: if r.u_per_metre == 0.0 { 0.0 } else { 1.0 / r.u_per_metre },
            }),
            stretch: flag(Ribbon::FLAG_STRETCH).then(|| [end.u, length.map_or(0.0, |l| 1.0 / l)]),
            texture_matrix: texture_matrix(Ribbon::FLAG_FLIP.map(flag), r.texture_angle),
            sheet,
            texture_blend: r.texture_blend,
            blend_range: r.blend_range,
            blend_sharpness: r.blend_sharpness,
            opacity: 1.0,
        })
    }
}

/// How far `s` is through a life of `life` ms: 0 = born, 1 = dead.
fn age(s: &Section, life: u16) -> f32 {
    let life = i32::from(life.max(1));
    (life - s.remaining) as f32 / life as f32
}

/// Whether a section is born at `now`, `last` being the last birth's time, and then what that becomes: at the frame
/// nearest to its time, the average rate kept (§11.4).
fn birth(interval: i64, now: i64, last: i64) -> Option<i64> {
    ((interval + 1) / 2 <= now - last).then(|| now - (interval / 2).min(now - interval - last))
}

/// Each point's share of the way across: the running length along the list over the whole. In pairs only the steps
/// inside a pair count.
fn shares(points: &[[f32; 3]], pairs: bool) -> [f32; MAX_POINTS] {
    let mut out = [0.0; MAX_POINTS];
    let mut total = 0.0;
    for i in 1..points.len().min(MAX_POINTS) {
        if !pairs || i % 2 == 1 {
            total += Vec3::from(points[i]).distance(points[i - 1].into());
        }
        out[i] = total;
    }
    out.map(|l| if total == 0.0 { 0.0 } else { l / total })
}

/// The angle between two steps, 0 when either has no length.
fn angle(a: Vec3, b: Vec3) -> f32 {
    let (a, b) = (a.normalize_or_zero(), b.normalize_or_zero());
    if a == Vec3::ZERO || b == Vec3::ZERO { 0.0 } else { a.dot(b).clamp(-1.0, 1.0).acos() }
}

/// How far a path through four places, the oldest first, turns over its middle step, radians: the angles between that
/// step and the lines past either of its ends.
///
/// **PROVISIONAL**: the second angle's arguments are read off the zero-length tests around it (§11.10).
fn turn_bend([oldest, older, newest, now]: [Vec3; 4]) -> f32 {
    angle(newest - older, now - older) + angle(older - newest, oldest - newest)
}

/// How many sections round a turn of `bend` radians off at `per_radian`, with `room` left in the ring.
fn turn_sections(bend: f32, per_radian: f32, room: i32) -> u32 {
    let n = ((bend * per_radian).ceil() as u32).min(MAX_TURN_SECTIONS);
    if room < n as i32 { room.max(1) as u32 } else { n }
}

/// How far in the farther of a turn's two outer points is pulled, for its chord to be as long as the other's: whether
/// it is the last one, and the share of the way kept.
fn outer_pull([p0, p1, p2, p3]: [Vec3; 4]) -> (bool, f32) {
    let (first, last) = (p0.distance_squared(p2), p1.distance_squared(p3));
    match last.total_cmp(&first) {
        std::cmp::Ordering::Greater => (true, (first / last).sqrt()),
        std::cmp::Ordering::Less => (false, (last / first).sqrt()),
        std::cmp::Ordering::Equal => (true, 1.0),
    }
}

/// `p` with the outer point [`outer_pull`] names pulled in.
fn pulled([p0, p1, p2, p3]: [Vec3; 4], (last, share): (bool, f32)) -> [Vec3; 4] {
    if last { [p0, p1, p2, p1.lerp(p3, share)] } else { [p2.lerp(p0, share), p1, p2, p3] }
}

/// The Catmull-Rom spline between the middle two of four points (`FUN_1401adf30`).
fn catmull_rom([p0, p1, p2, p3]: [Vec3; 4], t: f32) -> Vec3 {
    let (t2, t3) = (t * t, t * t * t);
    p0 * (-0.5 * t3 + t2 - 0.5 * t)
        + p1 * (1.5 * t3 - 2.5 * t2 + 1.0)
        + p2 * (-1.5 * t3 + 2.0 * t2 + 0.5 * t)
        + p3 * (0.5 * t3 - 0.5 * t2)
}

/// The Hermite curve from `a` (`s` = 0) to `b` (`s` = 1) with the tangents `t` there.
fn hermite(a: Vec3, b: Vec3, t: [Vec3; 2], s: f32) -> Vec3 {
    let (s2, s3) = (s * s, s * s * s);
    a * (2.0 * s3 - 3.0 * s2 + 1.0) + b * (3.0 * s2 - 2.0 * s3) + t[0] * (s3 - 2.0 * s2 + s) + t[1] * (s3 - s2)
}

/// The texture matrix's two rows (`FUN_14032f8b0`): flipped, then turned, both about the texture's centre.
fn texture_matrix(flip: [bool; 2], angle: f32) -> [[f32; 3]; 2] {
    let (sin, cos) = angle.sin_cos();
    let [fu, fv] = flip.map(|f| if f { -1.0 } else { 1.0 });
    let row = |u: f32, v: f32| [u * fu, v * fv, 0.5 - 0.5 * (u * fu + v * fv)];
    [row(cos, -sin), row(sin, cos)]
}

/// The wave along a ribbon (§11.6).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Wave {
    /// Sideways, moving the ribbon; else the texture.
    across: bool,
    amplitude: f32,
    /// The phase from the oldest end to the newest, and how far it has turned, radians.
    phase: f32,
    turned: f32,
    random: bool,
    /// The distance from an end within which it fades, m; whether it does at the newest and at the oldest.
    fade: f32,
    fades: [bool; 2],
    /// The U of the newest and the oldest end, and the metres of 1 in U.
    ends: [f32; 2],
    metres_per_u: f32,
}

impl Wave {
    /// The wave at a section with `left` of its life left.
    fn at(&self, s: &Section, left: f32) -> f32 {
        let phase = self.turned + left * self.phase;
        let wave = self.amplitude
            * if self.random {
                // Three weights, then three factors, from a generator seeded with the birth.
                // **PROVISIONAL**: what the factors multiply is lost in the pseudocode; taken as the whole phase.
                let mut rng = Rng::new(u64::from(s.born_ms).wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
                let weights: [f32; 3] = std::array::from_fn(|_| rng.range(0.0, 1.0));
                let factors: [f32; 3] = std::array::from_fn(|_| rng.range(0.0, 1.0));
                let sum: f32 = weights.iter().sum();
                let mix: f32 = weights.iter().zip(factors).map(|(w, f)| w * (phase * f).sin()).sum();
                if sum == 0.0 { 0.0 } else { mix / sum }
            } else {
                phase.sin()
            };
        let mut out = wave;
        for (end, _) in self.ends.iter().zip(self.fades).filter(|(_, fades)| *fades) {
            let distance = ((s.u - end) * self.metres_per_u).abs();
            if distance < self.fade {
                let faded = wave * (distance / self.fade).clamp(0.0, 1.0);
                if faded.abs() < out.abs() {
                    out = faded;
                }
            }
        }
        out
    }
}

/// A vertex of a ribbon (`ribbon.wgsl`'s input).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vertex {
    /// Relative to the camera.
    pub position: [f32; 3],
    /// R, G, B and the opacity.
    pub colour: [u8; 4],
    pub uv: [f32; 2],
    /// Remaining life ÷ life.
    pub left: f32,
}

/// A ribbon as the draw takes it: its sections, and what the shader needs.
#[derive(Debug, Clone)]
pub struct Strip {
    /// The shrinking end, the living sections from the oldest, and the head.
    sections: Vec<Section>,
    cross_section: u8,
    points: usize,
    shares: [f32; MAX_POINTS],
    chain: bool,
    narrows: bool,
    two_colours: bool,
    v_repeat: f32,
    scroll: [f32; 2],
    life: u16,
    scale: f32,
    dropped: u32,
    wave: Option<Wave>,
    /// With flag `0x1`, the U of the oldest end and 1 / the ribbon's length in U.
    pub stretch: Option<[f32; 2]>,
    /// The texture coordinate's rows, and a sheet frame's place and size in the texture.
    pub texture_matrix: [[f32; 3]; 2],
    pub sheet: [f32; 4],
    /// The blend of the textures (`+0x3CC`) over the remaining life.
    pub texture_blend: u16,
    pub blend_range: [f32; 2],
    pub blend_sharpness: f32,
    /// What its host fades it by.
    pub opacity: f32,
}

impl Strip {
    /// Vertices across a section.
    fn columns(&self) -> usize {
        if self.cross_section == 0 { 3 } else { self.points }
    }

    /// Its sections, and the oldest and newest's place, U, width and opacity, for `--dump-particles`.
    pub fn describe(&self) -> String {
        let end = |s: Option<&Section>| {
            s.map_or(String::new(), |s| {
                format!("{:.2} U {:.2} width {:.2} opacity {:.2}", s.centre, s.u, s.width, s.opacity)
            })
        };
        format!("{} sections, {} .. {}", self.sections.len(), end(self.sections.first()), end(self.sections.last()))
    }

    /// How many vertices and indices [`Strip::build`] adds.
    pub fn size(&self) -> (usize, usize) {
        let quads = self.columns() - 1 - usize::from(self.cross_section == CROSS_PAIR);
        (self.sections.len() * self.columns(), (self.sections.len() - 1) * quads * 6)
    }

    /// Add its vertices, placed for a camera at `eye`, and its triangles (`FUN_140323d50`). With `forward`, the
    /// camera's view, the segments go from the farthest to the nearest, for the alpha blend.
    pub fn build(&self, eye: Vec3, forward: Option<Vec3>, vertices: &mut Vec<Vertex>, indices: &mut Vec<u32>) {
        let base = vertices.len() as u32;
        let columns = self.columns();
        let mut narrow: Option<(f32, i32)> = None;
        for s in &self.sections {
            let left = s.remaining as f32 / f32::from(self.life.max(1));
            let wave = self.wave.as_ref().map_or(0.0, |w| w.at(s, left));
            let (sideways, texture) = match self.wave {
                Some(Wave { across: true, .. }) => (wave, 0.0),
                _ => (0.0, wave),
            };
            let positions = match self.cross_section {
                0 => self.facing(s, eye, sideways, &mut narrow),
                _ => {
                    let by = (s.points[self.points - 1] - s.points[0]) * sideways;
                    let k = s.width * self.scale;
                    s.points.map(|p| s.centre + (p - by - s.centre) * k)
                }
            };
            for (i, p) in positions.iter().take(columns).enumerate() {
                let across = i as f32 / (columns - 1) as f32;
                let colour = if self.two_colours { s.colours[0].lerp(s.colours[1], across) } else { s.colours[0] };
                let v = if self.cross_section == 0 { across } else { self.shares[i] * self.v_repeat };
                let byte = |c: f32| (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                vertices.push(Vertex {
                    position: (*p - eye).into(),
                    colour: [byte(colour.x), byte(colour.y), byte(colour.z), byte(s.opacity * self.opacity)],
                    uv: [s.u + self.scroll[0], v + self.scroll[1] + texture],
                    left,
                });
            }
        }
        let mut segments: Vec<u32> = (0..self.sections.len() as u32 - 1).collect();
        if let Some(forward) = forward {
            let depth = |i: &u32| (self.sections[*i as usize].centre - eye).dot(forward);
            segments.sort_by(|a, b| depth(b).total_cmp(&depth(a)));
        }
        let wide = columns as u32;
        for (row, segment) in segments.into_iter().enumerate() {
            for column in 0..wide - 1 {
                if self.cross_section == CROSS_PAIR && column == wide / 2 - 1 {
                    continue;
                }
                let a = base + segment * wide + column;
                let (b, c, d) = (a + 1, a + wide, a + wide + 1);
                // The diagonals alternate like a chessboard, and stay as sections die.
                let odd = (row as u32).wrapping_add(column).wrapping_add(self.dropped) & 1 != 0;
                indices.extend(if odd { [a, b, d, a, d, c] } else { [a, b, c, b, d, c] });
            }
        }
    }

    /// Cross-section 0's three positions: across the ribbon, square to the view (`FUN_1403220c0`). `narrow` is the
    /// last section's narrowing and remaining life.
    fn facing(&self, s: &Section, eye: Vec3, wave: f32, narrow: &mut Option<(f32, i32)>) -> [Vec3; MAX_POINTS] {
        let view = (s.centre - eye).normalize_or_zero();
        let across = view.cross(s.direction.normalize_or_zero());
        let mut f = 1.0;
        if self.narrows {
            f = across.length();
            if let (Some((before, remaining)), false) = (*narrow, self.chain) {
                // **PROVISIONAL**: the weight's arguments are lost; it falls with the time between the two.
                let apart = (s.remaining - remaining).abs() as f32 * 0.001;
                f += (before - f) * (-NARROW_RATE * apart).exp();
            }
            *narrow = Some((f, s.remaining));
        }
        let side = across.normalize_or_zero();
        let half = s.width * 0.5 * self.scale * f;
        let at = |o: f32| s.centre + side * o;
        [at(-half - wave), at(-wave), at(half - wave), Vec3::ZERO]
    }
}

#[cfg(test)]
#[path = "ribbons_tests.rs"]
mod tests;
