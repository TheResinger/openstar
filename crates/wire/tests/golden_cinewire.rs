//! Bit-level wire tests for the tutorial cinematic messages (`0x0210..0x0232`, `0x071D..0x0721`) and `0x0179`
//! `TutorialPopup` derived from `WildStar64.exe` (`spec/protocol/`).

use openstar_wire::envelope::world_selector;
use openstar_wire::{
    AnyMessage, BitReader, BitWriter, CinematicActor, CinematicActorAngle, CinematicActorAttach, CinematicActorDestroy,
    CinematicActorDetach, CinematicActorMode, CinematicActorSpline, CinematicActorVisibility, CinematicCameraSpline,
    CinematicCameraSplineReport, CinematicCameraUnitReport, CinematicCameraVectorReport, CinematicFullScreenEffect,
    CinematicFullScreenEffectEnd, CinematicGameCameraAngles, CinematicHold, CinematicStoryPanelHide,
    CinematicVisualEffect, CinematicVisualEffectEnd, CinematicWhiteOutFinished, Message, TutorialPopup, Wire,
};

fn encode_bits<M: Wire>(m: &M) -> Vec<u8> {
    let mut w = BitWriter::new();
    m.encode(&mut w).expect("encode");
    w.into_bytes()
}

fn roundtrip_msg<M: Message + Wire + PartialEq + std::fmt::Debug>(m: &M, expected_op: u16) -> Vec<u8> {
    assert_eq!(M::OPCODE, expected_op);
    let bytes = encode_bits(m);
    let back = M::decode(&mut BitReader::new(&bytes)).expect("decode");
    assert_eq!(&back, m);
    let any = AnyMessage::decode(expected_op, &bytes).expect("AnyMessage::decode");
    assert_eq!(any.opcode(), expected_op);
    bytes
}

#[test]
fn tutorial_popup_0179_wire_layout() {
    // The generated field name is historical. The Camera callout is Tutorial.ID 399 (TutorialPage.ID 466).
    let m = TutorialPopup { tutorial_page_id: 399 };
    let bytes = roundtrip_msg(&m, 0x0179);
    assert_eq!(bytes, 399u32.to_le_bytes());
}

