//! Login-path message bodies and the encrypted-packet envelope.
//!
//! These are the payloads that go *inside* a [`crate::Frame`]. The realm
//! handshake is:
//!
//! 1. S→C `ServerHello` (0x0003), plaintext, bit-packed ([`ServerHello`]).
//! 2. C→S `ClientHelloAuth` (0x0592), plaintext, bit-packed ([`ClientHelloAuth`]).
//! 3. S→C `ServerAuthEncrypted` (0x0076) wrappers whose inner opcode is
//!    `ServerAuthAccepted` (0x0591) on success or `ServerAuthDenied` (0x063D).
//!
//! The envelope ([`wrap_encrypted`] / [`unwrap_encrypted`]) is shared with the
//! world connection, which uses `ServerRealmEncrypted` (0x03DC) / `ClientEncrypted`
//! (0x0244) around the same inner `[u16 opcode][payload]` shape.

use crate::bits::{BitError, BitReader, BitWriter};
use crate::crypt::{PacketCrypt, DEFAULT_CLIENT_BUILD};

/// The constant the realm `ClientHelloAuth` carries in its crypt-key field.
pub const HELLO_CRYPT_KEY_INTEGER: u64 = 0x1588;

/// Realm-server `ClientHelloAuth` (opcode 0x0592): the client's authentication
/// request, carrying the account email and the STS-issued game token.
#[derive(Debug, Clone)]
pub struct ClientHelloAuth {
    pub build: u32,
    pub crypt_key_integer: u64,
    pub email: String,
    pub uuid: [u8; 16],
    pub game_token: [u8; 16],
    pub inet_address: u32,
    pub language: u32,
    pub game_mode: u32,
    pub unused: u32,
    pub realm_datacenter_id: u32,
}

impl ClientHelloAuth {
    /// A minimal, correctly-framed hello for the given account email and game
    /// token. Build and crypt-key constants match the shipped client; the
    /// hardware-info block is sent empty (all fields zero/empty), which the
    /// server skips over.
    pub fn new(email: impl Into<String>, game_token: [u8; 16]) -> Self {
        ClientHelloAuth {
            build: DEFAULT_CLIENT_BUILD as u32,
            crypt_key_integer: HELLO_CRYPT_KEY_INTEGER,
            email: email.into(),
            uuid: [0u8; 16],
            game_token,
            inet_address: 0,
            language: 0,
            game_mode: 0,
            unused: 0,
            realm_datacenter_id: 0,
        }
    }

    /// Serialize to the bit-packed payload the realm server parses.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = BitWriter::new();
        w.write_u32(self.build);
        w.write_u64(self.crypt_key_integer);
        w.write_wide_string_fixed(&self.email);
        w.write_bytes(&self.uuid);
        w.write_bytes(&self.game_token);
        w.write_u32(self.inet_address);
        w.write_u32(self.language);
        w.write_u32(self.game_mode);
        w.write_u32(self.unused);
        write_empty_hardware_info(&mut w);
        w.write_u32(self.realm_datacenter_id);
        w.into_bytes()
    }
}

/// Hardware-info block (CPU, memory, GPU, OS), all fields zero/empty. Each empty
/// wide string packs to a single `0x00` byte, so the whole block stays
/// byte-aligned.
fn write_empty_hardware_info(w: &mut BitWriter) {
    // CpuInfo: 3 wide strings + 5 u32.
    w.write_wide_string(""); // manufacturer
    w.write_wide_string(""); // name
    w.write_wide_string(""); // description
    for _ in 0..5 {
        w.write_u32(0); // family, level, revision, max clock, num cores
    }
    w.write_u32(0); // physical memory
    // GpuInfo: 1 wide string + 5 u32.
    w.write_wide_string(""); // name
    for _ in 0..5 {
        w.write_u32(0); // vendor, device, subsys, revision, adapter ram
    }
    // OS info: 4 u32 (arch, version, service pack, product type).
    for _ in 0..4 {
        w.write_u32(0);
    }
}

