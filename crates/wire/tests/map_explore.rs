use openstar_wire::{AnyMessage, BitWriter, MapZoneExploreBitmap, Message, Wire};

#[test]
fn map_explore_carries_mapzone_id_and_a_little_endian_byte_count() {
    let message = MapZoneExploreBitmap { map_zone_id: 27, explored_hex_bitmap: vec![0x09, 0x80, 0x01] };
    let mut writer = BitWriter::new();
    message.encode(&mut writer).unwrap();
    let payload = writer.into_bytes();
    assert_eq!(MapZoneExploreBitmap::OPCODE, 0x01B4);
    assert_eq!(payload, [27, 0, 0, 0, 3, 0, 0, 0, 0x09, 0x80, 0x01]);
    assert_eq!(AnyMessage::decode(0x01B4, &payload).unwrap(), AnyMessage::MapZoneExploreBitmap(message));
}
