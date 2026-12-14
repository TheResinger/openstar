//! Hand-written tests: bit-exact vectors for the primitives (worked out by hand from `_MACHINERY.md` section 2),
//! frames, envelopes, the router and unknown-field preservation. Per-message round trips are generated
//! (`generated/tests.rs`).

use crate::bits::{BitReader, BitWriter};
use crate::cipher::{self, FrameCipher, SessionKey, STARTUP_SEED};
use crate::envelope::{self as env, C2sPath, S2cPath};
use crate::error::{DecodeError, EncodeError};
use crate::frame::{self, decode_payload, encode_frame, parse_frame};
use crate::route::{self, ConnState};
use crate::*;

fn bytes(f: impl FnOnce(&mut BitWriter)) -> Vec<u8> {
    let mut w = BitWriter::new();
    f(&mut w);
    w.into_bytes()
}

// ---- primitives

#[test]
fn bits_are_lsb_first_and_continuous() {
    // 3 bits 0b101 then 5 bits 0b11001: byte = 11001_101
    assert_eq!(bytes(|w| { w.put(0b101, 3); w.put(0b11001, 5); }), [0xCD]);
    // 1 bit, then a u32 straddling 5 bytes: (0x12345678 << 1) | 1 = 0x2468ACF1, bit 32 = 0
    assert_eq!(bytes(|w| { w.put(1, 1); w.write_u32(0x1234_5678); }), [0xF1, 0xAC, 0x68, 0x24, 0x00]);
    // 64-bit little endian
    assert_eq!(bytes(|w| w.write_u64(0x0102_0304_0506_0708)), [8, 7, 6, 5, 4, 3, 2, 1]);
    // 16-bit, 3 bits, 14 bits: 0xBEEF | 0b110 << 16 | 0x2AAA << 19
    let v: u64 = 0xBEEF | (0b110 << 16) | (0x2AAA << 19);
    assert_eq!(bytes(|w| { w.write_u16(0xBEEF); w.put(0b110, 3); w.put(0x2AAA, 14); }),
               v.to_le_bytes()[..5].to_vec());
    // pad bits of the last byte are zero
    assert_eq!(bytes(|w| w.put(1, 1)), [0x01]);
}

#[test]
fn reader_matches_vectors() {
    let mut r = BitReader::new(&[0xF1, 0xAC, 0x68, 0x24, 0x00]);
    assert_eq!(r.read_bits(1).unwrap(), 1);
    assert_eq!(r.read_u32().unwrap(), 0x1234_5678);
    assert_eq!(r.remaining_bits(), 7);
    assert!(r.finish().is_ok());
    assert_eq!(r.read_bits(8), Err(DecodeError::UnexpectedEnd { bit: 33, needed: 1 }));
    // signed: 16-bit 0xFFFE is -2
    let mut r = BitReader::new(&[0xFE, 0xFF]);
    assert_eq!(r.read_int(16).unwrap(), -2);
}

#[test]
fn checked_writes_refuse_wide_values() {
    let mut w = BitWriter::new();
    assert!(matches!(w.write_uint(8, 3, "x"), Err(EncodeError::ValueOutOfRange { bits: 3, .. })));
    assert!(w.write_uint(7, 3, "x").is_ok());
    assert!(w.write_int(-32768, 16, "s").is_ok());
    assert!(w.write_int(32768, 16, "s").is_err());
    assert!(matches!(w.write_count(16, 4, "c"), Err(EncodeError::CountOutOfRange { .. })));
    assert_eq!(bytes(|w| w.write_int(-2, 16, "s").unwrap()), [0xFE, 0xFF]);
}

#[test]
fn wstring_short_form() {
    // long=0, len=2 in 7 bits -> first byte 0b0000010_0 = 0x04; then 'H','i' as 16-bit units
    let b = bytes(|w| w.write_wstring(&"Hi".into(), "s").unwrap());
    assert_eq!(b, [0x04, 0x48, 0x00, 0x69, 0x00]);
    assert_eq!(BitReader::new(&b).read_wstring("s").unwrap().to_string_lossy(), "Hi");
    // empty string is one byte of zeros
    assert_eq!(bytes(|w| w.write_wstring(&WString::default(), "s").unwrap()), [0x00]);
}

#[test]
fn wstring_long_form_at_0x80() {
    // 0x7F units still short: 1 + 7 bits
    let s = WString(vec![0x41; 0x7F]);
    let b = bytes(|w| w.write_wstring(&s, "s").unwrap());
    assert_eq!(&b[..1], [0x7F << 1]);
    assert_eq!(b.len(), 1 + 0x7F * 2);
    // 0x80 units: long=1, 15-bit length 0x80 -> 16 bits 1 | 0x80 << 1 = 0x0101
    let s = WString(vec![0x41; 0x80]);
    let b = bytes(|w| w.write_wstring(&s, "s").unwrap());
    assert_eq!(&b[..4], [0x01, 0x01, 0x41, 0x00]);
    assert_eq!(b.len(), 2 + 0x80 * 2);
    assert_eq!(BitReader::new(&b).read_wstring("s").unwrap(), s);
    let too_long = WString(vec![0; 0x8000]);
    assert!(BitWriter::new().write_wstring(&too_long, "s").is_err());
}

#[test]
fn wstring_unaligned() {
    // bit0 = 1, long = 0 (bit1), len 1 (bits 2..8), 'A' at bits 9..24: 5 | 0x41 << 9 = 0x8205
    let b = bytes(|w| { w.put(1, 1); w.write_wstring(&"A".into(), "s").unwrap(); });
    assert_eq!(b, [0x05, 0x82, 0x00, 0x00]);
    let mut r = BitReader::new(&b);
    assert_eq!(r.read_bits(1).unwrap(), 1);
    assert_eq!(r.read_wstring("s").unwrap().to_string_lossy(), "A");
}

#[test]
fn wstring_length_bounded_by_input() {
    // long form claiming 0x7FFF units with 2 bytes of data
    let mut r = BitReader::new(&[0xFF, 0xFF, 0x00, 0x00]);
    assert!(matches!(r.read_wstring("s"), Err(DecodeError::CountTooLarge { count: 0x7FFF, .. })));
}

#[test]
fn fixed_wstring_counts_the_terminator() {
    let s = FixedWString::from_str_terminated("ab");
    let b = bytes(|w| w.write_wstring_fixed(&s, "a").unwrap());
    assert_eq!(b, [0x03, 0x00, 0x61, 0x00, 0x62, 0x00, 0x00, 0x00]);
    let d = BitReader::new(&b).read_wstring_fixed("a").unwrap();
    assert_eq!(d.text(), "ab");
    assert_eq!(d, s);
}

