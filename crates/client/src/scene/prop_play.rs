//! Which of its sequences a placed prop plays, and since when (`FUN_140379330`, `spec/rules/model-lights.md` §2.1).
//!
//! A model can have several records of one sequence id, each with a weight and with the hours it is for. A lamp has one that
//! is dark by day and one that shines by night, and so do the maps' `N_LIT_*` lights. The client picks one as the prop
//! starts and again each time one ends, so a lamp comes on at the first end after its hour, fading over the record's own
//! blend time.
//!
//! **PROVISIONAL**: the placements of a model all play the same, as its pose is shared; the client draws for each.

use openstar_vfs::m3::{Animation, Model};

use super::actions::pick_variant;
use crate::particles::Layer;

/// `AP_State0_Idle`, which a placed prop plays, and `Default_Stand`.
const STATE_0: u16 = 1118;
const STAND: u16 = 150;

/// A prop's sequence as it plays.
#[derive(Debug, Clone, Default)]
pub(super) struct PropPlay {
    /// The records of the sequence's id.
    variants: Vec<Animation>,
    /// The one playing, and since when (scene time, ms).
    now: usize,
    since: f32,
    /// The one before it, which it fades in over from its last frame.
    before: Option<usize>,
    /// How many were picked.
    picks: u32,
}

/// Which of `variants` is played at second `hour` of the day: of those that are for that hour, or of all when none is, one
/// by weight (`FUN_1402f6c40`).
fn pick(variants: &[Animation], hour: u32, seed: u16) -> usize {
    let any = variants.iter().any(|a| a.is_for(hour));
    let of = |a: &&Animation| !any || a.is_for(hour);
    let picked = pick_variant(|| variants.iter().filter(of), seed);
    picked.and_then(|p| variants.iter().position(|a| std::ptr::eq(a, p))).unwrap_or(0)
}

/// How long a record plays: one of a single frame until it has faded in (`FUN_1402f80c0`).
fn duration(a: &Animation) -> f32 {
    if a.duration_ms() > 0 { a.duration_ms() as f32 } else { f32::from(a.blend_ms).max(1.0) }
}

impl PropPlay {
    /// Sequence 1118 (`AP_State0_Idle`), which a placed prop plays (its `+0x16c`, set at `0x1403759e1` and played by
    /// `FUN_140379330`), if the model has it, else 150 (`DefaultStand`), else its first looping sequence; `None` for a
    /// model with none that has a length. **PROVISIONAL**: a model without 1118 goes on to the entry its lookup table
    /// names (`0x1402f6cd4`), which is not read.
    pub(super) fn of(model: &Model) -> Option<PropPlay> {
        PropPlay::sequence(model, STATE_0).or_else(|| PropPlay::sequence(model, STAND)).or_else(|| {
            let long = model.animations.iter().find(|a| a.loops() && a.end_ms > a.start_ms)?;
            PropPlay::sequence(model, long.sequence_id)
        })
    }

    /// Sequence `id`, if the model has one with a length.
    pub(super) fn sequence(model: &Model, id: u16) -> Option<PropPlay> {
        let variants: Vec<Animation> = model.animations.iter().filter(|a| a.sequence_id == id).copied().collect();
        variants.iter().any(|a| a.end_ms > a.start_ms).then(|| PropPlay { variants, ..PropPlay::default() })
    }

    /// One that goes round from `start_ms` of the model's timeline for `length_ms`.
    pub(super) fn window(start_ms: u32, length_ms: u32) -> PropPlay {
        let one = Animation { start_ms, end_ms: start_ms + length_ms, ..Animation::default() };
        PropPlay { variants: vec![one], ..PropPlay::default() }
    }

    /// Move on to scene time `elapsed_ms`, at second `hour` of the day. One with a single record goes round by itself
    /// (flag 0x10, `0x14037936c`).
    pub(super) fn advance(&mut self, elapsed_ms: f32, hour: u32) {
        if self.variants.len() < 2 {
            return;
        }
        let end = self.since + duration(&self.variants[self.now]);
        if self.picks > 0 && elapsed_ms < end {
            return;
        }
        // The client's seed is random. This one is the same for all that goes by one model: its bones, its lights and its
        // materials.
        let seed = (self.picks.wrapping_mul(0x9E37_79B9) >> 16) as u16;
        let next = pick(&self.variants, hour, seed);
        self.before = (self.picks > 0).then_some(self.now);
        self.picks += 1;
        self.now = next;
        // It starts where the last one ended, unless that is long ago.
        self.since = if self.before.is_some() && elapsed_ms - end < duration(&self.variants[next]) { end } else { elapsed_ms };
    }

