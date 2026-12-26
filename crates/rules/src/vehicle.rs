//! What the client reads of the vehicles units ride (`spec/rules/vehicles.md`): the seats and kinds of
//! `UnitVehicle.tbl`, where a rider sits and what it plays there, and how fast and by which rules a vehicle moves.

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::locomotion::{self, Motion};
use crate::swim::{Wading, PLAYER_WATER_SPEEDS};
use crate::{column, Error};

/// `UnitVehicle.vehicleTypeEnum` values the client tells apart.
pub mod vehicle_type {
    pub const GROUND: u32 = 0;
    pub const BIKE: u32 = 1;
    pub const AIR: u32 = 2;
    pub const FLYING_BIKE: u32 = 3;
    pub const HOVERBOARD: u32 = 4;
    pub const SHUTTLE: u32 = 5;
    pub const GLIDER: u32 = 6;
    pub const STARSHIP: u32 = 7;
    pub const TANK: u32 = 8;
    pub const CREATURE: u32 = 9;
}

/// `UnitVehicle.flags` bits the client reads (`spec/rules/vehicles.md` §2.4).
const FLAG_NO_JUMP: u32 = 0x100;
const FLAG_DOUBLE_JUMP: u32 = 0x4_0000;
const FLAG_SKIMS_WATER: u32 = 0x8_0000;

/// The seat types of a rider (unit `+0xc4`).
pub const SEAT_PILOT: u32 = 0;
pub const SEAT_PASSENGER: u32 = 1;
pub const SEAT_GUNNER: u32 = 2;

/// `ModelAttachment.tbl` ids a rider hangs from (`FUN_14047bc60`): `PILOT`, `MOUNT_PLAYER`, and the passengers' at
/// `0x140b670d8`.
pub const ATTACH_PILOT: u16 = 19;
pub const ATTACH_MOUNT_PLAYER: u16 = 66;
const ATTACH_PASSENGERS: [u16; 6] = [20, 129, 130, 131, 132, 133];

/// `ModelSequence.tbl` ids of the riders' own (`FUN_14046cdc0`): getting on and off a hoverboard (states 4 and 5) and
/// off any other mount (state 3).
pub const SEQ_BOARD_MOUNT: u16 = 5414;
pub const SEQ_BOARD_DISMOUNT: u16 = 5415;
pub const SEQ_MOUNT_DISMOUNT: u16 = 1611;
/// Coming to a stand on a hoverboard (state 0x28).
pub const SEQ_BOARD_STAND_STOP: u16 = 5419;

/// A rider's postures (`FUN_14047bba0`): the columns of `ModelSequenceBySeatPosture.tbl` as `FUN_1401db470` lays them
/// out, which has the first two the other way round than the table.
const POSTURES: [&str; 7] = [
    "modelSequenceIdMedium", "modelSequenceIdNarrow", "modelSequenceIdWide", "modelSequenceIdBike",
    "modelSequenceIdHoverBoard", "modelSequenceIdGlider", "modelSequenceIdTank",
];
const POSTURE_NARROW: u32 = 1;
const POSTURE_WIDE: u32 = 2;

/// A `UnitVehicle.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitVehicle {
    /// `vehicleTypeEnum` ([`vehicle_type`]).
    pub kind: u32,
    pub flags: u32,
    /// The posture of each pilot's, passenger's and gunner's seat.
    pub seats: [Vec<u32>; 3],
}

impl UnitVehicle {
    /// `FUN_14047be40`.
    pub fn is_hoverboard(&self) -> bool {
        self.kind == vehicle_type::HOVERBOARD
    }

    /// Whether it rides over water as over ground (`FUN_14047bf60`).
    pub fn skims_water(&self) -> bool {
        matches!(self.kind, vehicle_type::HOVERBOARD | vehicle_type::GLIDER | vehicle_type::STARSHIP)
            || self.flags & FLAG_SKIMS_WATER != 0
    }

    /// Whether it can jump, and once more in the air (`FUN_14039e210`).
    pub fn jumps(&self) -> bool {
        self.flags & FLAG_NO_JUMP == 0
    }