#[test]
fn raw_bytes_follow_the_bit_cursor_and_aligned_copy_pads() {
    // unaligned: 1 bit then 0xFF 0x00 -> 0xFF << 1 | 1
    assert_eq!(bytes(|w| { w.put(1, 1); w.write_bytes(&[0xFF, 0x00]); }), [0xFF, 0x01, 0x00]);
    // aligned copy: 5 bits then align then 0xAA
    assert_eq!(bytes(|w| { w.put(0x1F, 5); w.write_bytes_aligned(&[0xAA]); }), [0x1F, 0xAA]);
}

#[test]
fn counts_bounded_by_remaining_input() {
    // CharacterList claiming 0xFFFFFFFF characters in a short payload
    let mut b = vec![0u8; 8];
    b.extend_from_slice(&u32::MAX.to_le_bytes());
    b.extend_from_slice(&[0; 16]);
    assert!(matches!(decode_payload::<CharacterList>(&b),
                     Err(DecodeError::CountTooLarge { field: "CharacterList.character_count", .. })));
}

// ---- frames

#[test]
fn frame_vector() {
    let m = SelectRealm { realm_id: 0x0102_0304 };
    assert_eq!(encode_frame(&m).unwrap(), [0x0A, 0, 0, 0, 0xDF, 0x07, 0x04, 0x03, 0x02, 0x01]);
    // empty message: header only
    assert_eq!(encode_frame(&QueueFinished {}).unwrap(), [6, 0, 0, 0, 0x15, 0x07]);
}

#[test]
fn frame_parsing_is_incremental_and_bounded() {
    let f = encode_frame(&SelectRealm { realm_id: 7 }).unwrap();
    assert_eq!(parse_frame(&f[..3]).unwrap(), None);
    assert_eq!(parse_frame(&f[..9]).unwrap(), None);
    let mut two = f.clone();
    two.extend_from_slice(&f);
    let first = parse_frame(&two).unwrap().unwrap();
    assert_eq!((first.opcode, first.len, first.payload), (0x07DF, 10, &f[6..]));
    assert!(matches!(parse_frame(&[5, 0, 0, 0, 0, 0]), Err(DecodeError::BadFrameSize { size: 5 })));
    assert!(matches!(parse_frame(&0x1FFFFu32.to_le_bytes()), Err(DecodeError::BadFrameSize { .. })));
}

#[test]
fn trailing_bytes_are_rejected_pad_bits_are_not() {
    // EnterWorldHandoff: 5 bits; pad bits ignored, a whole extra byte refused
    assert_eq!(decode_payload::<EnterWorldHandoff>(&[0xE3]).unwrap().reason_code, 3);
    assert!(matches!(decode_payload::<EnterWorldHandoff>(&[0x03, 0x00]), Err(DecodeError::TrailingData { .. })));
}

#[test]
fn oversize_frame_refused() {
    let m = LoginBlob { unknown_0: 0, data: vec![0; frame::MAX_FRAME_LEN] };
    assert!(matches!(encode_frame(&m), Err(EncodeError::FrameTooLarge { .. })));
}

#[test]
fn shared_count_lists_must_match() {
    let mut c = CharacterEntry::default();
    c.custom_labels = vec![1, 2];
    c.custom_values = vec![1];
    assert!(matches!(c.encode(&mut BitWriter::new()), Err(EncodeError::CountMismatch { .. })));
    c.custom_values = vec![3, 4];
    assert!(c.encode(&mut BitWriter::new()).is_ok());
    c.custom_labels = vec![0; 16];
    c.custom_values = vec![0; 16];
    assert!(matches!(c.encode(&mut BitWriter::new()), Err(EncodeError::CountOutOfRange { bits: 4, .. })));
}

// ---- envelopes

#[test]
fn encrypted_envelope_vector() {
    let inner = InnerFrame::from_message(&SelectRealm { realm_id: 0x0102_0304 }).unwrap();
    let env = EncryptedEnvelope { frame: inner.clone() };
    let mut want = vec![0x10, 0, 0, 0, 0x44, 0x02];
    want.extend_from_slice(&inner.0);
    assert_eq!(encode_frame(&env).unwrap(), want);
    let back: EncryptedEnvelope = decode_payload(&want[6..]).unwrap();
    let f = back.frame.frame().unwrap();
    assert_eq!(decode_payload::<SelectRealm>(f.payload).unwrap().realm_id, 0x0102_0304);
}

#[test]
fn world_envelope_aligns_after_five_bits() {
    let inner = InnerFrame::from_message(&TargetUnitChanged { target_unit_id: 0xAABB_CCDD }).unwrap();
    let env = WorldEnvelope { unknown_0: 5, frame: inner.clone() };
    let mut want = vec![0x11, 0, 0, 0, 0x8C, 0x03, 0x05];
    want.extend_from_slice(&inner.0);
    assert_eq!(encode_frame(&env).unwrap(), want);
    // pad bits after the 5-bit value are ignored on read
    let mut odd = want[6..].to_vec();
    odd[0] |= 0xE0;
    assert_eq!(decode_payload::<WorldEnvelope>(&odd).unwrap(), env);
    // and the nesting 0x0244{0x038C{inner}} the world sender uses
    let outer = EncryptedEnvelope { frame: InnerFrame::from_message(&env).unwrap() };
    let f = encode_frame(&outer).unwrap();
    let o: EncryptedEnvelope = decode_payload(&f[6..]).unwrap();
    let w: WorldEnvelope = decode_payload(o.frame.frame().unwrap().payload).unwrap();
    assert_eq!(w.frame, inner);
}

#[test]
fn inbound_world_envelope_and_zero_size() {
    let inner = InnerFrame::from_message(&UnitIndexedValue { unit_id: 9, index: 6, value: 1 }).unwrap();
    let f = encode_frame(&InboundWorldEnvelope { frame: inner.clone() }).unwrap();
    let back: InboundWorldEnvelope = decode_payload(&f[6..]).unwrap();
    assert_eq!(back.frame, inner);
    match AnyMessage::decode(0x08F4, back.frame.frame().unwrap().payload).unwrap() {
        AnyMessage::UnitIndexedValue(u) => assert_eq!((u.unit_id, u.index, u.value), (9, 6, 1)),
        other => panic!("{other:?}"),
    }
    // size word 0 (the reader's null branch) is not a usable envelope
    assert!(matches!(decode_payload::<InboundWorldEnvelope>(&[0, 0, 0, 0]), Err(DecodeError::BadFrameSize { size: 0 })));
    // size word larger than the data
    assert!(decode_payload::<InboundWorldEnvelope>(&[0x20, 0, 0, 0, 1, 2]).is_err());
}

#[test]
fn malformed_inner_frame_refused_on_encode() {
    let env = EncryptedEnvelope { frame: InnerFrame(vec![9, 0, 0, 0, 1, 2]) };
    assert!(matches!(encode_frame(&env), Err(EncodeError::BadInnerFrame { .. })));
}