/// World-server `ClientHelloRealm` (opcode 0x058F): sent plaintext on the world
/// connection, carrying the session key the realm server issued in
/// `ServerRealmInfo`. After the server accepts it, both sides re-key their
/// `PacketCrypt` from the session key ([`crate::key_from_ticket`]).
#[derive(Debug, Clone)]
pub struct ClientHelloRealm {
    pub account_id: u32,
    pub session_key: [u8; 16],
    pub email: String,
}

impl ClientHelloRealm {
    pub fn new(account_id: u32, session_key: [u8; 16], email: impl Into<String>) -> Self {
        ClientHelloRealm { account_id, session_key, email: email.into() }
    }

    /// Serialize: `account_id u32`, `session_key[16]`, `unused u64 = 0`,
    /// `email` (bit-packed wide string), `always3 u32 = 3`.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = BitWriter::new();
        w.write_u32(self.account_id);
        w.write_bytes(&self.session_key);
        w.write_u64(0);
        w.write_wide_string(&self.email);
        w.write_u32(3);
        w.into_bytes()
    }
}

/// Decoded realm-server `ServerRealmInfo` (opcode 0x03DB): where the world
/// server is and the session key to present to it.
#[derive(Debug, Clone)]
pub struct ServerRealmInfo {
    /// World server IPv4, network byte order (big-endian in the u32).
    pub address: u32,
    pub port: u16,
    pub session_key: [u8; 16],
    pub account_id: u32,
    pub realm_name: String,
}

impl ServerRealmInfo {
    /// Parse the (byte-aligned prefix of the) realm-info payload. The trailing
    /// flags/type bits are not needed and are ignored.
    pub fn decode(payload: &[u8]) -> std::result::Result<Self, BitError> {
        let mut r = BitReader::new(payload);
        let address = r.read_u32()?;
        let port = r.read_u16()?;
        let session_key: [u8; 16] = r
            .read_bytes(16)?
            .try_into()
            .map_err(|_| BitError::Eof)?;
        let account_id = r.read_u32()?;
        let realm_name = r.read_wide_string()?;
        Ok(ServerRealmInfo { address, port, session_key, account_id, realm_name })
    }

    /// The advertised world address as a dotted IPv4 string. The u32 is stored
    /// big-endian (network order), as the emulator writes it.
    pub fn address_ipv4(&self) -> String {
        let b = self.address.to_be_bytes();
        format!("{}.{}.{}.{}", b[0], b[1], b[2], b[3])
    }
}

/// One visual item slot on a character: a displayed appearance or a piece of
/// equipped gear. The `display_id` resolves (via game tables) to the model and
/// textures worn in that slot — the data a 3D character preview needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemVisual {
    /// Equipment slot (ItemSlot enum id).
    pub slot: u16,
    /// Item display id → model/texture (ItemDisplay.tbl).
    pub display_id: u32,
    /// Colour-set id applied to the item.
    pub colour_set_id: u32,
    /// Packed dye channels.
    pub dye_data: u32,
}

/// A character as shown on the selection screen. Carries the full record the
/// server sends: the summary the list shows plus the appearance/gear visuals,
/// customization and spawn location a 3D preview and world-entry will need.
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterSummary {
    pub id: u64,
    pub name: String,
    pub sex: u8,
    pub race: u8,
    pub class: u8,
    pub faction: u32,
    pub level: u32,
    /// Displayed appearance (costume / visual override) slots.
    pub appearance: Vec<ItemVisual>,
    /// Equipped gear slots.
    pub gear: Vec<ItemVisual>,
    pub world_id: u32,
    pub world_zone_id: u32,
    pub realm_id: u32,
    /// Spawn position (x, y, z) and facing.
    pub position: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub path: u8,
    pub is_locked: bool,
    pub requires_rename: bool,
    /// Customization choices: `(label id, value)` pairs (hair, face, …).
    pub customization: Vec<(u32, u32)>,
    /// Body bone-scale sliders.
    pub bones: Vec<f32>,
    /// Days since this character last logged out.
    pub last_logged_out_days: f32,
}

/// Guard against a misparse spinning on an absurd count.
const MAX_REASONABLE: u64 = 100_000;