    pub fn double_jumps(&self) -> bool {
        self.is_hoverboard() || self.flags & FLAG_DOUBLE_JUMP != 0
    }

    /// Whether its rider is kept in it (`FUN_14047c120`): neither the key nor a cast gets them off.
    pub fn holds_rider(&self) -> bool {
        self.kind == vehicle_type::STARSHIP
    }

    /// The posture of the rider in a seat, 0 for one it has not (`FUN_14047bba0`).
    pub fn posture(&self, seat_type: u32, seat: u32) -> u32 {
        self.seats.get(seat_type as usize).and_then(|s| s.get(seat as usize)).copied().unwrap_or(0)
    }

    /// The attachment point a rider of a vehicle of unit kind 7 (`is_mount`) or another hangs from, `None` for one at the
    /// vehicle's own place (`FUN_14047bc60`). `has_pilot_point`: whether the vehicle's model has [`ATTACH_PILOT`].
    pub fn attachment(&self, is_mount: bool, seat_type: u32, seat: u32, has_pilot_point: bool) -> Option<u16> {
        if self.kind == vehicle_type::GLIDER {
            return None;
        }
        match (seat_type, seat) {
            (SEAT_PILOT, 0) if is_mount || !has_pilot_point => Some(ATTACH_MOUNT_PLAYER),
            (SEAT_PILOT, 0) => Some(ATTACH_PILOT),
            (SEAT_PASSENGER, n) if !is_mount => ATTACH_PASSENGERS.get(n as usize).copied(),
            _ => None,
        }
    }

    /// What a rider of anything but a hoverboard plays, by the vehicle's motion (`FUN_14046cdc0` states 0 to 2,
    /// `FUN_14046ee00`, `FUN_14046f080`): it sits, and rides once the vehicle walks ahead or runs.
    pub fn rider_sequence(&self, posture: u32, motion: Motion) -> u16 {
        let rides = self.kind != vehicle_type::CREATURE && matches!(motion, Motion::Move { gear: 3.., .. });
        let by_posture = |narrow, medium, wide| match posture {
            POSTURE_NARROW if self.kind == vehicle_type::GROUND => narrow,
            POSTURE_WIDE if self.kind == vehicle_type::GROUND => wide,
            _ => medium,
        };
        match self.kind {
            vehicle_type::BIKE | vehicle_type::FLYING_BIKE => 1894,
            vehicle_type::SHUTTLE => 7592,
            vehicle_type::GLIDER => 7715,
            vehicle_type::TANK => 7837,
            vehicle_type::CREATURE => locomotion::SEQ_JUMP_LOOP,
            _ if rides => by_posture(1581, 1582, 1583),
            _ => by_posture(1578, 1579, 1580),
        }
    }

    /// The one-shot such a rider plays as the vehicle sets off (state 1, `FUN_14046ef40`), `None` for a kind that has
    /// but one sequence.
    pub fn rider_start(&self, posture: u32) -> Option<u16> {
        match (self.kind, posture) {
            (vehicle_type::GROUND, POSTURE_NARROW) => Some(1609),
            (vehicle_type::GROUND, POSTURE_WIDE) => Some(1610),
            (vehicle_type::GROUND | vehicle_type::AIR | vehicle_type::HOVERBOARD | vehicle_type::STARSHIP, _) => Some(1608),
            _ => None,
        }
    }
}

/// `UnitVehicle.tbl` by id, and `ModelSequenceBySeatPosture.tbl`.
#[derive(Debug, Clone, Default)]
pub struct Vehicles {
    rows: HashMap<u32, UnitVehicle>,
    postures: HashMap<u16, [u16; 7]>,
}