// ---- cipher (protocol/_CIPHER.md)
//
// Working, by hand from the spec's description (all arithmetic mod 2^64, A = 0x718da9074f2deb91, M = 0xaa7f8ea9):
//
// Startup seed: A + 0x5b88d61139619662          = 0xcd167f18888f81f3
//               * M                              = 0x36348e6e965e936b
//               + 0x3eaa                         = 0x36348e6e965ed215
//               * A                              = 0xcc347dbe9f3f44e5
//               + 0x064f77f4ab4e81a0             = 0xd283f5b34a8dc685  (the value _CIPHER.md states)
//
// Schedule of the startup seed S: t = A, iv = A; per i: t = (t + S) * M, table[i] = t, iv = (iv + t) * M.
//   A + S = 0x44119eba99bbb216, table[0] = that * M = 0x5e5632d58e9ac486, iv after i=0 = 0x5f39f3525c92012f;
//   continuing: table[4] = 0xbb4864fac37046aa, table[8] = 0x96f2844490ad2d4e, table[9] = 0x7068e86380d7004b,
//   table[12] = 0x75a929e1a3220872, final iv = 0x7d546d1d1994c849.
//
// Start index j = (len * 0xaa7f8eaa) & 15; 0xaa7f8eaa & 15 = 10, so j = (len * 10) & 15:
//   len 2 -> 4, len 6 -> 12, len 12 -> 8.
//
// Vector 1, 2 bytes [df 07]: no whole word; keystream = table[4] ^ iv = 0xc61c09e7dae48ee3, bytes e3 8e;
//   df ^ e3 = 3c, 07 ^ 8e = 89.
// Vector 2, 12 bytes 01..0c: word x = 0x0807060504030201, y = x ^ table[8] ^ iv = 0xe3a1ef5c8d3ae706
//   (LE 06 e7 3a 8d 5c ef a1 e3); feedback = y, j = 9; tail keystream = table[9] ^ y = 0x93c9073f0dede74d
//   (LE 4d e7 ed 0d): 09^4d=44, 0a^e7=ed, 0b^ed=e6, 0c^0d=01.
// Vector 3, SelectRealm{realm_id 0x01020304} frame 0a000000 df07 04030201: 6 bytes from byte 4, j = 12, keystream
//   table[12] ^ iv = 0x08fd44fcbab6c03b (LE 3b c0 b6 ba fc 44) -> e4 c7 b2 b9 fe 45.
// Session seed of GUID bytes 00..0f: h = A; h = (h + b) * M for b = 0..15 -> 0xbb97dff83206cdc9;
//   (h + S) * M = 0x21b2a581070b2b7e. The same arithmetic was also checked with a throwaway script (not kept).

#[test]
fn startup_seed_and_schedule() {
    assert_eq!(STARTUP_SEED, 0xd283_f5b3_4a8d_c685);
    let c = FrameCipher::startup();
    assert_eq!(c.seed(), STARTUP_SEED);
    let t = c.table();
    assert_eq!(cipher::KEY_A.wrapping_add(STARTUP_SEED), 0x4411_9eba_99bb_b216);
    assert_eq!(t[0], 0x5e56_32d5_8e9a_c486);
    assert_eq!(t[4], 0xbb48_64fa_c370_46aa);
    assert_eq!(t[8], 0x96f2_8444_90ad_2d4e);
    assert_eq!(t[9], 0x7068_e863_80d7_004b);
    assert_eq!(t[12], 0x75a9_29e1_a322_0872);
    assert_eq!(c.iv(), 0x7d54_6d1d_1994_c849);
    assert_eq!(FrameCipher::new(0), Err(cipher::ZeroSeed), "the factory rejects seed 0");
}

#[test]
fn cipher_vectors() {
    let c = FrameCipher::startup();
    let mut d = [0xDF, 0x07];
    c.encrypt(&mut d);
    assert_eq!(d, [0x3C, 0x89]);
    c.decrypt(&mut d);
    assert_eq!(d, [0xDF, 0x07]);

    let plain: Vec<u8> = (1..=12).collect();
    let mut d = plain.clone();
    c.encrypt(&mut d);
    assert_eq!(d, [0x06, 0xE7, 0x3A, 0x8D, 0x5C, 0xEF, 0xA1, 0xE3, 0x44, 0xED, 0xE6, 0x01]);
    c.decrypt(&mut d);
    assert_eq!(d, plain);

    let mut f = encode_frame(&SelectRealm { realm_id: 0x0102_0304 }).unwrap();
    cipher::seal_frame(&c, &mut f);
    assert_eq!(f, [0x0A, 0, 0, 0, 0xE4, 0xC7, 0xB2, 0xB9, 0xFE, 0x45], "size word clear, the rest encrypted");
}

#[test]
fn session_key_derivation() {
    let bytes: [u8; 16] = core::array::from_fn(|i| i as u8);
    let guid = Guid16 { data1: 0x0302_0100, data2: 0x0504, data3: 0x0706, data4: [8, 9, 10, 11, 12, 13, 14, 15] };
    let key = SessionKey::from_guid(&guid);
    assert_eq!(key.0, bytes, "memory order: Data1..Data3 little-endian, Data4 raw");
    assert_eq!(key.seed(), 0x21b2_a581_070b_2b7e);
    // 0x058F carries the same bytes split around the realm token, which is not part of the key
    let auth = SessionAuth {
        session_d0: 0x0302_0100,
        realm_token: 0xDEAD_BEEF,
        session_d1_lo: 0x0504,
        session_d1_hi: 0x0706,
        session_tail: [8, 9, 10, 11, 12, 13, 14, 15],
        constant_3: 3,
        ..Default::default()
    };
    assert_eq!(SessionKey::from_session_auth(&auth), key);
    assert_ne!(FrameCipher::session(&key).unwrap(), FrameCipher::startup());
}

#[test]
fn cipher_round_trips_every_length() {
    let mut g = 0x1234_5678_9abc_def0u64;
    for seed in [STARTUP_SEED, 1, u64::MAX, SessionKey([0xA5; 16]).seed()] {
        let c = FrameCipher::new(seed).unwrap();
        for len in 0..80 {
            let plain: Vec<u8> = (0..len)
                .map(|_| {
                    g ^= g << 13;
                    g ^= g >> 7;
                    g ^= g << 17;
                    g as u8
                })
                .collect();
            let mut d = plain.clone();
            c.encrypt(&mut d);
            if len >= 2 {
                assert_ne!(d, plain, "seed {seed:#x} len {len}");
            }
            c.decrypt(&mut d);
            assert_eq!(d, plain, "seed {seed:#x} len {len}");
        }
    }
}

