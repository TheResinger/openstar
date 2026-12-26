//! The rooms of the buildings the world places ([`crate::structure::Room`]) and what light is in which.
//!
//! The client draws a structure's inside sectors one by one, each into its own part of the screen, and lights that part
//! with the sector's own sky and with the lights that are in it or come in through its portals (`FUN_140366730`,
//! `FUN_1403914b0`, `FUN_140390390`; `spec/rules/structure-i3.md` §4). We draw the whole scene at once, so each thing drawn
//! carries the number its room has this frame, and each light the numbers of the rooms it shines in.
//!
//! The openings are taken as spheres and not cut to their shape, so a light that comes through one lights all of the room
//! behind that it reaches. **PROVISIONAL**, like the light of the two rooms' skies near an opening, which the client blends
//! (`FUN_140261280`) and we do not.

use std::collections::HashMap;
use std::sync::Arc;

use glam::{Mat4, Vec3, Vec4};

use crate::lights::{structure_light, Extent, LightBlock, EVERY_ROOM};
use crate::structure::{Building, Solid, DEFAULT_SKY};

/// How many rooms can be told apart in a frame, the open air being the first (`scene.wgsl` `Item.room`). The furthest from
/// the eye share the last number.
pub const NUMBERS: usize = 32;
/// How many skies light rooms in a frame, with the open air's (`scene.wgsl` `ROOM_SKIES`).
pub const SKIES: usize = 16;

/// What is known of a sector once its file is read.
#[derive(Debug, Clone, Default)]
pub struct SectorFile {
    pub walls: Option<Arc<Solid>>,
    /// The sky its own file names, 0 for none.
    pub sky: u32,
    /// The zone its own file names, 0 for none.
    pub zone: u32,
}

/// An inside sector where it stands in the world.
struct Room {
    inverse: Mat4,
    walls: Arc<Solid>,
    /// Its `WorldSky.tbl` id.
    pub sky: u32,
    /// Its `WorldZone.tbl` id, 0 for none.
    zone: u32,
    centre: Vec3,
    radius: f32,
    /// The openings out of it: the sphere around each and the room behind, `None` for the open air.
    gaps: Vec<(Vec3, f32, Option<usize>)>,
}

/// Every room of the placed buildings whose sectors are read.
#[derive(Default)]
pub struct Rooms {
    rooms: Vec<Room>,
    /// The openings from the open air into a room.
    doors: Vec<(Vec3, f32, usize)>,
    /// The lights that structures bring, and the room each is in.
    lights: Vec<(LightBlock, Option<usize>)>,
}

/// The rooms' numbers and the skies' places in one frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Numbers {
    /// By room: its number and its sky's place.
    rooms: Vec<(u8, u8)>,
    /// The skies in their places after the open air's.
    pub skies: Vec<u32>,
}

impl Numbers {
    /// What the shader is told of a thing in `room`, `None` for the open air: its sky's place and its number.
    pub fn of(&self, room: Option<usize>) -> (u8, u8) {
        let (number, sky) = room.and_then(|r| self.rooms.get(r)).copied().unwrap_or_default();
        (sky, number)
    }

    fn bit(&self, room: Option<usize>) -> u32 {
        1 << self.of(room).1
    }
}