/// Parse the character entries out of a `ServerCharacterList` (opcode 0x0117)
/// payload. Returns the characters; the trailing account/realm fields are not
/// needed for selection and are not parsed.
pub fn parse_character_list(payload: &[u8]) -> std::result::Result<Vec<CharacterSummary>, BitError> {
    let mut r = BitReader::new(payload);
    let _server_time = r.read_u64()?;
    let count = r.read_u32()? as u64;
    if count > MAX_REASONABLE {
        return Err(BitError::Eof);
    }
    let mut out = Vec::with_capacity(count as usize);
    for _ in 0..count {
        out.push(read_character(&mut r)?);
    }
    Ok(out)
}

fn read_character(r: &mut BitReader) -> std::result::Result<CharacterSummary, BitError> {
    let id = r.read_u64()?;
    let name = r.read_wide_string()?;
    let sex = r.read_bits(2)? as u8;
    let race = r.read_bits(5)? as u8;
    let class = r.read_bits(5)? as u8;
    let faction = r.read_bits(32)? as u32;
    let level = r.read_bits(32)? as u32;

    // Two ItemVisual lists: displayed appearance first, then equipped gear.
    let appearance = read_item_visuals(r)?;
    let gear = read_item_visuals(r)?;

    let world_id = r.read_bits(15)? as u32;
    let world_zone_id = r.read_bits(15)? as u32;
    let realm_id = r.read_bits(14)? as u32;

    // position(3), yaw, pitch.
    let position = [r.read_f32()?, r.read_f32()?, r.read_f32()?];
    let yaw = r.read_f32()?;
    let pitch = r.read_f32()?;
    let path = r.read_bits(3)? as u8;
    let is_locked = r.read_bits(1)? != 0;
    let requires_rename = r.read_bits(1)? != 0;
    let _gear_mask = r.read_bits(32)?;

    // Customization: a 4-bit count, then that many u32 labels and u32 values.
    let label_count = r.read_bits(4)? as usize;
    let mut labels = Vec::with_capacity(label_count);
    for _ in 0..label_count {
        labels.push(r.read_bits(32)? as u32);
    }
    let mut customization = Vec::with_capacity(label_count);
    for label in labels {
        customization.push((label, r.read_bits(32)? as u32));
    }

    // Body bone-scale sliders: u32 count of f32.
    let bone_count = counted(r)? as usize;
    let mut bones = Vec::with_capacity(bone_count);
    for _ in 0..bone_count {
        bones.push(r.read_f32()?);
    }
    let last_logged_out_days = r.read_f32()?;

    Ok(CharacterSummary {
        id,
        name,
        sex,
        race,
        class,
        faction,
        level,
        appearance,
        gear,
        world_id,
        world_zone_id,
        realm_id,
        position,
        yaw,
        pitch,
        path,
        is_locked,
        requires_rename,
        customization,
        bones,
        last_logged_out_days,
    })
}

fn counted(r: &mut BitReader) -> std::result::Result<u64, BitError> {
    let n = r.read_bits(32)?;
    if n > MAX_REASONABLE {
        return Err(BitError::Eof);
    }
    Ok(n)
}

/// Read a counted list of `ItemVisual`s (slot 7, display 15, colour 14, dye 32).
fn read_item_visuals(r: &mut BitReader) -> std::result::Result<Vec<ItemVisual>, BitError> {
    let count = counted(r)? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(ItemVisual {
            slot: r.read_bits(7)? as u16,
            display_id: r.read_bits(15)? as u32,
            colour_set_id: r.read_bits(14)? as u32,
            dye_data: r.read_bits(32)? as u32,
        });
    }
    Ok(out)
}

/// Decoded `ServerHello` (opcode 0x0003) — the server's bit-packed greeting.
/// Only the fields useful for validation/logging are kept.
#[derive(Debug, Clone)]
pub struct ServerHello {
    pub auth_version: u32,
    pub realm_id: u32,
    pub realm_group_id: u32,
    pub connection_type: u8,
    pub auth_message: u32,
}