#[test]
fn cipher_resets_at_every_frame_boundary() {
    let c = FrameCipher::startup();
    let plain: Vec<u8> = (0..24).collect();
    // the same frame twice encrypts identically: feedback restarts at the IV, nothing carries over
    let (mut a, mut b) = (plain.clone(), plain.clone());
    c.encrypt(&mut a);
    c.encrypt(&mut b);
    assert_eq!(a, b);
    // frames can be opened in any order and by either direction's use of the one object
    let mut second = plain[..10].to_vec();
    c.encrypt(&mut second);
    c.decrypt(&mut a);
    assert_eq!(a, plain);
    c.decrypt(&mut second);
    assert_eq!(second, plain[..10]);
    // two frames are not one stream: encrypting 24 bytes as one frame differs from 16 + 8 as two
    let mut joined = plain.clone();
    c.encrypt(&mut joined);
    let (mut p1, mut p2) = (plain[..16].to_vec(), plain[16..].to_vec());
    c.encrypt(&mut p1);
    c.encrypt(&mut p2);
    assert_ne!(joined, [p1.clone(), p2.clone()].concat());
    // the second frame starts again from the IV with its own start index (len 8 -> j = 80 & 15 = 0)
    let want = u64::from_le_bytes(plain[16..24].try_into().unwrap()) ^ c.table()[0] ^ c.iv();
    assert_eq!(p2, want.to_le_bytes());
    // within a frame the feedback is the ciphertext word (CBC-like): flipping one ciphertext bit of word 0 garbles
    // only word 0 (one bit) and word 1 on decrypt
    let mut t = joined.clone();
    t[0] ^= 1;
    c.decrypt(&mut t);
    assert_eq!(t[0], plain[0] ^ 1);
    assert_eq!(t[1..8], plain[1..8]);
    assert_ne!(t[8..16], plain[8..16]);
    assert_eq!(t[16..], plain[16..]);
}

// ---- complete on-wire sequences (_CIPHER.md "Frame boundaries")

#[test]
fn c2s_pregame_sequence() {
    let c = FrameCipher::startup();
    let wire = env::seal_c2s(&c, ConnState::RealmSelect, &SelectRealm { realm_id: 0x0102_0304 }).unwrap();
    // outer 0x0244 header clear, inner size word clear, inner id + payload encrypted (vector 3 above)
    assert_eq!(wire, [0x10, 0, 0, 0, 0x44, 0x02, 0x0A, 0, 0, 0, 0xE4, 0xC7, 0xB2, 0xB9, 0xFE, 0x45]);
    let mut buf = wire.clone();
    buf.extend_from_slice(&[0x99; 3]); // the start of the next frame
    let o = env::open_c2s(&c, ConnState::RealmSelect, &buf).unwrap().unwrap();
    assert_eq!((o.path, o.consumed, o.opcode()), (C2sPath::Pregame, wire.len(), 0x07DF));
    assert_eq!(o.message().unwrap(), AnyMessage::SelectRealm(SelectRealm { realm_id: 0x0102_0304 }));
    assert_eq!(env::open_c2s(&c, ConnState::RealmSelect, &wire[..9]), Ok(None), "incomplete");
    // illegal in the state
    assert!(matches!(
        env::seal_c2s(&c, ConnState::World, &SelectRealm { realm_id: 1 }),
        Err(WireError::NotLegal { opcode: 0x07DF, .. })
    ));
    assert!(matches!(env::open_c2s(&c, ConnState::World, &wire), Err(WireError::NotLegal { .. })));
    // legal on the character screen too: the client sends it there after leaving the realm list for this realm or
    // back (its 0x07E0 goes first: FUN_140045b70 / FUN_140047730, and a real-client capture)
    assert!(env::open_c2s(&c, ConnState::CharacterSelect, &wire).unwrap().is_some());
}

#[test]
fn c2s_character_create_encrypts_once() {
    let c = FrameCipher::startup();
    let msg = CharacterCreate::default();
    let app = encode_frame(&msg).unwrap();
    let wire = env::seal_c2s(&c, ConnState::CharacterSelect, &msg).unwrap();
    // 0x0244 header, then the 0x025C frame: its size word clear, the rest (0x025C id and its payload, which is the
    // whole 0x025B frame) under one transform
    assert_eq!(wire[4..6], [0x44, 0x02]);
    let mut mid = wire[6..].to_vec();
    assert_eq!(u32::from_le_bytes(mid[..4].try_into().unwrap()) as usize, mid.len());
    cipher::open_frame(&c, &mut mid);
    assert_eq!(mid[4..6], [0x5C, 0x02]);
    assert_eq!(mid[6..], app[..], "the embedded 0x025B frame is clear after one decrypt");
    let o = env::open_c2s(&c, ConnState::CharacterSelect, &wire).unwrap().unwrap();
    assert_eq!(o.path, C2sPath::CharacterCreate);
    assert_eq!(o.message().unwrap(), AnyMessage::CharacterCreate(msg));
}

#[test]
fn c2s_world_sequence_and_selectors() {
    let c = FrameCipher::session(&SessionKey([7; 16])).unwrap();
    let msg = TargetUnitChanged { target_unit_id: 0xAABB_CCDD };
    let wire = env::seal_c2s(&c, ConnState::World, &msg).unwrap();
    let mut mid = wire[6..].to_vec();
    cipher::open_frame(&c, &mut mid);
    // 0x038C id, selector 3 in the low 5 bits of one byte, then the clear 0x0185 frame
    assert_eq!(mid[4..7], [0x8C, 0x03, 0x03]);
    assert_eq!(mid[7..], encode_frame(&msg).unwrap()[..]);
    let o = env::open_c2s(&c, ConnState::World, &wire).unwrap().unwrap();
    assert_eq!(o.path, C2sPath::World { selector: env::SELECTOR_TARGET_SEND });
    assert_eq!(o.message().unwrap(), AnyMessage::TargetUnitChanged(msg.clone()));
    // a world message the router does not know yet goes through FUN_1403f4740: selector 11
    let unknown = InnerFrame(frame::frame_bytes(0x0999, &[1, 2, 3]).unwrap());
    let wire = env::seal_c2s_frame(&c, ConnState::World, unknown.clone()).unwrap();
    let o = env::open_c2s(&c, ConnState::World, &wire).unwrap().unwrap();
    assert_eq!((o.path, &o.frame), (C2sPath::World { selector: 11 }, &unknown));
    assert_eq!(o.message(), Err(DecodeError::UnknownOpcode(0x0999)));
    // 0x0185 directly in 0x0244 is the wrong carrier
    let mut inner = InnerFrame::from_message(&TargetUnitChanged { target_unit_id: 1 }).unwrap();
    inner.seal(&c);
    let bad = encode_frame(&EncryptedEnvelope { frame: inner }).unwrap();
    let want = Err(WireError::WrongCarrier { carrier: 0x0244, inner: 0x0185 });
    assert_eq!(env::open_c2s(&c, ConnState::World, &bad), want);
    // only 0x0244 is a C2S outer frame
    assert_eq!(env::open_c2s(&c, ConnState::World, &mid), Err(WireError::UnexpectedEnvelope { opcode: 0x038C }));
    // envelopes are not application messages
    let nested = WorldEnvelope { unknown_0: 11, frame: InnerFrame::from_message(&msg).unwrap() };
    let r = env::seal_c2s(&c, ConnState::World, &nested);
    assert_eq!(r, Err(WireError::UnexpectedEnvelope { opcode: 0x038C }));
}