impl Vehicles {
    pub fn read(vehicles: &Tbl, postures: &Tbl) -> Result<Vehicles, Error> {
        let (id, kind, flags) =
            (column(vehicles, "ID")?, column(vehicles, "vehicleTypeEnum")?, column(vehicles, "flags")?);
        const SEATS: [(&str, [&str; 6], usize); 3] = [
            ("numberPilots", ["pilotPosture00", "pilotPosture01", "", "", "", ""], 2),
            (
                "numberPassengers",
                ["passengerPosture00", "passengerPosture01", "passengerPosture02", "passengerPosture03",
                 "passengerPosture04", "passengerPosture05"],
                6,
            ),
            (
                "numberGunners",
                ["gunnerPosture00", "gunnerPosture01", "gunnerPosture02", "gunnerPosture03", "gunnerPosture04",
                 "gunnerPosture05"],
                6,
            ),
        ];
        let mut seats = Vec::new();
        for (count, names, most) in SEATS {
            let names = names[..most].iter().map(|n| column(vehicles, n)).collect::<Result<Vec<_>, _>>()?;
            seats.push((column(vehicles, count)?, names));
        }
        let rows = (0..vehicles.row_count).map(|r| {
            let seats = [0, 1, 2].map(|i| {
                let (count, columns) = &seats[i];
                columns.iter().take(vehicles.u32(r, *count) as usize).map(|&c| vehicles.u32(r, c)).collect()
            });
            (vehicles.u32(r, id), UnitVehicle { kind: vehicles.u32(r, kind), flags: vehicles.u32(r, flags), seats })
        });
        let sequence = column(postures, "modelSequenceId")?;
        let mut columns = [0; 7];
        for (c, name) in columns.iter_mut().zip(POSTURES) {
            *c = column(postures, name)?;
        }
        let postures = (0..postures.row_count)
            .map(|r| (postures.u32(r, sequence) as u16, columns.map(|c| postures.u32(r, c) as u16)))
            .collect();
        Ok(Vehicles { rows: rows.collect(), postures })
    }

    /// Adds a row (tests, tools).
    pub fn add(&mut self, id: u32, row: UnitVehicle) {
        self.rows.insert(id, row);
    }

    /// Adds what the postures play for `sequence`, medium first (tests, tools).
    pub fn add_postures(&mut self, sequence: u16, by_posture: [u16; 7]) {
        self.postures.insert(sequence, by_posture);
    }

    pub fn get(&self, id: u32) -> Option<&UnitVehicle> {
        self.rows.get(&id)
    }

    /// What a rider in `posture` plays for `sequence` (`FUN_1401db470`), `sequence` itself without one of its own.
    pub fn sequence(&self, sequence: u16, posture: u32) -> u16 {
        let own = self.postures.get(&sequence).and_then(|p| p.get(posture as usize)).copied();
        own.filter(|&id| id != 0).unwrap_or(sequence)
    }
}

/// How the unit the player moves goes: itself on foot, or what it drives (`FUN_1403a25c0`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drive {
    /// Its walk and run on land (m/s) before any property (`FUN_1405b4780`): its `Creature2DisplayInfo` row's.
    pub walk: f32,
    pub run: f32,
    /// The same in the water: `walkWater` and `runWater`.
    pub water: (f32, f32),
    /// What its speeds are multiplied by: its own `MoveSpeedMultiplier` (`UnitProperty2` 100), and for a mount the
    /// pilot's `MountSpeedMultiplier` (191) (`FUN_1405b45e0`).
    pub speed: f32,
    /// Gravity (m/s²): its own `GravityMultiplier` (130) times the player's, when that is another unit.
    pub gravity: f32,
    /// Its `JumpHeight` (129), m.
    pub jump_height: f32,
    /// What its friction on the ground is multiplied by: its `FrictionMax` (110), at most 1, and more in low gravity.
    pub grip: f32,
    /// `SlowFallMultiplier` (180), which divides its drag as it falls.
    pub slow_fall: f32,
    pub jumps: bool,
    pub double_jumps: bool,
    pub skims_water: bool,
    /// What the water it stands or falls in does to it.
    pub wading: Wading,
}

/// The controller's gravity at multipliers of 1 (`DAT_140c44ad0`).
const GRAVITY: f32 = 32.0;