impl ServerHello {
    /// Parse the continuous bit stream the server sends (see
    /// `Connection.send_server_hello` in the emulator).
    pub fn decode(payload: &[u8]) -> std::result::Result<Self, BitError> {
        let mut r = BitReader::new(payload);
        let auth_version = r.read_bits(32)? as u32;
        let realm_id = r.read_bits(32)? as u32;
        let realm_group_id = r.read_bits(32)? as u32;
        let _realm_group_enum = r.read_bits(32)?;
        let _startup_time = r.read_bits(64)?;
        let _listen_port = r.read_bits(16)?;
        let connection_type = r.read_bits(5)? as u8;
        let auth_message = r.read_bits(32)? as u32;
        Ok(ServerHello { auth_version, realm_id, realm_group_id, connection_type, auth_message })
    }
}

/// Decoded `ServerChangeWorld` (opcode 0x00AD): the world to load and where the
/// player stands in it. The server names no files; the client resolves the id
/// through `DB\World.tbl` (see `WORLD_LOADING.md`).
///
/// Wire layout from the emulator (bezgelor `packets/world/server_world_enter.ex`,
/// NexusForever `ServerChangeWorld`): world id in 15 bits, then position x/y/z,
/// yaw and pitch as f32s continuing the bit stream (no byte alignment). The
/// client handler (`FUN_1403b6de0`) receives it as `{u32 world_id, f32 x, f32 y,
/// f32 z, …}`. The 15-bit width matches the character list's world id, which
/// is verified against the live server.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ServerChangeWorld {
    /// `World.tbl` row id.
    pub world_id: u32,
    pub position: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
}

impl ServerChangeWorld {
    pub fn decode(payload: &[u8]) -> std::result::Result<Self, BitError> {
        let mut r = BitReader::new(payload);
        let world_id = r.read_bits(15)? as u32;
        let position = [r.read_f32()?, r.read_f32()?, r.read_f32()?];
        let yaw = r.read_f32()?;
        let pitch = r.read_f32()?;
        Ok(ServerChangeWorld { world_id, position, yaw, pitch })
    }

    /// The emulator's encoding, for tests and tools.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = BitWriter::new();
        w.write_bits(self.world_id as u64, 15);
        for v in [self.position[0], self.position[1], self.position[2], self.yaw, self.pitch] {
            w.write_bits(v.to_bits() as u64, 32);
        }
        w.into_bytes()
    }
}