#[test]
fn c2s_world_client_sent_s2c_id_passes() {
    // 0x056F is S2C in the router (0x03DC), but the client also sends it, through 0x038C selector 3, when the player
    // changes key bindings (spec 0x056F-KeyBindingSetData.md): it must open, not close the connection (a live client
    // was disconnected with "0x038C does not carry 0x056F", 2026-11-22)
    let c = FrameCipher::session(&SessionKey([7; 16])).unwrap();
    let keys = InnerFrame(frame::frame_bytes(0x056F, &[0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]).unwrap());
    let mut mid = InnerFrame::from_message(&WorldEnvelope { unknown_0: 3, frame: keys.clone() }).unwrap();
    mid.seal(&c);
    let wire = encode_frame(&EncryptedEnvelope { frame: mid }).unwrap();
    let o = env::open_c2s(&c, ConnState::World, &wire).unwrap().unwrap();
    assert_eq!((o.path, &o.frame), (C2sPath::World { selector: 3 }, &keys));
    // a C2S-only id in the wrong carrier is still refused (0x0185 directly in 0x0244, above)
}

#[test]
fn s2c_sequences_wrapped_and_bare() {
    let c = FrameCipher::session(&SessionKey([3; 16])).unwrap();
    // world: 0x03DC{m}, header and m's size clear, m's id and payload encrypted
    let m = UnitIndexedValue { unit_id: 9, index: 6, value: 1 };
    let plain = encode_frame(&m).unwrap();
    let wire = env::seal_s2c(&c, ConnState::World, &m).unwrap();
    assert_eq!(wire[4..6], [0xDC, 0x03]);
    assert_eq!(wire[6..10], plain[..4]);
    let mut body = wire[10..].to_vec();
    c.decrypt(&mut body);
    assert_eq!(body, plain[4..]);
    let o = env::open_s2c(&c, ConnState::World, &wire).unwrap().unwrap();
    assert_eq!((o.path, o.message().unwrap()), (S2cPath::World, AnyMessage::UnitIndexedValue(m.clone())));
    // the character screen is on the realm connection: 0x03DC{m} there too (the client opens a 0x03DC with its realm
    // connection's cipher and a 0x0076 with its login connection's, FUN_140014f10)
    let list = CharacterList::default();
    let wire = env::seal_s2c(&c, ConnState::CharacterSelect, &list).unwrap();
    assert_eq!(wire[4..6], [0xDC, 0x03]);
    let o = env::open_s2c(&c, ConnState::CharacterSelect, &wire).unwrap().unwrap();
    assert_eq!((o.path, o.message().unwrap()), (S2cPath::World, AnyMessage::CharacterList(list.clone())));
    // the login connection: 0x0076{m}
    let flag = LoginFlag { flags: 1 };
    let wire = env::seal_s2c(&c, ConnState::Login, &flag).unwrap();
    assert_eq!(wire[4..6], [0x76, 0x00]);
    let o = env::open_s2c(&c, ConnState::Login, &wire).unwrap().unwrap();
    assert_eq!((o.path, o.message().unwrap()), (S2cPath::Pregame, AnyMessage::LoginFlag(flag.clone())));
    // each envelope belongs to its connection
    for realm_state in [ConnState::RealmAuth, ConnState::RealmSelect, ConnState::CharacterSelect, ConnState::World] {
        assert!(matches!(env::open_s2c(&c, realm_state, &wire), Err(WireError::NotLegal { opcode: 0x0076, .. })), "{realm_state:?}");
    }
    let world_wire = env::seal_s2c(&c, ConnState::World, &m).unwrap();
    assert!(matches!(env::open_s2c(&c, ConnState::Login, &world_wire), Err(WireError::NotLegal { opcode: 0x03DC, .. })));
    // a bare application frame is an error to the client (it reports every bare id but the hello), so it is one here
    let bare = env::seal_s2c_bare(ConnState::CharacterSelect, &list).unwrap();
    assert_eq!(bare, encode_frame(&list).unwrap());
    assert_eq!(env::open_s2c(&c, ConnState::CharacterSelect, &bare), Err(WireError::WrongCarrier { carrier: 0, inner: 0x0117 }));
    // ServerHello: bare on the login connection, and only there
    let hello = ServerHello { build: CLIENT_BUILD, message_table_hash: MESSAGE_TABLE_HASH, ..Default::default() };
    let startup = FrameCipher::startup();
    let wire = env::seal_s2c(&startup, ConnState::Login, &hello).unwrap();
    assert_eq!(wire, encode_frame(&hello).unwrap());
    let o = env::open_s2c(&startup, ConnState::Login, &wire).unwrap().unwrap();
    assert_eq!((o.path, o.message().unwrap()), (S2cPath::Bare, AnyMessage::ServerHello(hello.clone())));
    assert_eq!(env::open_s2c(&startup, ConnState::RealmAuth, &wire), Err(WireError::WrongCarrier { carrier: 0, inner: 0x0003 }));
    // a realm connection's hello is 0x03DC{0x0003}, sealed with the startup seed the client installed before connecting
    let wire = env::seal_s2c(&startup, ConnState::RealmAuth, &hello).unwrap();
    assert_eq!(wire[4..6], [0xDC, 0x03]);
    let mut body = wire[10..].to_vec();
    startup.decrypt(&mut body);
    assert_eq!(body, encode_frame(&hello).unwrap()[4..]);
    let o = env::open_s2c(&startup, ConnState::RealmAuth, &wire).unwrap().unwrap();
    assert_eq!((o.path, o.message().unwrap()), (S2cPath::World, AnyMessage::ServerHello(hello.clone())));
    // and a wrapped hello on the login connection is not what the client takes there
    let mut inner = InnerFrame::from_message(&hello).unwrap();
    inner.seal(&c);
    let w = encode_frame(&InboundPregameEnvelope { frame: inner }).unwrap();
    let want = Err(WireError::WrongCarrier { carrier: 0x0076, inner: 0x0003 });
    assert_eq!(env::open_s2c(&c, ConnState::Login, &w), want);
    // direction is checked: a C2S message is not legal S2C
    let r = env::seal_s2c(&c, ConnState::World, &TargetUnitChanged::default());
    assert!(matches!(r, Err(WireError::NotLegal { .. })));
}