impl Drive {
    /// The player on foot, its properties all 1.
    pub const ON_FOOT: Drive = Drive {
        walk: locomotion::PLAYER_LAND_SPEEDS.0,
        run: locomotion::PLAYER_LAND_SPEEDS.1,
        water: PLAYER_WATER_SPEEDS,
        speed: 1.0,
        gravity: GRAVITY,
        jump_height: 2.5,
        grip: 1.0,
        slow_fall: 1.0,
        jumps: true,
        double_jumps: true,
        skims_water: false,
        wading: Wading::DRY,
    };

    /// `(walk, run)` with the properties `moves` reads of the unit that moves; `player` reads the player's when that
    /// rides it, and `mount` says that it is of unit kind 7.
    pub fn new(
        (walk, run): (f32, f32),
        vehicle: Option<&UnitVehicle>,
        mount: bool,
        moves: impl Fn(u32) -> f32,
        player: Option<&dyn Fn(u32) -> f32>,
    ) -> Drive {
        const MOVE_SPEED: u32 = 100;
        const FRICTION_MAX: u32 = 110;
        const JUMP_HEIGHT: u32 = 129;
        const GRAVITY_MULTIPLIER: u32 = 130;
        const SLOW_FALL: u32 = 180;
        const MOUNT_SPEED: u32 = 191;
        let rider = |id: u32| player.map_or(1.0, |p| p(id));
        let gravity = moves(GRAVITY_MULTIPLIER) * rider(GRAVITY_MULTIPLIER);
        // No gravity at all would make every jump endless. The client divides by it as it is.
        let gravity = gravity.max(0.01);
        Drive {
            walk,
            run,
            water: PLAYER_WATER_SPEEDS,
            speed: (moves(MOVE_SPEED) * if mount { rider(MOUNT_SPEED) } else { 1.0 }).max(0.0),
            gravity: GRAVITY * gravity,
            jump_height: moves(JUMP_HEIGHT),
            grip: moves(FRICTION_MAX).min(1.0) / gravity,
            slow_fall: moves(SLOW_FALL).max(1e-3),
            jumps: vehicle.is_none_or(UnitVehicle::jumps),
            double_jumps: vehicle.is_none_or(UnitVehicle::double_jumps),
            skims_water: vehicle.is_some_and(UnitVehicle::skims_water),
            wading: Wading::DRY,
        }
    }

    /// Gravity as it has it where it is, the water bearing some of its weight.
    pub fn weight(&self) -> f32 {
        self.gravity * self.wading.weight
    }

    /// [`land_speed`](Self::land_speed) in the water.
    pub fn water_speed(&self, backward: bool, walking: bool) -> f32 {
        Drive { walk: self.water.0, run: self.water.1, ..*self }.land_speed(backward, walking)
    }

    /// Its speed over land (m/s) going backwards or not, walking or running.
    pub fn land_speed(&self, backward: bool, walking: bool) -> f32 {
        let gears = locomotion::gear_speeds(self.walk, self.run);
        let gear = match (backward, walking) {
            (true, true) => 1,
            (true, false) => 0,
            (false, true) => 3,
            (false, false) => 4,
        };
        gears[gear] * self.speed
    }
}

/// How soon after the last 0x01AF another may go out, ms (`FUN_14039e400`).
pub const DISEMBARK_WAIT_MS: u32 = 3000;