/// Build the payload of an encrypted-wrapper frame (`ServerAuthEncrypted`,
/// `ServerRealmEncrypted` or `ClientEncrypted`): `[u32 size][encrypted]`, where
/// `size = encrypted.len() + 4` and the encrypted body is `[u16 opcode][payload]`.
pub fn wrap_encrypted(crypt: &PacketCrypt, inner_opcode: u16, payload: &[u8]) -> Vec<u8> {
    let mut inner = BitWriter::new();
    inner.write_bits(inner_opcode as u64, 16);
    inner.write_bytes(payload);
    let encrypted = crypt.encrypt(&inner.into_bytes());

    let mut out = BitWriter::new();
    out.write_u32((encrypted.len() + 4) as u32);
    out.write_bytes(&encrypted);
    out.into_bytes()
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum EnvelopeError {
    #[error("encrypted wrapper too short")]
    TooShort,
    #[error("declared size {declared} exceeds {available} available bytes")]
    BadSize { declared: usize, available: usize },
    #[error("decrypted packet has no opcode")]
    NoOpcode,
}

/// Decrypt an encrypted-wrapper payload and return `(inner_opcode, inner_payload)`.
pub fn unwrap_encrypted(
    crypt: &PacketCrypt,
    wrapper_payload: &[u8],
) -> std::result::Result<(u16, Vec<u8>), EnvelopeError> {
    if wrapper_payload.len() < 4 {
        return Err(EnvelopeError::TooShort);
    }
    let size = u32::from_le_bytes([
        wrapper_payload[0],
        wrapper_payload[1],
        wrapper_payload[2],
        wrapper_payload[3],
    ]) as usize;
    // `size` includes its own 4-byte field; the encrypted body is size - 4.
    let enc_len = size.checked_sub(4).ok_or(EnvelopeError::TooShort)?;
    let rest = &wrapper_payload[4..];
    if rest.len() < enc_len {
        return Err(EnvelopeError::BadSize { declared: enc_len, available: rest.len() });
    }
    let decrypted = crypt.decrypt(&rest[..enc_len]);
    if decrypted.len() < 2 {
        return Err(EnvelopeError::NoOpcode);
    }
    let opcode = u16::from_le_bytes([decrypted[0], decrypted[1]]);
    Ok((opcode, decrypted[2..].to_vec()))
}

/// Convert an STS game-token GUID string (`"e88d09e6-eced-85e4-d577-13cb1b2ea955"`)
/// into the 16 raw bytes the client sends to the realm server in
/// [`ClientHelloAuth::game_token`]. This is .NET `Guid.ToByteArray()` ordering:
/// the first three hyphen-groups are byte-reversed (little-endian), the last two
/// are kept as-is.
pub fn game_token_from_guid(guid: &str) -> Option<[u8; 16]> {
    let groups: Vec<&str> = guid.trim().split('-').collect();
    if groups.len() != 5 {
        return None;
    }
    let expect = [8, 4, 4, 4, 12];
    let mut bytes: Vec<u8> = Vec::with_capacity(16);
    for (i, g) in groups.iter().enumerate() {
        if g.len() != expect[i] {
            return None;
        }
        let mut group_bytes = hex_to_bytes(g)?;
        if i < 3 {
            group_bytes.reverse(); // little-endian for the first three groups
        }
        bytes.extend_from_slice(&group_bytes);
    }
    bytes.try_into().ok()
}

fn hex_to_bytes(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypt::key_from_auth_build;

    #[test]
    fn guid_to_token_bytes_dotnet_order() {
        // 00112233-4455-6677-8899-aabbccddeeff
        let t = game_token_from_guid("00112233-4455-6677-8899-aabbccddeeff").unwrap();
        assert_eq!(
            t,
            [
                0x33, 0x22, 0x11, 0x00, // group 1 reversed
                0x55, 0x44, // group 2 reversed
                0x77, 0x66, // group 3 reversed
                0x88, 0x99, // group 4 as-is
                0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, // group 5 as-is
            ]
        );
    }

    #[test]
    fn guid_rejects_malformed() {
        assert!(game_token_from_guid("not-a-guid").is_none());
        assert!(game_token_from_guid("00112233-4455-6677-8899-aabbccddee").is_none());
    }

    #[test]
    fn client_hello_realm_layout() {
        let hello = ClientHelloRealm::new(0x12345678, [0xABu8; 16], "a@b.com");
        let body = hello.encode();
        assert_eq!(&body[0..4], &0x12345678u32.to_le_bytes());
        assert_eq!(&body[4..20], &[0xABu8; 16]);
        assert_eq!(&body[20..28], &0u64.to_le_bytes()); // unused
    }

    #[test]
    fn server_realm_info_decodes() {
        // address 127.0.0.1 (be), port 24000, key, account, name.
        let mut w = BitWriter::new();
        w.write_u32(u32::from_be_bytes([127, 0, 0, 1]));
        w.write_u16(24000);
        w.write_bytes(&[5u8; 16]);
        w.write_u32(42);
        w.write_wide_string("Nexus");
        let bytes = w.into_bytes();

        let info = ServerRealmInfo::decode(&bytes).unwrap();
        assert_eq!(info.address_ipv4(), "127.0.0.1");
        assert_eq!(info.port, 24000);
        assert_eq!(info.session_key, [5u8; 16]);
        assert_eq!(info.account_id, 42);
        assert_eq!(info.realm_name, "Nexus");
    }

    #[test]
    fn character_list_roundtrips() {
        // Build one character exactly as the server's write_character does, then
        // parse it back and confirm the summary fields.
        let mut w = BitWriter::new();
        w.write_bits(5, 64); // server_time
        w.write_bits(1, 32); // character count
        // --- character ---
        w.write_bits(777, 64); // id
        w.write_wide_string("Aurora"); // name
        w.write_bits(1, 2); // sex = female
        w.write_bits(4, 5); // race = aurin
        w.write_bits(3, 5); // class = esper
        w.write_bits(167, 32); // faction
        w.write_bits(30, 32); // level
        w.write_bits(0, 32); // appearance count
        w.write_bits(0, 32); // gear count
        w.write_bits(426, 15); // world id
        w.write_bits(50, 15); // world zone id
        w.write_bits(1, 14); // realm id
        for _ in 0..5 { w.write_bits(0, 32); } // pos/yaw/pitch (f32 bits)
        w.write_bits(2, 3); // path
        w.write_bits(0, 1); // is_locked
        w.write_bits(0, 1); // requires_rename
        w.write_bits(0xFFFF_FFFF, 32); // gear mask
        w.write_bits(0, 4); // label count
        w.write_bits(0, 32); // bone count
        w.write_bits(0, 32); // last_logged_out_days (f32 bits = 0.0)
        let bytes = w.into_bytes();

        let chars = parse_character_list(&bytes).unwrap();
        assert_eq!(chars.len(), 1);
        let c = &chars[0];
        assert_eq!(c.id, 777);
        assert_eq!(c.name, "Aurora");
        assert_eq!(c.sex, 1);
        assert_eq!(c.race, 4);
        assert_eq!(c.class, 3);
        assert_eq!(c.level, 30);
        assert_eq!(c.world_id, 426);
    }

    #[test]
    fn hello_is_byte_aligned_and_starts_with_build() {
        let hello = ClientHelloAuth::new("player@example.com", [0u8; 16]);
        let body = hello.encode();
        // build (16042) as the first LE u32.
        assert_eq!(&body[0..4], &16042u32.to_le_bytes());
        // crypt key integer 0x1588 as the next LE u64.
        assert_eq!(&body[4..12], &0x1588u64.to_le_bytes());
    }

    #[test]
    fn encrypted_envelope_roundtrips() {
        let crypt = PacketCrypt::new(key_from_auth_build());
        let payload = b"\x01\x02\x03\x04payload";
        let wrapped = wrap_encrypted(&crypt, 0x0591, payload);
        let (op, inner) = unwrap_encrypted(&crypt, &wrapped).unwrap();
        assert_eq!(op, 0x0591);
        assert_eq!(inner, payload);
    }

    #[test]
    fn server_hello_decodes_known_constants() {
        // Reconstruct the emulator's ServerHello and confirm the bit order.
        let mut w = BitWriter::new();
        w.write_bits(16042, 32); // auth_version
        w.write_bits(1, 32); // realm_id
        w.write_bits(21, 32); // realm_group_id
        w.write_bits(0, 32); // realm_group_enum
        w.write_bits(0, 64); // startup_time
        w.write_bits(0, 16); // listen_port
        w.write_bits(3, 5); // connection_type (auth)
        w.write_bits(0x97998A0, 32); // auth_message
        let bytes = w.into_bytes();

        let hello = ServerHello::decode(&bytes).unwrap();
        assert_eq!(hello.auth_version, 16042);
        assert_eq!(hello.realm_group_id, 21);
        assert_eq!(hello.connection_type, 3);
        assert_eq!(hello.auth_message, 0x97998A0);
    }

    #[test]
    fn server_change_world_bit_layout() {
        // Hand-packed: 15-bit world id 51 (Map\Eastern), then the f32s
        // straight on from bit 15, as the emulator writes them.
        let mut w = BitWriter::new();
        w.write_bits(51, 15);
        for v in [-3830.5f32, -886.25, -5370.0, 1.5, 0.0] {
            w.write_bits(v.to_bits() as u64, 32);
        }
        let bytes = w.into_bytes();
        // 15 + 5*32 = 175 bits -> 22 bytes.
        assert_eq!(bytes.len(), 22);

        let m = ServerChangeWorld::decode(&bytes).unwrap();
        assert_eq!(m.world_id, 51);
        assert_eq!(m.position, [-3830.5, -886.25, -5370.0]);
        assert_eq!(m.yaw, 1.5);
        assert_eq!(m.pitch, 0.0);
        assert_eq!(m.encode(), bytes);

        assert!(ServerChangeWorld::decode(&bytes[..21]).is_err());
    }
}