#[test]
fn realm_connection_rekeys_after_session_auth() {
    let guid = Guid16 { data1: 0xA1B2_C3D4, data2: 0x1122, data3: 0x3344, data4: *b"tailbyte" };
    let startup = FrameCipher::startup();
    // client: 0x058F under the startup seed
    let auth = SessionAuth {
        session_d0: guid.data1,
        realm_token: 77,
        session_d1_lo: guid.data2,
        session_d1_hi: guid.data3,
        session_tail: guid.data4,
        realm_name: "Nexus".into(),
        constant_3: 3,
        ..Default::default()
    };
    let wire = env::seal_c2s(&startup, ConnState::RealmAuth, &auth).unwrap();
    // server: open under the startup seed, then rekey from the echoed GUID
    let o = env::open_c2s(&startup, ConnState::RealmAuth, &wire).unwrap().unwrap();
    let AnyMessage::SessionAuth(got) = o.message().unwrap() else { panic!() };
    let key = SessionKey::from_session_auth(&got);
    assert_eq!(key, SessionKey::from_guid(&guid));
    let session = FrameCipher::session(&key).unwrap();
    // both sides now use the session cipher, both directions
    let sel = env::seal_c2s(&session, ConnState::RealmSelect, &SelectRealm { realm_id: 5 }).unwrap();
    assert_eq!(
        env::open_c2s(&session, ConnState::RealmSelect, &sel).unwrap().unwrap().message().unwrap(),
        AnyMessage::SelectRealm(SelectRealm { realm_id: 5 })
    );
    // the startup cipher no longer opens it (the inner id decrypts to something else)
    if let Ok(Some(o)) = env::open_c2s(&startup, ConnState::RealmSelect, &sel) {
        assert_ne!(o.opcode(), 0x07DF);
    }
    let s2c = env::seal_s2c(&session, ConnState::RealmSelect, &QueueStatus::default()).unwrap();
    assert!(matches!(
        env::open_s2c(&session, ConnState::RealmSelect, &s2c).unwrap().unwrap().message().unwrap(),
        AnyMessage::QueueStatus(_)
    ));
}

// ---- unknown fields

#[test]
fn unknown_fields_survive_a_round_trip() {
    let hello = ServerHello {
        build: CLIENT_BUILD,
        realm_id: 1,
        unknown_8: 0xDEAD_BEEF,
        unknown_c: 0x0BAD_F00D,
        unknown_10: 0x0123_4567_89AB_CDEF,
        unknown_18: 0xFFFE,
        unknown_1c: 0x15,
        message_table_hash: MESSAGE_TABLE_HASH,
        unknown_24: 7,
        unknown_28: u64::MAX - 1,
        unknown_30: 0x8000_0001,
    };
    let f = encode_frame(&hello).unwrap();
    assert_eq!(f.len(), 6 + (32 * 4 + 64 + 16 + 5 + 32 * 2 + 64 + 32_usize).div_ceil(8));
    assert_eq!(decode_payload::<ServerHello>(&f[6..]).unwrap(), hello);

    let mut entry = CharacterEntry { unknown_10: 3, unknown_14: 31, unknown_4c: [1.5, -2.0, 0.0, 1e9, -0.0], ..Default::default() };
    entry.unknown_98 = 0xFFFF_FFFF;
    entry.name = "Ab".into();
    let list = CharacterList { unknown_0: 0xFEED, characters: vec![entry], unknown_64: true, ..Default::default() };
    let f = encode_frame(&list).unwrap();
    let back: CharacterList = decode_payload(&f[6..]).unwrap();
    assert_eq!(back, list);
    assert_eq!(back.characters[0].unknown_4c[4].to_bits(), (-0.0f32).to_bits());
}

#[test]
fn f32_nan_bits_preserved() {
    let m = AccountStatus { realm_transfer_flags: 0, subscription_expired: false, game_time_hours_remaining: f32::from_bits(0x7FC0_1234) };
    let f = encode_frame(&m).unwrap();
    let back: AccountStatus = decode_payload(&f[6..]).unwrap();
    assert_eq!(back.game_time_hours_remaining.to_bits(), 0x7FC0_1234);
}

// ---- router

#[test]
fn router_covers_every_message_and_the_flow() {
    let routes = generated::router::ROUTES;
    assert!(routes.windows(2).all(|w| w[0].opcode < w[1].opcode), "sorted, unique");
    for r in routes {
        assert!(!r.states.is_empty(), "{} has no state", r.name);
        match r.direction {
            Direction::S2c => assert!(r.client_reads, "{}", r.name),
            Direction::C2s => assert!(r.client_writes, "{}", r.name),
            Direction::Both => assert!(r.client_reads && r.client_writes && r.scope == route::Scope::Transport),
        }
        // every C2S world message names its 0x038C selector
        if r.direction == Direction::C2s && r.carriers.contains(&0x038C) {
            assert!(r.selector.is_some(), "{} has no selector", r.name);
        }
    }
    use ConnState::*;
    // login -> realm -> character select -> world on the same connection
    assert!(route::is_legal(0x0592, Direction::C2s, Login));
    assert!(!route::is_legal(0x0592, Direction::C2s, RealmAuth));
    assert!(route::is_legal(0x058F, Direction::C2s, RealmAuth));
    assert!(route::is_legal(0x07DF, Direction::C2s, RealmSelect));
    assert!(route::is_legal(0x07DD, Direction::C2s, CharacterSelect));
    assert!(!route::is_legal(0x07DD, Direction::C2s, World));
    assert!(!route::is_legal(0x07DD, Direction::S2c, CharacterSelect));
    assert_eq!(route::route(0x00AD).unwrap().next_state, Some(World));
    assert_eq!(route::route(0x036A).unwrap().next_state, Some(Closed));
    assert!(!route::route(0x0003).unwrap().states.contains(&World), "no second hello on the world connection");
    assert!(route::is_legal(0x0185, Direction::C2s, World));
    assert!(route::is_legal(0x025E, Direction::S2c, World));
    assert!(route::may_carry(0x025C, 0x025B));
    assert!(route::may_carry(0x0244, 0x038C));
    assert!(route::may_carry(0x03DC, 0x025E));
    assert!(route::may_carry(0x0076, 0x0117));
    assert!(!route::may_carry(0x0076, 0x025E));
    assert!(!route::may_carry(0x0076, 0x0003), "ServerHello is bare");
    assert!(route::route(0x03DC).unwrap().carriers.is_empty(), "an envelope is a top-level frame");
    assert!(route::route(0x0076).unwrap().carriers.is_empty());
    assert!(route::is_legal(0x0076, Direction::S2c, CharacterSelect));
    assert!(!route::is_legal(0x0076, Direction::S2c, World));
    assert!(!route::may_carry(0x0244, 0x025B));
    // transport base ids: every state, both ways, bare
    for st in [Login, RealmAuth, RealmSelect, CharacterSelect, World] {
        for op in [0x0000, 0x0001, 0x0002] {
            assert!(route::is_legal(op, Direction::C2s, st) && route::is_legal(op, Direction::S2c, st));
        }
    }
    assert!(route::route(0x0001).unwrap().carriers.is_empty());
    assert_eq!(AnyMessage::decode(0x0001, &[7]), Ok(AnyMessage::Pong(Pong { index: 7 })));
    assert_eq!(AnyMessage::decode(0x0003 + 0x0FFF, &[]), Err(DecodeError::UnknownOpcode(0x1002)));
    // the world entry and movement messages
    assert!(route::is_legal(0x00AD, Direction::S2c, World), "in-world change of world");
    assert!(route::may_carry(0x0076, 0x00AD) && route::may_carry(0x03DC, 0x00AD));
    for op in [0x00F1, 0x0061, 0x0636, 0x0638, 0x0355, 0x0092] {
        assert!(route::is_legal(op, Direction::S2c, World) && route::may_carry(0x03DC, op), "0x{op:04X}");
    }
    for op in [0x00D5, 0x063B, 0x0635, 0x0637, 0x00F2, 0x063A, 0x009A, 0x009B, 0x009D, 0x0801, 0x0097, 0x00BF, 0x00C0] {
        let r = route::route(op).unwrap();
        assert!(route::is_legal(op, Direction::C2s, World) && r.carriers == [0x038C], "0x{op:04X}");
        assert_eq!(r.selector, Some(3), "0x{op:04X} is a gameplay send (FUN_1403f4900)");
    }
}