/// Whether a 0x01AF may go out at `now`, the last one having gone (or, `DISEMBARK_WAIT_MS` earlier, the player having
/// got on or off) at `last`, both ms of one clock.
pub fn may_disembark(now: u32, last: u32) -> bool {
    let since = now.wrapping_sub(last) as i32;
    since < 1 || since >= DISEMBARK_WAIT_MS as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `UnitVehicle` 411, the tutorial's hoverboard.
    fn hoverboard() -> UnitVehicle {
        UnitVehicle { kind: 4, flags: 0x80c40, seats: [vec![4], vec![], vec![]] }
    }

    #[test]
    fn a_hoverboard_skims_water_and_jumps_twice() {
        let board = hoverboard();
        assert!(board.skims_water() && board.jumps() && board.double_jumps() && !board.holds_rider());
        // `UnitVehicle` 317, a rocket bike: no jump.
        let bike = UnitVehicle { kind: 1, flags: 0x2900, seats: [vec![3], vec![], vec![]] };
        assert!(!bike.jumps() && !bike.double_jumps() && !bike.skims_water());
        // `UnitVehicle` 1, a mount that jumps twice by its flag.
        assert!(UnitVehicle { kind: 0, flags: 0x40440, ..Default::default() }.double_jumps());
    }

    #[test]
    fn riders_hang_where_their_seat_is() {
        let board = hoverboard();
        assert_eq!(board.posture(SEAT_PILOT, 0), 4);
        assert_eq!(board.posture(SEAT_PASSENGER, 0), 0);
        assert_eq!(board.attachment(true, SEAT_PILOT, 0, true), Some(ATTACH_MOUNT_PLAYER));
        assert_eq!(board.attachment(false, SEAT_PILOT, 0, true), Some(ATTACH_PILOT));
        assert_eq!(board.attachment(false, SEAT_PILOT, 0, false), Some(ATTACH_MOUNT_PLAYER));
        assert_eq!(board.attachment(false, SEAT_PASSENGER, 1, true), Some(129));
        assert_eq!(board.attachment(false, SEAT_GUNNER, 0, true), None);
        let glider = UnitVehicle { kind: 6, ..Default::default() };
        assert_eq!(glider.attachment(true, SEAT_PILOT, 0, true), None);
    }

    #[test]
    fn riders_play_their_postures_sequences() {
        let mut v = Vehicles::default();
        v.add_postures(150, [0, 0, 0, 0, 5401, 0, 0]);
        v.add_postures(156, [1572, 1572, 1572, 1894, 5400, 7708, 7837]);
        assert_eq!((v.sequence(150, 4), v.sequence(150, 0), v.sequence(152, 4)), (5401, 150, 152));
        assert_eq!(v.sequence(156, 7), 156);
        let run = Motion::Move { gear: 4, strafe: None };
        let back = Motion::Move { gear: 0, strafe: None };
        let mount = UnitVehicle::default();
        assert_eq!([Motion::Idle, run, back].map(|m| mount.rider_sequence(0, m)), [1579, 1582, 1579]);
        assert_eq!([1, 2].map(|p| mount.rider_sequence(p, run)), [1581, 1583]);
        let bike = UnitVehicle { kind: 1, ..Default::default() };
        assert_eq!((bike.rider_sequence(3, run), bike.rider_start(3)), (1894, None));
    }

    /// The tutorial's ride as the real client sent it: the board's 12.8 m/s times the rider's `prop[191]`, 1.5 at first
    /// and 3 and more after rings, under the player's gravity of 0.8.
    #[test]
    fn a_mount_takes_its_riders_speed_and_gravity() {
        let mount = |id: u32| if id == 129 { 2.5 } else { 1.0 };
        let rider = |id: u32| match id {
            100 => 1.5,
            130 => 0.8,
            191 => 4.5,
            _ => 1.0,
        };
        let d = Drive::new((3.0, 12.8), Some(&hoverboard()), true, mount, Some(&rider));
        assert!((d.land_speed(false, false) - 57.6).abs() < 1e-3);
        assert!((d.land_speed(true, false) - 28.8).abs() < 1e-3);
        assert!((d.gravity - 25.6).abs() < 1e-4 && (d.grip - 1.25).abs() < 1e-5);
        assert!(d.skims_water);
        // A vehicle that is no mount goes by its own speed alone.
        let d = Drive::new((3.0, 12.8), Some(&hoverboard()), false, mount, Some(&rider));
        assert!((d.land_speed(false, false) - 12.8).abs() < 1e-4);
        let on_foot = Drive::new(locomotion::PLAYER_LAND_SPEEDS, None, false, mount, None);
        assert_eq!(on_foot, Drive::ON_FOOT);
    }

    #[test]
    fn getting_off_is_asked_for_once_in_three_seconds() {
        assert!(!may_disembark(5000, 2001));
        assert!(may_disembark(5000, 2000));
        assert!(may_disembark(5000, 5000));
    }
}