#[test]
fn cinematic_actor_camera_spline_and_effects_wire_layouts() {
    // 0x0222 CinematicHold: u32 fade_type, u16 fade_out_ms, u16 hold_ms, u16 fade_in_ms (80 bits = 10 bytes)
    let hold = CinematicHold { fade_type: 2, fade_out_ms: 250, hold_ms: 300, fade_in_ms: 500 };
    let hb = roundtrip_msg(&hold, 0x0222);
    assert_eq!(hb.len(), 10);

    // 0x0215 CinematicCameraSpline: u32 delay_ms, u32 spline2_id, u32 mode, f32 speed_scale, 2x 1-bit flags (130 bits = 17 bytes)
    let cs = CinematicCameraSpline {
        delay_ms: 100,
        spline2_id: 9801,
        spline_mode: 0,
        speed_scale: 1.25,
        subject_track: false,
        use_spline_orientation: true,
    };
    let csb = roundtrip_msg(&cs, 0x0215);
    assert_eq!(csb.len(), 17);
    assert_eq!(csb[16] & 0b11, 0b10, "subject_track=0 bit0, use_spline_orientation=1 bit1");

    // 0x0228 CinematicActor: u32, u16, i16, u32, u32, u32, 3x f32, u64, u32 (352 bits = 44 bytes)
    let act = CinematicActor {
        delay_ms: 0,
        actor_flags: 0x09,
        height_offset: -12,
        actor_unit_id: 0x4000_0001,
        creature2_id: 73491,
        actor_mode: 3,
        x: 29.129,
        y: -853.872,
        z: -560.188,
        world_prop_guid: 0,
        world_prop_id: 0,
    };
    let ab = roundtrip_msg(&act, 0x0228);
    assert_eq!(ab.len(), 44);
    assert_eq!(i16::from_le_bytes([ab[6], ab[7]]), -12);

    // 0x0220 CinematicActorVisibility: u32, u32, 1b hide, 1b players_only (66 bits = 9 bytes)
    let vis = CinematicActorVisibility { delay_ms: 0, unit_id: 0, hide: true, players_only: true };
    let vb = roundtrip_msg(&vis, 0x0220);
    assert_eq!(vb.len(), 9);
    assert_eq!(vb[8] & 0b11, 0b11);

    // 0x021C CinematicVisualEffect: u32, u32, u17, u32, 3x f32, 1b (210 bits = 27 bytes)
    let vfx = CinematicVisualEffect {
        delay_ms: 500,
        instance_id: 1,
        visual_effect_id: 28132,
        unit_id: 0x4000_0001,
        x: 0.0,
        y: 0.0,
        z: 0.0,
        remove_on_camera_end: true,
    };
    let vfxb = roundtrip_msg(&vfx, 0x021C);
    assert_eq!(vfxb.len(), 27);

    // 0x0225, 0x021D, 0x0211, 0x021E, 0x022F, 0x0230, 0x0231, 0x021A, 0x0223, 0x0221, 0x0229
    assert_eq!(roundtrip_msg(&CinematicVisualEffectEnd { delay_ms: 4500, instance_id: 1 }, 0x0225).len(), 8);
    assert_eq!(roundtrip_msg(&CinematicActorDestroy { delay_ms: 9000, actor_unit_id: 0x4000_0001 }, 0x021D).len(), 8);
    assert_eq!(
        roundtrip_msg(
            &CinematicActorAttach { delay_ms: 0, actor_unit_id: 0x4000_0001, parent_unit_id: 0x4000_0002, attachment_id: 4 },
            0x0211
        )
        .len(),
        16
    );
    assert_eq!(roundtrip_msg(&CinematicActorDetach { delay_ms: 8000, actor_unit_id: 0x4000_0001 }, 0x021E).len(), 8);
    assert_eq!(
        roundtrip_msg(
            &CinematicActorSpline {
                delay_ms: 0,
                unit_id: 0x4000_0001,
                spline2_id: 12345,
                speed: -1.0,
                spline_mode: 0,
                align_to_tangent: true,
                state_default_flag: true,
            },
            0x022F
        )
        .len(),
        21
    );
    assert_eq!(roundtrip_msg(&CinematicActorAngle { delay_ms: 0, unit_id: 0x4000_0001, yaw_rad: -1.25 }, 0x0230).len(), 12);
    assert_eq!(roundtrip_msg(&CinematicActorMode { delay_ms: 0, unit_id: 0x4000_0001, unit_mode: 2 }, 0x0231).len(), 12);
    assert_eq!(roundtrip_msg(&CinematicFullScreenEffect { full_screen_effect_id: 10, delay_ms: 200 }, 0x021A), [10, 0, 0, 0, 200, 0, 0, 0]);
    assert_eq!(roundtrip_msg(&CinematicFullScreenEffectEnd { full_screen_effect_id: 10, delay_ms: 5200 }, 0x0223).len(), 8);
    assert_eq!(roundtrip_msg(&CinematicGameCameraAngles { delay_ms: 9000, yaw_rad: 0.5, pitch_rad: -0.2 }, 0x0221).len(), 12);
    assert_eq!(roundtrip_msg(&CinematicStoryPanelHide { delay_ms: 0 }, 0x0229).len(), 4);
}

#[test]
fn cinematic_c2s_reports_use_selector_3() {
    for op in [0x071Du16, 0x071E, 0x071F, 0x0720, 0x0721] {
        assert_eq!(world_selector(op), 3, "opcode 0x{op:04X}");
    }
    assert_eq!(
        roundtrip_msg(
            &CinematicCameraVectorReport { x: 1.0, y: 2.0, z: 3.0, velocity_x: 4.0, velocity_y: 5.0, velocity_z: 6.0 },
            0x071D
        )
        .len(),
        24
    );
    assert_eq!(
        roundtrip_msg(&CinematicCameraSplineReport { spline2_id: 9801, spline_mode: 0, effective_speed: 14.5 }, 0x071E).len(),
        12
    );
    assert_eq!(roundtrip_msg(&CinematicCameraUnitReport { unit_id: 0x4000_0001 }, 0x071F).len(), 4);
    assert!(roundtrip_msg(&CinematicWhiteOutFinished {}, 0x0721).is_empty());
}