impl Rooms {
    /// The rooms of a building at `world`, of colour and opacity `tint`, by their sectors' index in it: `None` for one that is the outside or not there yet.
    pub fn add(
        &mut self,
        building: &Building,
        world: Mat4,
        tint: Vec4,
        files: &HashMap<String, SectorFile>,
    ) -> Vec<Option<usize>> {
        let first = self.rooms.len();
        let mut next = first;
        let places: Vec<Option<usize>> = building
            .rooms
            .iter()
            .map(|room| {
                let walls = files.get(&*room.model).filter(|_| !room.exterior)?.walls.as_ref()?;
                (walls.min.cmplt(walls.max).all()).then(|| {
                    next += 1;
                    next - 1
                })
            })
            .collect();
        let scale = world.x_axis.truncate().length();
        for (room, _) in building.rooms.iter().zip(&places).filter(|(_, place)| place.is_some()) {
            let file = &files[&*room.model];
            let walls = file.walls.clone().expect("placed with them");
            let sky = [room.sky, file.sky, DEFAULT_SKY].into_iter().find(|&s| s != 0).unwrap_or(DEFAULT_SKY);
            let zone = if room.zone != 0 { room.zone } else { file.zone };
            let centre = world.transform_point3((walls.min + walls.max) * 0.5);
            let radius = (walls.max - walls.min).length() * 0.5 * scale;
            self.rooms.push(Room { inverse: world.inverse(), walls, sky, zone, centre, radius, gaps: Vec::new() });
        }
        for gap in &building.gaps {
            let [a, b] = gap.rooms.map(|r| places.get(r).copied().flatten());
            let (centre, radius) = (world.transform_point3(gap.centre), gap.radius * scale);
            for (from, to) in [(a, b), (b, a)] {
                match (from, to) {
                    (Some(from), to) => self.rooms[from].gaps.push((centre, radius, to)),
                    (None, Some(to)) => self.doors.push((centre, radius, to)),
                    (None, None) => {}
                }
            }
        }
        self.lights.extend(building.lights.iter().filter_map(|light| {
            Some((structure_light(light, world, tint)?, places.get(light.sector).copied().flatten()))
        }));
        places
    }

    pub fn len(&self) -> usize {
        self.rooms.len()
    }

    /// The structures' own lights and the room each is in.
    pub fn lights(&self) -> &[(LightBlock, Option<usize>)] {
        &self.lights
    }

    /// The room `p` is in, `None` in the open air. Where rooms lie in one another the smallest has it.
    pub fn at(&self, p: Vec3) -> Option<usize> {
        let inside = self.rooms.iter().enumerate().filter(|(_, r)| {
            (p - r.centre).length_squared() <= r.radius * r.radius && r.walls.holds(r.inverse.transform_point3(p))
        });
        inside.min_by(|a, b| a.1.radius.total_cmp(&b.1.radius)).map(|(i, _)| i)
    }

    /// The sky of room `room`.
    pub fn sky(&self, room: usize) -> Option<u32> {
        self.rooms.get(room).map(|r| r.sky)
    }

    /// The zone of room `room`, `None` where nothing names one.
    pub fn zone(&self, room: usize) -> Option<u32> {
        self.rooms.get(room).map(|r| r.zone).filter(|&zone| zone != 0)
    }

    /// The skies of the rooms within `reach` of `eye`, the nearest first, no more than there are places for.
    pub fn skies(&self, eye: Vec3, reach: f32) -> Vec<u32> {
        self.number(eye, reach).skies
    }