    /// The model's times it is at and how much of each there is, the oldest first. One that is never told to
    /// [`advance`](Self::advance), as on the PreGame stage, goes round in its first record.
    pub(super) fn layers(&self, elapsed_ms: f32) -> Vec<Layer> {
        let Some(a) = self.variants.get(self.now) else { return vec![(0.0, 1.0)] };
        let (start, length) = (a.start_ms as f32, a.duration_ms() as f32);
        if self.variants.len() < 2 || self.picks == 0 {
            return vec![(start + elapsed_ms.rem_euclid(length.max(1.0)), 1.0)];
        }
        let into = (elapsed_ms - self.since).max(0.0);
        let now = start + into.min(length);
        let blend = f32::from(a.blend_ms);
        match self.before {
            Some(before) if into < blend => vec![(self.variants[before].end_ms as f32, 1.0), (now, into / blend)],
            _ => vec![(now, 1.0)],
        }
    }

    /// The time of the model's timeline it is at, that of the newest.
    pub(super) fn track_time(&self, elapsed_ms: f32) -> f32 {
        self.layers(elapsed_ms).last().map_or(0.0, |l| l.0)
    }

    /// How long the sequence is, ms.
    pub(super) fn length_ms(&self) -> f32 {
        self.variants.get(self.now).map_or(0.0, |a| a.duration_ms() as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `N_LIT_Point_Med.m3`'s two stands: dark from 02:30 to 21:30, and shining from 21:30 to 02:30.
    fn night_light() -> Vec<Animation> {
        let stand = |start_ms, end_ms, hours| Animation {
            sequence_id: STAND, flags: 1, weight: 1, blend_ms: 1000, start_ms, end_ms, hours, ..Animation::default()
        };
        vec![stand(0, 3300, (9000, 77400)), stand(6633, 9967, (77400, 9000))]
    }

    fn play(variants: Vec<Animation>) -> PropPlay {
        PropPlay { variants, ..PropPlay::default() }
    }

    #[test]
    fn a_sequence_is_picked_by_the_hour() {
        let v = night_light();
        let at = |hour| [0, 0x7FFF, 0xFFFF].map(|seed| pick(&v, hour, seed));
        assert_eq!(at(0), [1; 3]);
        assert_eq!(at(8999), [1; 3]);
        assert_eq!(at(9000), [0; 3]);
        assert_eq!(at(43200), [0; 3]);
        assert_eq!(at(77399), [0; 3]);
        assert_eq!(at(77400), [1; 3]);
        assert_eq!(at(86399), [1; 3]);
    }

    #[test]
    fn with_none_for_the_hour_all_take_part() {
        let mut v = night_light();
        v[0].hours = (9000, 10000);
        v[1].hours = (10000, 11000);
        assert_eq!([0, 0xFFFF].map(|seed| pick(&v, 0, seed)), [0, 1]);
        // One for the whole day is among those for any hour.
        v[0].hours = (0, 0);
        assert_eq!([0, 0xFFFF].map(|seed| pick(&v, 0, seed)), [0, 0]);
        assert_eq!([0, 0xFFFF].map(|seed| pick(&v, 10500, seed)), [0, 1]);
    }

    #[test]
    fn a_lamp_comes_on_as_its_loop_ends() {
        let mut p = play(night_light());
        p.advance(500.0, 77000);
        assert_eq!(p.layers(600.0), [(100.0, 1.0)]);
        // Its hour has come, but the dark loop goes on to its end.
        p.advance(3000.0, 77400);
        assert_eq!(p.layers(3000.0), [(2500.0, 1.0)]);
        p.advance(3810.0, 77400);
        assert_eq!(p.since, 3800.0);
        assert_eq!(p.layers(4300.0), [(3300.0, 1.0), (7133.0, 0.5)]);
        assert_eq!(p.layers(4900.0), [(7733.0, 1.0)]);
        // A frame that comes long after starts afresh.
        p.advance(60_000.0, 77400);
        assert_eq!((p.since, p.now), (60_000.0, 1));
    }

    #[test]
    fn one_record_goes_round_whatever_the_hour() {
        let mut p = play(night_light()[1..].to_vec());
        p.advance(9999.0, 43200);
        assert_eq!(p.layers(3434.0), [(6733.0, 1.0)]);
        assert_eq!(p.track_time(3434.0), 6733.0);
    }

    #[test]
    fn a_still_record_lasts_until_it_has_faded_in() {
        let mut v = night_light();
        (v[0].end_ms, v[0].blend_ms) = (0, 5000);
        let mut p = play(v);
        p.advance(0.0, 43200);
        p.advance(4999.0, 0);
        assert_eq!(p.now, 0);
        p.advance(5000.0, 0);
        assert_eq!(p.now, 1);
    }
}