// ---- transport base messages (_TRANSPORT-PING.md)

#[test]
fn ping_is_bare_and_clear_in_every_state() {
    let c = FrameCipher::session(&SessionKey([9; 16])).unwrap();
    for st in [ConnState::Login, ConnState::RealmAuth, ConnState::CharacterSelect, ConnState::World] {
        let wire = env::seal_c2s(&c, st, &Ping { index: 19 }).unwrap();
        assert_eq!(wire, [7, 0, 0, 0, 0, 0, 19], "u32 size, u16 id 0, u8 index, no cipher");
        let o = env::open_c2s(&c, st, &wire).unwrap().unwrap();
        assert_eq!((o.path, o.consumed), (C2sPath::Transport, 7));
        assert_eq!(o.message().unwrap(), AnyMessage::Ping(Ping { index: 19 }));
        let pong = env::seal_s2c(&c, st, &Pong { index: 19 }).unwrap();
        assert_eq!(pong, [7, 0, 0, 0, 1, 0, 19]);
        let o = env::open_s2c(&c, st, &pong).unwrap().unwrap();
        assert_eq!((o.path, o.opcode()), (S2cPath::Bare, 1));
    }
    // a base id inside an envelope is refused
    let inner = InnerFrame::from_message(&Ping { index: 1 }).unwrap();
    let wrapped = env::seal_c2s_frame(&c, ConnState::World, inner.clone()).unwrap();
    assert_eq!(wrapped.len(), 7, "seal_c2s_frame sends a base id bare");
    let mut sealed = inner;
    sealed.seal(&c);
    let bad = encode_frame(&EncryptedEnvelope { frame: sealed }).unwrap();
    assert_eq!(env::open_c2s(&c, ConnState::RealmSelect, &bad), Err(WireError::UnexpectedEnvelope { opcode: 0 }));
    let nested = WorldEnvelope { unknown_0: 3, frame: InnerFrame::from_message(&NoOp {}).unwrap() };
    let mut mid = InnerFrame::from_message(&nested).unwrap();
    mid.seal(&c);
    let bad = encode_frame(&EncryptedEnvelope { frame: mid }).unwrap();
    assert_eq!(env::open_c2s(&c, ConnState::World, &bad), Err(WireError::UnexpectedEnvelope { opcode: 2 }));
}

#[test]
fn world_selectors_follow_the_sender_table() {
    let c = FrameCipher::session(&SessionKey([3; 16])).unwrap();
    let msg = ClientUnitCommands { time: 5, commands: vec![] };
    let wire = env::seal_c2s(&c, ConnState::World, &msg).unwrap();
    let o = env::open_c2s(&c, ConnState::World, &wire).unwrap().unwrap();
    assert_eq!(o.path, C2sPath::World { selector: 3 });
    // the same message under selector 11 (not its sender's), or under a selector the client never writes
    for sel in [11u8, 0, 4, 31] {
        let env_msg = WorldEnvelope { unknown_0: sel, frame: InnerFrame::from_message(&msg).unwrap() };
        let mut mid = InnerFrame::from_message(&env_msg).unwrap();
        mid.seal(&c);
        let bad = encode_frame(&EncryptedEnvelope { frame: mid }).unwrap();
        assert_eq!(env::open_c2s(&c, ConnState::World, &bad), Err(WireError::WrongSelector { opcode: 0x0637, selector: sel }));
    }
    // an unknown world opcode is accepted under 3, 11 or 19 only
    for (sel, ok) in [(3u8, true), (11, true), (19, true), (7, false)] {
        let env_msg = WorldEnvelope { unknown_0: sel, frame: InnerFrame(frame::frame_bytes(0x0999, &[]).unwrap()) };
        let mut mid = InnerFrame::from_message(&env_msg).unwrap();
        mid.seal(&c);
        let w = encode_frame(&EncryptedEnvelope { frame: mid }).unwrap();
        assert_eq!(env::open_c2s(&c, ConnState::World, &w).is_ok(), ok, "selector {sel}");
    }
}

// ---- EntityCommand (the tagged union)