    /// Number the rooms by how far they are from `eye`. Those further than `reach` are numbered with the last ones.
    pub fn number(&self, eye: Vec3, reach: f32) -> Numbers {
        let distance = |r: &Room| ((r.centre - eye).length() - r.radius).max(0.0);
        let mut order: Vec<(f32, usize)> = self.rooms.iter().map(distance).zip(0..).collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0).then(self.rooms[a.1].radius.total_cmp(&self.rooms[b.1].radius)));
        let mut numbers = Numbers { rooms: vec![(NUMBERS as u8 - 1, 0); self.rooms.len()], skies: Vec::new() };
        for (nth, &(distance, room)) in order.iter().enumerate() {
            if distance > reach {
                break;
            }
            let sky = self.rooms[room].sky;
            let place = numbers.skies.iter().position(|&s| s == sky).or_else(|| {
                let place = numbers.skies.len();
                (place + 1 < SKIES).then(|| {
                    numbers.skies.push(sky);
                    place
                })
            });
            numbers.rooms[room] = ((nth + 1).min(NUMBERS - 1) as u8, place.map_or(0, |p| p as u8 + 1));
        }
        numbers
    }

    /// The numbers, a bit each, of the rooms a light of `room` that reaches `extent` shines in: its own, and those it gets
    /// to through openings within its reach.
    pub fn lit_by(&self, extent: &Extent, room: Option<usize>, numbers: &Numbers) -> u32 {
        if self.rooms.is_empty() {
            return EVERY_ROOM;
        }
        let mut lit = numbers.bit(room);
        let mut seen = vec![room];
        let mut next = 0;
        while let Some(&from) = seen.get(next) {
            next += 1;
            let mut through = |centre: Vec3, radius: f32, to: Option<usize>| {
                if !seen.contains(&to) && extent.touches(centre, radius) {
                    lit |= numbers.bit(to);
                    seen.push(to);
                }
            };
            match from {
                Some(from) => self.rooms[from].gaps.iter().for_each(|&(c, r, to)| through(c, r, to)),
                None => self.doors.iter().for_each(|&(c, r, to)| through(c, r, Some(to))),
            }
        }
        lit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::{Gap, Room as Sector};
    use openstar_vfs::i3::{self, TriangleFlags, TriangleTree};

    /// A cube's shell, 10 m a side with its floor at 0 and its middle at `x`, whose own file names `sky`.
    fn cube(x: f32, sky: u32) -> SectorFile {
        let level = |y: f32, up: bool| {
            let c = [[x - 5.0, y, -5.0], [x - 5.0, y, 5.0], [x + 5.0, y, 5.0], [x + 5.0, y, -5.0]];
            if up { [0, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] }.map(|i| c[i])
        };
        let mut sector = i3::Sector {
            name: String::new(),
            world_sky: sky,
            world_zone: 0,
            exterior: false,
            min: [0.0; 3],
            max: [0.0; 3],
            vertices: Vec::new(),
            indices: (0..12).collect(),
            triangles: vec![TriangleFlags(TriangleFlags::SHELL); 4],
            looks: Vec::new(),
            ranges: Vec::new(),
            portals_out: Vec::new(),
            portals_in: Vec::new(),
            attachments: Vec::new(),
            lights: Vec::new(),
            hooks: Vec::new(),
            prop_sets: Vec::new(),
            tree: TriangleTree::flat(4),
        };
        sector.vertices = [level(0.0, true), level(10.0, false)]
            .concat()
            .into_iter()
            .map(|position| openstar_vfs::m3::Vertex {
                position,
                normal: [0.0; 3],
                tangent: [0.0; 3],
                bitangent: [0.0; 3],
                uv0: [0.0; 2],
                uv1: [0.0; 2],
                bone_indices: [0; 4],
                bone_weights: [0.0; 4],
                colour: [0; 4],
                blend_weights: [0; 4],
                sway: 0,
            })
            .collect();
        SectorFile { walls: Solid::of(&sector, &[]).map(Arc::new), sky, zone: sky + 300 }
    }

    /// The outside, then two rooms side by side with an opening between them, and a door out of the first.
    fn house() -> (Building, HashMap<String, SectorFile>) {
        let sector = |model: &str, exterior, sky| Sector { model: model.into(), exterior, sky, zone: sky };
        let building = Building {
            rooms: vec![sector("out", true, 0), sector("a", false, 0), sector("b", false, 9)],
            gaps: vec![
                Gap { rooms: [1, 2], centre: Vec3::new(5.0, 1.0, 0.0), radius: 1.0 },
                Gap { rooms: [0, 1], centre: Vec3::new(-5.0, 1.0, 0.0), radius: 1.0 },
            ],
            ..Default::default()
        };
        let files = [("out", cube(0.0, 1)), ("a", cube(0.0, 7)), ("b", cube(10.0, 8))];
        (building, files.map(|(k, f)| (k.to_string(), f)).into())
    }

    fn lamp(at: Vec3, far: f32) -> Extent {
        LightBlock {
            position: at.extend(1.0),
            direction: Vec4::new(0.0, -1.0, 0.0, 1.0),
            x: Vec4::X.truncate().extend(0.0),
            y: Vec4::Y,
            z: Vec4::Z,
            ambient: Vec4::ZERO,
            colour: Vec4::ONE,
            edge: Vec4::ZERO,
            reach: Vec4::new(0.0, 1.0, -1.0 / far, 1.0),
        }
        .extent()
        .unwrap()
    }

    #[test]
    fn a_place_is_in_its_room() {
        let (building, files) = house();
        let mut rooms = Rooms::default();
        // Only what is read has rooms, and the outside never.
        assert_eq!(rooms.add(&building, Mat4::IDENTITY, Vec4::ONE, &HashMap::new()), [None, None, None]);
        let world = Mat4::from_translation(Vec3::new(100.0, 0.0, 0.0)) * Mat4::from_rotation_y(std::f32::consts::PI);
        assert_eq!(rooms.add(&building, world, Vec4::ONE, &files), [None, Some(0), Some(1)]);
        assert_eq!(rooms.at(Vec3::new(101.0, 2.0, 1.0)), Some(0));
        assert_eq!(rooms.at(Vec3::new(90.0, 2.0, 1.0)), Some(1));
        assert_eq!(rooms.at(Vec3::new(112.0, 2.0, 1.0)), None);
        // The dressing's sky goes before the sector's own.
        assert_eq!((rooms.sky(0), rooms.sky(1)), (Some(7), Some(9)));
        // The zone is the placement's, too, else the file's.
        assert_eq!((rooms.zone(0), rooms.zone(1)), (Some(307), Some(9)));
    }

    #[test]
    fn a_light_goes_where_openings_let_it() {
        let (building, files) = house();
        let mut rooms = Rooms::default();
        rooms.add(&building, Mat4::IDENTITY, Vec4::ONE, &files);
        let numbers = rooms.number(Vec3::new(-1.0, 2.0, 0.0), 100.0);
        assert_eq!((numbers.of(None), numbers.of(Some(0)), numbers.of(Some(1))), ((0, 0), (1, 1), (2, 2)));
        assert_eq!(numbers.skies, [7, 9]);
        let lit = |at: Vec3, far: f32, room| rooms.lit_by(&lamp(at, far), room, &numbers);
        // Too weak to get to an opening; then to the other room; then out of the door as well.
        assert_eq!(lit(Vec3::new(0.0, 2.0, 0.0), 3.0, Some(0)), 0b010);
        assert_eq!(lit(Vec3::new(3.0, 2.0, 0.0), 3.0, Some(0)), 0b110);
        assert_eq!(lit(Vec3::new(0.0, 2.0, 0.0), 8.0, Some(0)), 0b111);
        // From outside, near the wall and at the door.
        assert_eq!(lit(Vec3::new(0.0, 2.0, 7.0), 4.0, None), 0b001);
        assert_eq!(lit(Vec3::new(-7.0, 2.0, 0.0), 4.0, None), 0b011);
        // The far room's lamp gets out only through both.
        assert_eq!(lit(Vec3::new(9.0, 2.0, 0.0), 20.0, Some(1)), 0b111);
        assert_eq!(Rooms::default().lit_by(&lamp(Vec3::ZERO, 1.0), None, &Numbers::default()), EVERY_ROOM);
    }

    #[test]
    fn far_rooms_share_the_last_number() {
        let (building, files) = house();
        let mut rooms = Rooms::default();
        for i in 0..40 {
            rooms.add(&building, Mat4::from_translation(Vec3::X * 100.0 * i as f32), Vec4::ONE, &files);
        }
        let numbers = rooms.number(Vec3::ZERO, 1e6);
        assert_eq!((numbers.of(Some(0)).1, numbers.of(Some(29)).1, numbers.of(Some(79)).1), (1, 30, 31));
        // Past the reach a room has no sky of its own.
        let numbers = rooms.number(Vec3::ZERO, 150.0);
        assert_eq!((numbers.of(Some(2)), numbers.of(Some(8))), ((1, 3), (0, 31)));
        assert_eq!(rooms.skies(Vec3::ZERO, 150.0), [7, 9]);
    }
}