#[test]
fn entity_command_layout_and_bad_tags() {
    // SetPosition (type 2): 5-bit tag, three f32, blend bit
    let cmd = EntityCommand {
        body: EntityCommandBody::SetPosition(CommandVector { x: 1.0, y: 2.0, z: -3.5, blend: true }),
    };
    let mut w = BitWriter::new();
    cmd.encode(&mut w).unwrap();
    assert_eq!(w.bit_len(), 5 + 96 + 1);
    let b = w.into_bytes();
    let mut r = BitReader::new(&b);
    assert_eq!(r.read_bits(5).unwrap(), 2);
    assert_eq!(r.read_f32().unwrap(), 1.0);
    // SetVelocity (type 8): halves
    let v = EntityCommand {
        body: EntityCommandBody::SetVelocity(CommandHalfVector {
            value: HalfVector3 { x: F16::from_f32(1.5), y: F16::ZERO, z: F16::from_f32(-7.0) },
            blend: false,
        }),
    };
    let mut w = BitWriter::new();
    v.encode(&mut w).unwrap();
    assert_eq!(w.bit_len(), 5 + 48 + 1);
    assert_eq!(v.body.tag(), 8);
    assert_eq!(v.body.name(), "SetVelocity");
    assert_eq!(EntityCommandBody::NAMES.len(), 30);
    // tags 30 and 31 are rejected, as the client's codec does
    for t in [30u64, 31] {
        let mut w = BitWriter::new();
        w.put(t, 5);
        w.put(0, 32);
        let b = w.into_bytes();
        let e = EntityCommand::decode(&mut BitReader::new(&b)).unwrap_err();
        assert!(matches!(e, DecodeError::BadTag { value, .. } if value == t), "{e:?}");
    }
    // a 0x0637 with three commands round-trips as a message
    let m = ClientUnitCommands {
        time: 1234,
        commands: vec![
            EntityCommand { body: EntityCommandBody::SetTime(CommandU32 { value: 1484 }) },
            cmd.clone(),
            EntityCommand { body: EntityCommandBody::SetModeDefault(CommandFlag { unknown_0: true }) },
        ],
    };
    let f = encode_frame(&m).unwrap();
    assert_eq!(decode_payload::<ClientUnitCommands>(&f[6..]).unwrap(), m);
    // 0x0638's 5-bit count caps the list at 31
    let many = UnitCommands { commands: vec![cmd; 32], ..Default::default() };
    assert!(matches!(encode_frame(&many), Err(EncodeError::CountOutOfRange { .. })));
}

// ---- 0x0262 RegisterWorldUnit (kind 20)

/// A kind-20 registration with every list empty and every variant at tag 0: the fields in the spec's wire order.
#[test]
fn register_world_unit_kind20_layout_and_untraced_kinds() {
    let body = RegisterUnitKind20 {
        character_key_08: 0x0001_0000_0000_0007,
        unknown_10: 1,
        name_18: WString::from("Ab"),
        ..Default::default()
    };
    let m = RegisterWorldUnit {
        unit_id: 0x0102_0304,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(body),
        entries_98: vec![EntityCommand {
            body: EntityCommandBody::SetPosition(CommandVector { x: 1.0, y: 2.0, z: 3.0, blend: false }),
        }],
        ..Default::default()
    };
    let p = frame::encode_payload(&m).unwrap();
    let mut r = BitReader::new(&p);
    assert_eq!(r.read_bits(32).unwrap(), 0x0102_0304, "unit_id");
    assert_eq!(r.read_bits(6).unwrap(), 20, "unit_kind");
    assert_eq!(r.read_bits(64).unwrap(), 0x0001_0000_0000_0007, "character_key_08");
    assert_eq!(r.read_bits(14).unwrap(), 1, "unknown_10");
    assert_eq!(r.read_wstring("name").unwrap().to_string_lossy(), "Ab");
    // 5 + 5 + 2 + 64 bits of unknowns, the u8 count of words_40, an empty wstring, 4 bits, two empty counted lists,
    // 3 + 8 + 14 bits
    for (bits, what) in [(5, "20"), (5, "24"), (2, "28"), (64, "30"), (8, "count_38")] {
        assert_eq!(r.read_bits(bits).unwrap(), 0, "{what}");
    }
    assert_eq!(r.read_wstring("string_48").unwrap().to_string_lossy(), "");
    for (bits, what) in [(4, "50"), (5, "count_54"), (6, "count_60"), (3, "70"), (8, "74"), (14, "78")] {
        assert_eq!(r.read_bits(bits).unwrap(), 0, "{what}");
    }
    // top level after the body: unknown_80, count_81, unknown_90, then one EntityCommand
    assert_eq!(r.read_bits(8).unwrap(), 0);
    assert_eq!(r.read_bits(5).unwrap(), 0);
    assert_eq!(r.read_bits(32).unwrap(), 0);
    assert_eq!(r.read_bits(5).unwrap(), 1, "count_94");
    let c = EntityCommand::decode(&mut r).unwrap();
    assert_eq!(c.body.name(), "SetPosition");
    assert_eq!(decode_payload::<RegisterWorldUnit>(&p).unwrap(), m);
    // a kind the spec gives no body for is a decode error
    let mut w = BitWriter::new();
    w.put(7, 32);
    w.put(16, 6);
    w.put(0, 64);
    let b = w.into_bytes();
    let e = decode_payload::<RegisterWorldUnit>(&b).unwrap_err();
    assert!(matches!(e, DecodeError::BadTag { value: 16, .. }), "{e:?}");
    // the kinds with a body read from the client's readers (spec/protocol/0x0262-RegisterWorldUnit.md; 24 ScanBot:
    // FUN_140096b50)
    assert_eq!(RegisterUnitKindBody::TAGS, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 18, 19, 20, 24, 30, 32]);
    // FUN_140094890's tag 1 (FUN_1400946c0, not traced) does not decode
    let mut w = BitWriter::new();
    w.put(0, 19);
    w.put(0, 32);
    w.put(0, 32);
    w.put(0, 32);
    w.put(1, 2);
    w.put(0, 32);
    let b = w.into_bytes();
    assert!(matches!(RegisterUnitRecord94890::decode(&mut BitReader::new(&b)), Err(DecodeError::BadTag { value: 1, .. })));
}

#[test]
fn player_utility_commands_use_stock_selectors_and_inspect_count_is_five_bits() {
    use crate::{InspectUnitRequest, InspectUnitResponse, ItemRecord, PlayedTimeRequest, RandomRollRequest,
        ResetInstancesSlashRequest, SetWeaponSheathed};
    use crate::envelope::world_selector;

    assert_eq!(world_selector(InspectUnitRequest::OPCODE), 3);
    assert_eq!(world_selector(SetWeaponSheathed::OPCODE), 3);
    assert_eq!(world_selector(RandomRollRequest::OPCODE), 11);
    assert_eq!(world_selector(PlayedTimeRequest::OPCODE), 11);
    assert_eq!(world_selector(ResetInstancesSlashRequest::OPCODE), 11);
    let mut response = InspectUnitResponse { unit_id: 0x12345678, items: vec![] };
    assert_eq!(crate::frame::encode_payload(&response).unwrap(), [0x78, 0x56, 0x34, 0x12, 0]);
    response.items = vec![ItemRecord::default(); 31];
    let payload = crate::frame::encode_payload(&response).unwrap();
    assert_eq!(payload[4] & 0b11111, 31);
    assert_eq!(crate::frame::decode_payload::<InspectUnitResponse>(&payload).unwrap(), response);
    response.items.push(ItemRecord::default());
    assert!(crate::frame::encode_payload(&response).is_err());
}
