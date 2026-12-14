// @generated from the protocol specs in spec/ -- do not edit.
// Provenance: the spec files and client functions cited on each item.

#![allow(unused_imports)]

use crate::bits::{BitReader, BitWriter};
use crate::error::{DecodeError, EncodeError};
use crate::wstring::{FixedWString, WString};
use crate::Wire;
use crate::half::F16;

/// Tagged union `PublicEventObjectiveState.extra`, selected by `PublicEventObjectiveState.extra_type` (the variant's tag is written in its place).
///
/// the subclass payload (reader table 0x140c1edc8); 0 for a standard objective
#[derive(Debug, Clone, PartialEq)]
pub enum PublicEventObjectiveExtra {
    /// Tag 0.
    Byte(PublicEventObjectiveByte),
    /// Tag 1.
    OwningTeamId(CommandU32),
    /// Tag 2.
    U32B(CommandU32),
    /// Tag 3.
    VirtualDepotItems(PublicEventObjectiveCustomStats),
}

impl Default for PublicEventObjectiveExtra {
    fn default() -> Self {
        Self::Byte(Default::default())
    }
}

impl PublicEventObjectiveExtra {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<PublicEventObjectiveByte as Wire>::MIN_BITS, <CommandU32 as Wire>::MIN_BITS, <CommandU32 as Wire>::MIN_BITS, <PublicEventObjectiveCustomStats as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 4] = ["Byte", "OwningTeamId", "U32B", "VirtualDepotItems"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 4] = [0, 1, 2, 3];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::Byte(_) => 0,
            Self::OwningTeamId(_) => 1,
            Self::U32B(_) => 2,
            Self::VirtualDepotItems(_) => 3,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Byte(_) => "Byte",
            Self::OwningTeamId(_) => "OwningTeamId",
            Self::U32B(_) => "U32B",
            Self::VirtualDepotItems(_) => "VirtualDepotItems",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::Byte(b) => b.encode(w),
            Self::OwningTeamId(b) => b.encode(w),
            Self::U32B(b) => b.encode(w),
            Self::VirtualDepotItems(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::Byte(PublicEventObjectiveByte::decode(r)?),
            1 => Self::OwningTeamId(CommandU32::decode(r)?),
            2 => Self::U32B(CommandU32::decode(r)?),
            3 => Self::VirtualDepotItems(PublicEventObjectiveCustomStats::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Tagged union `StoreOfferItem.target`, selected by `StoreOfferItem.item_type` (the variant's tag is written in its place).
///
#[derive(Debug, Clone, PartialEq)]
pub enum StoreOfferItemTarget {
    /// Tag 0.
    GameItem(StoreOfferItemGameItem),
    /// Tag 1.
    Subscription(StoreOfferItemSubscription),
    /// Tag 2.
    Unknown2(StoreOfferItemInt),
}

impl Default for StoreOfferItemTarget {
    fn default() -> Self {
        Self::GameItem(Default::default())
    }
}

impl StoreOfferItemTarget {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<StoreOfferItemGameItem as Wire>::MIN_BITS, <StoreOfferItemSubscription as Wire>::MIN_BITS, <StoreOfferItemInt as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 3] = ["GameItem", "Subscription", "Unknown2"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 3] = [0, 1, 2];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::GameItem(_) => 0,
            Self::Subscription(_) => 1,
            Self::Unknown2(_) => 2,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::GameItem(_) => "GameItem",
            Self::Subscription(_) => "Subscription",
            Self::Unknown2(_) => "Unknown2",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::GameItem(b) => b.encode(w),
            Self::Subscription(b) => b.encode(w),
            Self::Unknown2(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::GameItem(StoreOfferItemGameItem::decode(r)?),
            1 => Self::Subscription(StoreOfferItemSubscription::decode(r)?),
            2 => Self::Unknown2(StoreOfferItemInt::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Tagged union `EntityCommand.body`, selected by `EntityCommand.type` (the variant's tag is written in its place).
///
/// the body struct selected by `type` in the table below: the codec calls `table[type]` (readers at 0x140c1f070, writers at 0x140c1ef80, size functions at 0x140c1ee90; 30 entries each)
#[derive(Debug, Clone, PartialEq)]
pub enum EntityCommandBody {
    /// Tag 0.
    SetTime(CommandU32),
    /// Tag 1.
    SetPlatform(CommandU32),
    /// Tag 2.
    SetPosition(CommandVector),
    /// Tag 3.
    SetPositionKeys(CommandVectorKeys),
    /// Tag 4.
    SetPositionPath(CommandPositionPath),
    /// Tag 5.
    SetPosition5(CommandPosition5),
    /// Tag 6.
    SetPosition6(CommandPosition6),
    /// Tag 7.
    SetPosition7(CommandPosition7),
    /// Tag 8.
    SetVelocity(CommandHalfVector),
    /// Tag 9.
    SetVelocityKeys(CommandHalfVectorKeys),
    /// Tag 10.
    SetVelocityDefaults(CommandFlag),
    /// Tag 11.
    SetMove(CommandHalfVector),
    /// Tag 12.
    SetMoveKeys(CommandHalfVectorKeys),
    /// Tag 13.
    SetMoveDefaults(CommandFlag),
    /// Tag 14.
    SetRotation(CommandVector),
    /// Tag 15.
    SetRotationKeys(CommandVectorKeys),
    /// Tag 16.
    SetRotation16(CommandRotation16),
    /// Tag 17.
    SetRotation17(CommandRotation17),
    /// Tag 18.
    SetRotationUnit(CommandRotationUnit),
    /// Tag 19.
    SetRotation19(CommandVector),
    /// Tag 20.
    SetRotation20(CommandRotation20),
    /// Tag 21.
    SetRotationDefaults(CommandFlag),
    /// Tag 22.
    SetScale(CommandHalf),
    /// Tag 23.
    SetScaleKeys(CommandHalfKeys),
    /// Tag 24.
    SetState(CommandU32),
    /// Tag 25.
    SetStateKeys(CommandU32Keys),
    /// Tag 26.
    SetStateDefault(CommandFlag),
    /// Tag 27.
    SetMode(CommandU32),
    /// Tag 28.
    SetModeKeys(CommandU32Keys),
    /// Tag 29.
    SetModeDefault(CommandFlag),
}

impl Default for EntityCommandBody {
    fn default() -> Self {
        Self::SetTime(Default::default())
    }
}

impl EntityCommandBody {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<CommandU32 as Wire>::MIN_BITS, <CommandU32 as Wire>::MIN_BITS, <CommandVector as Wire>::MIN_BITS, <CommandVectorKeys as Wire>::MIN_BITS, <CommandPositionPath as Wire>::MIN_BITS, <CommandPosition5 as Wire>::MIN_BITS, <CommandPosition6 as Wire>::MIN_BITS, <CommandPosition7 as Wire>::MIN_BITS, <CommandHalfVector as Wire>::MIN_BITS, <CommandHalfVectorKeys as Wire>::MIN_BITS, <CommandFlag as Wire>::MIN_BITS, <CommandHalfVector as Wire>::MIN_BITS, <CommandHalfVectorKeys as Wire>::MIN_BITS, <CommandFlag as Wire>::MIN_BITS, <CommandVector as Wire>::MIN_BITS, <CommandVectorKeys as Wire>::MIN_BITS, <CommandRotation16 as Wire>::MIN_BITS, <CommandRotation17 as Wire>::MIN_BITS, <CommandRotationUnit as Wire>::MIN_BITS, <CommandVector as Wire>::MIN_BITS, <CommandRotation20 as Wire>::MIN_BITS, <CommandFlag as Wire>::MIN_BITS, <CommandHalf as Wire>::MIN_BITS, <CommandHalfKeys as Wire>::MIN_BITS, <CommandU32 as Wire>::MIN_BITS, <CommandU32Keys as Wire>::MIN_BITS, <CommandFlag as Wire>::MIN_BITS, <CommandU32 as Wire>::MIN_BITS, <CommandU32Keys as Wire>::MIN_BITS, <CommandFlag as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 30] = ["SetTime", "SetPlatform", "SetPosition", "SetPositionKeys", "SetPositionPath", "SetPosition5", "SetPosition6", "SetPosition7", "SetVelocity", "SetVelocityKeys", "SetVelocityDefaults", "SetMove", "SetMoveKeys", "SetMoveDefaults", "SetRotation", "SetRotationKeys", "SetRotation16", "SetRotation17", "SetRotationUnit", "SetRotation19", "SetRotation20", "SetRotationDefaults", "SetScale", "SetScaleKeys", "SetState", "SetStateKeys", "SetStateDefault", "SetMode", "SetModeKeys", "SetModeDefault"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 30] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::SetTime(_) => 0,
            Self::SetPlatform(_) => 1,
            Self::SetPosition(_) => 2,
            Self::SetPositionKeys(_) => 3,
            Self::SetPositionPath(_) => 4,
            Self::SetPosition5(_) => 5,
            Self::SetPosition6(_) => 6,
            Self::SetPosition7(_) => 7,
            Self::SetVelocity(_) => 8,
            Self::SetVelocityKeys(_) => 9,
            Self::SetVelocityDefaults(_) => 10,
            Self::SetMove(_) => 11,
            Self::SetMoveKeys(_) => 12,
            Self::SetMoveDefaults(_) => 13,
            Self::SetRotation(_) => 14,
            Self::SetRotationKeys(_) => 15,
            Self::SetRotation16(_) => 16,
            Self::SetRotation17(_) => 17,
            Self::SetRotationUnit(_) => 18,
            Self::SetRotation19(_) => 19,
            Self::SetRotation20(_) => 20,
            Self::SetRotationDefaults(_) => 21,
            Self::SetScale(_) => 22,
            Self::SetScaleKeys(_) => 23,
            Self::SetState(_) => 24,
            Self::SetStateKeys(_) => 25,
            Self::SetStateDefault(_) => 26,
            Self::SetMode(_) => 27,
            Self::SetModeKeys(_) => 28,
            Self::SetModeDefault(_) => 29,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::SetTime(_) => "SetTime",
            Self::SetPlatform(_) => "SetPlatform",
            Self::SetPosition(_) => "SetPosition",
            Self::SetPositionKeys(_) => "SetPositionKeys",
            Self::SetPositionPath(_) => "SetPositionPath",
            Self::SetPosition5(_) => "SetPosition5",
            Self::SetPosition6(_) => "SetPosition6",
            Self::SetPosition7(_) => "SetPosition7",
            Self::SetVelocity(_) => "SetVelocity",
            Self::SetVelocityKeys(_) => "SetVelocityKeys",
            Self::SetVelocityDefaults(_) => "SetVelocityDefaults",
            Self::SetMove(_) => "SetMove",
            Self::SetMoveKeys(_) => "SetMoveKeys",
            Self::SetMoveDefaults(_) => "SetMoveDefaults",
            Self::SetRotation(_) => "SetRotation",
            Self::SetRotationKeys(_) => "SetRotationKeys",
            Self::SetRotation16(_) => "SetRotation16",
            Self::SetRotation17(_) => "SetRotation17",
            Self::SetRotationUnit(_) => "SetRotationUnit",
            Self::SetRotation19(_) => "SetRotation19",
            Self::SetRotation20(_) => "SetRotation20",
            Self::SetRotationDefaults(_) => "SetRotationDefaults",
            Self::SetScale(_) => "SetScale",
            Self::SetScaleKeys(_) => "SetScaleKeys",
            Self::SetState(_) => "SetState",
            Self::SetStateKeys(_) => "SetStateKeys",
            Self::SetStateDefault(_) => "SetStateDefault",
            Self::SetMode(_) => "SetMode",
            Self::SetModeKeys(_) => "SetModeKeys",
            Self::SetModeDefault(_) => "SetModeDefault",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::SetTime(b) => b.encode(w),
            Self::SetPlatform(b) => b.encode(w),
            Self::SetPosition(b) => b.encode(w),
            Self::SetPositionKeys(b) => b.encode(w),
            Self::SetPositionPath(b) => b.encode(w),
            Self::SetPosition5(b) => b.encode(w),
            Self::SetPosition6(b) => b.encode(w),
            Self::SetPosition7(b) => b.encode(w),
            Self::SetVelocity(b) => b.encode(w),
            Self::SetVelocityKeys(b) => b.encode(w),
            Self::SetVelocityDefaults(b) => b.encode(w),
            Self::SetMove(b) => b.encode(w),
            Self::SetMoveKeys(b) => b.encode(w),
            Self::SetMoveDefaults(b) => b.encode(w),
            Self::SetRotation(b) => b.encode(w),
            Self::SetRotationKeys(b) => b.encode(w),
            Self::SetRotation16(b) => b.encode(w),
            Self::SetRotation17(b) => b.encode(w),
            Self::SetRotationUnit(b) => b.encode(w),
            Self::SetRotation19(b) => b.encode(w),
            Self::SetRotation20(b) => b.encode(w),
            Self::SetRotationDefaults(b) => b.encode(w),
            Self::SetScale(b) => b.encode(w),
            Self::SetScaleKeys(b) => b.encode(w),
            Self::SetState(b) => b.encode(w),
            Self::SetStateKeys(b) => b.encode(w),
            Self::SetStateDefault(b) => b.encode(w),
            Self::SetMode(b) => b.encode(w),
            Self::SetModeKeys(b) => b.encode(w),
            Self::SetModeDefault(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::SetTime(CommandU32::decode(r)?),
            1 => Self::SetPlatform(CommandU32::decode(r)?),
            2 => Self::SetPosition(CommandVector::decode(r)?),
            3 => Self::SetPositionKeys(CommandVectorKeys::decode(r)?),
            4 => Self::SetPositionPath(CommandPositionPath::decode(r)?),
            5 => Self::SetPosition5(CommandPosition5::decode(r)?),
            6 => Self::SetPosition6(CommandPosition6::decode(r)?),
            7 => Self::SetPosition7(CommandPosition7::decode(r)?),
            8 => Self::SetVelocity(CommandHalfVector::decode(r)?),
            9 => Self::SetVelocityKeys(CommandHalfVectorKeys::decode(r)?),
            10 => Self::SetVelocityDefaults(CommandFlag::decode(r)?),
            11 => Self::SetMove(CommandHalfVector::decode(r)?),
            12 => Self::SetMoveKeys(CommandHalfVectorKeys::decode(r)?),
            13 => Self::SetMoveDefaults(CommandFlag::decode(r)?),
            14 => Self::SetRotation(CommandVector::decode(r)?),
            15 => Self::SetRotationKeys(CommandVectorKeys::decode(r)?),
            16 => Self::SetRotation16(CommandRotation16::decode(r)?),
            17 => Self::SetRotation17(CommandRotation17::decode(r)?),
            18 => Self::SetRotationUnit(CommandRotationUnit::decode(r)?),
            19 => Self::SetRotation19(CommandVector::decode(r)?),
            20 => Self::SetRotation20(CommandRotation20::decode(r)?),
            21 => Self::SetRotationDefaults(CommandFlag::decode(r)?),
            22 => Self::SetScale(CommandHalf::decode(r)?),
            23 => Self::SetScaleKeys(CommandHalfKeys::decode(r)?),
            24 => Self::SetState(CommandU32::decode(r)?),
            25 => Self::SetStateKeys(CommandU32Keys::decode(r)?),
            26 => Self::SetStateDefault(CommandFlag::decode(r)?),
            27 => Self::SetMode(CommandU32::decode(r)?),
            28 => Self::SetModeKeys(CommandU32Keys::decode(r)?),
            29 => Self::SetModeDefault(CommandFlag::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Tagged union `SpellEffectInfo.body`, selected by `SpellEffectInfo.body_type` (the variant's tag is written in its place).
///
/// chosen by `body_type` (reader table 0x140c1eb88)
#[derive(Debug, Clone, PartialEq)]
pub enum SpellEffectBody {
    /// Tag 0.
    None(SpellEffectFlag),
    /// Tag 1.
    Damage(DamageDescription),
}

impl Default for SpellEffectBody {
    fn default() -> Self {
        Self::None(Default::default())
    }
}

impl SpellEffectBody {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<SpellEffectFlag as Wire>::MIN_BITS, <DamageDescription as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 2] = ["None", "Damage"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 2] = [0, 1];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::None(_) => 0,
            Self::Damage(_) => 1,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::None(_) => "None",
            Self::Damage(_) => "Damage",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::None(b) => b.encode(w),
            Self::Damage(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::None(SpellEffectFlag::decode(r)?),
            1 => Self::Damage(DamageDescription::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Tagged union `LuaEventParam.value`, selected by `LuaEventParam.type` (the variant's tag is written in its place).
///
/// chosen by `type` (reader table 0x140c1eb98)
#[derive(Debug, Clone, PartialEq)]
pub enum LuaEventValue {
    /// Tag 0.
    Int(LuaEventInt),
    /// Tag 1.
    String(LuaEventString),
    /// Tag 2.
    Unit(LuaEventUnit),
    /// Tag 3.
    Bool(LuaEventBool),
    /// Tag 4.
    Object(LuaEventObject),
    /// Tag 5.
    Quest(LuaEventQuest),
}

impl Default for LuaEventValue {
    fn default() -> Self {
        Self::Int(Default::default())
    }
}

impl LuaEventValue {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<LuaEventInt as Wire>::MIN_BITS, <LuaEventString as Wire>::MIN_BITS, <LuaEventUnit as Wire>::MIN_BITS, <LuaEventBool as Wire>::MIN_BITS, <LuaEventObject as Wire>::MIN_BITS, <LuaEventQuest as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 6] = ["Int", "String", "Unit", "Bool", "Object", "Quest"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 6] = [0, 1, 2, 3, 4, 5];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::Int(_) => 0,
            Self::String(_) => 1,
            Self::Unit(_) => 2,
            Self::Bool(_) => 3,
            Self::Object(_) => 4,
            Self::Quest(_) => 5,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Int(_) => "Int",
            Self::String(_) => "String",
            Self::Unit(_) => "Unit",
            Self::Bool(_) => "Bool",
            Self::Object(_) => "Object",
            Self::Quest(_) => "Quest",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::Int(b) => b.encode(w),
            Self::String(b) => b.encode(w),
            Self::Unit(b) => b.encode(w),
            Self::Bool(b) => b.encode(w),
            Self::Object(b) => b.encode(w),
            Self::Quest(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::Int(LuaEventInt::decode(r)?),
            1 => Self::String(LuaEventString::decode(r)?),
            2 => Self::Unit(LuaEventUnit::decode(r)?),
            3 => Self::Bool(LuaEventBool::decode(r)?),
            4 => Self::Object(LuaEventObject::decode(r)?),
            5 => Self::Quest(LuaEventQuest::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Tagged union `ChatFormat.body`, selected by `ChatFormat.type` (the variant's tag is written in its place).
///
/// chosen by `type`
#[derive(Debug, Clone, PartialEq)]
pub enum ChatFormatBody {
    /// Tag 0.
    Unknown0(ChatFormatFlag),
    /// Tag 1.
    Alien(ChatFormatU32),
    /// Tag 2.
    RolePlay(ChatFormatFlag),
    /// Tag 3.
    Unknown3(ChatFormatFlag),
    /// Tag 4.
    ItemId(ChatFormatItemId),
    /// Tag 5.
    QuestId(ChatFormatQuestId),
    /// Tag 6.
    ArchiveArticle(ChatFormatArticleId),
    /// Tag 7.
    Profanity(ChatFormatU32),
    /// Tag 8.
    ItemFull(ChatFormatItem),
    /// Tag 9.
    ItemGuid(ChatFormatItemGuid),
    /// Tag 10.
    NavPoint(ChatFormatNavPoint),
    /// Tag 11.
    Unknown11(ChatFormatU32),
}

impl Default for ChatFormatBody {
    fn default() -> Self {
        Self::Unknown0(Default::default())
    }
}

impl ChatFormatBody {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<ChatFormatFlag as Wire>::MIN_BITS, <ChatFormatU32 as Wire>::MIN_BITS, <ChatFormatFlag as Wire>::MIN_BITS, <ChatFormatFlag as Wire>::MIN_BITS, <ChatFormatItemId as Wire>::MIN_BITS, <ChatFormatQuestId as Wire>::MIN_BITS, <ChatFormatArticleId as Wire>::MIN_BITS, <ChatFormatU32 as Wire>::MIN_BITS, <ChatFormatItem as Wire>::MIN_BITS, <ChatFormatItemGuid as Wire>::MIN_BITS, <ChatFormatNavPoint as Wire>::MIN_BITS, <ChatFormatU32 as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 12] = ["Unknown0", "Alien", "RolePlay", "Unknown3", "ItemId", "QuestId", "ArchiveArticle", "Profanity", "ItemFull", "ItemGuid", "NavPoint", "Unknown11"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::Unknown0(_) => 0,
            Self::Alien(_) => 1,
            Self::RolePlay(_) => 2,
            Self::Unknown3(_) => 3,
            Self::ItemId(_) => 4,
            Self::QuestId(_) => 5,
            Self::ArchiveArticle(_) => 6,
            Self::Profanity(_) => 7,
            Self::ItemFull(_) => 8,
            Self::ItemGuid(_) => 9,
            Self::NavPoint(_) => 10,
            Self::Unknown11(_) => 11,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Unknown0(_) => "Unknown0",
            Self::Alien(_) => "Alien",
            Self::RolePlay(_) => "RolePlay",
            Self::Unknown3(_) => "Unknown3",
            Self::ItemId(_) => "ItemId",
            Self::QuestId(_) => "QuestId",
            Self::ArchiveArticle(_) => "ArchiveArticle",
            Self::Profanity(_) => "Profanity",
            Self::ItemFull(_) => "ItemFull",
            Self::ItemGuid(_) => "ItemGuid",
            Self::NavPoint(_) => "NavPoint",
            Self::Unknown11(_) => "Unknown11",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::Unknown0(b) => b.encode(w),
            Self::Alien(b) => b.encode(w),
            Self::RolePlay(b) => b.encode(w),
            Self::Unknown3(b) => b.encode(w),
            Self::ItemId(b) => b.encode(w),
            Self::QuestId(b) => b.encode(w),
            Self::ArchiveArticle(b) => b.encode(w),
            Self::Profanity(b) => b.encode(w),
            Self::ItemFull(b) => b.encode(w),
            Self::ItemGuid(b) => b.encode(w),
            Self::NavPoint(b) => b.encode(w),
            Self::Unknown11(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::Unknown0(ChatFormatFlag::decode(r)?),
            1 => Self::Alien(ChatFormatU32::decode(r)?),
            2 => Self::RolePlay(ChatFormatFlag::decode(r)?),
            3 => Self::Unknown3(ChatFormatFlag::decode(r)?),
            4 => Self::ItemId(ChatFormatItemId::decode(r)?),
            5 => Self::QuestId(ChatFormatQuestId::decode(r)?),
            6 => Self::ArchiveArticle(ChatFormatArticleId::decode(r)?),
            7 => Self::Profanity(ChatFormatU32::decode(r)?),
            8 => Self::ItemFull(ChatFormatItem::decode(r)?),
            9 => Self::ItemGuid(ChatFormatItemGuid::decode(r)?),
            10 => Self::NavPoint(ChatFormatNavPoint::decode(r)?),
            11 => Self::Unknown11(ChatFormatU32::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Tagged union `LocalizedArg.body`, selected by `LocalizedArg.type` (the variant's tag is written in its place).
///
/// chosen by `type`
#[derive(Debug, Clone, PartialEq)]
pub enum LocalizedArgBody {
    /// Tag 0.
    Creature(LocalizedArgCreature),
    /// Tag 1.
    String(LocalizedArgString),
    /// Tag 2.
    TextId(LocalizedArgTextId),
    /// Tag 3.
    Character(LocalizedArgCharacter),
    /// Tag 4.
    Unit(LocalizedArgUnit),
    /// Tag 5.
    LocalPlayer(LocalizedArgPlayer),
}

impl Default for LocalizedArgBody {
    fn default() -> Self {
        Self::Creature(Default::default())
    }
}

impl LocalizedArgBody {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<LocalizedArgCreature as Wire>::MIN_BITS, <LocalizedArgString as Wire>::MIN_BITS, <LocalizedArgTextId as Wire>::MIN_BITS, <LocalizedArgCharacter as Wire>::MIN_BITS, <LocalizedArgUnit as Wire>::MIN_BITS, <LocalizedArgPlayer as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 6] = ["Creature", "String", "TextId", "Character", "Unit", "LocalPlayer"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 6] = [0, 1, 2, 3, 4, 5];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::Creature(_) => 0,
            Self::String(_) => 1,
            Self::TextId(_) => 2,
            Self::Character(_) => 3,
            Self::Unit(_) => 4,
            Self::LocalPlayer(_) => 5,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Creature(_) => "Creature",
            Self::String(_) => "String",
            Self::TextId(_) => "TextId",
            Self::Character(_) => "Character",
            Self::Unit(_) => "Unit",
            Self::LocalPlayer(_) => "LocalPlayer",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::Creature(b) => b.encode(w),
            Self::String(b) => b.encode(w),
            Self::TextId(b) => b.encode(w),
            Self::Character(b) => b.encode(w),
            Self::Unit(b) => b.encode(w),
            Self::LocalPlayer(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::Creature(LocalizedArgCreature::decode(r)?),
            1 => Self::String(LocalizedArgString::decode(r)?),
            2 => Self::TextId(LocalizedArgTextId::decode(r)?),
            3 => Self::Character(LocalizedArgCharacter::decode(r)?),
            4 => Self::Unit(LocalizedArgUnit::decode(r)?),
            5 => Self::LocalPlayer(LocalizedArgPlayer::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Tagged union `AsciiString.body`, selected by `AsciiString.long_form` (the variant's tag is written in its place).
///
/// length and bytes
#[derive(Debug, Clone, PartialEq)]
pub enum AsciiStringBody {
    /// Tag 0.
    Short(AsciiStringShort),
    /// Tag 1.
    Long(AsciiStringLong),
}

impl Default for AsciiStringBody {
    fn default() -> Self {
        Self::Short(Default::default())
    }
}

impl AsciiStringBody {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<AsciiStringShort as Wire>::MIN_BITS, <AsciiStringLong as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 2] = ["Short", "Long"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 2] = [0, 1];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::Short(_) => 0,
            Self::Long(_) => 1,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Short(_) => "Short",
            Self::Long(_) => "Long",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::Short(b) => b.encode(w),
            Self::Long(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::Short(AsciiStringShort::decode(r)?),
            1 => Self::Long(AsciiStringLong::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Tagged union `RegisterUnitEntries88.body`, selected by `RegisterUnitEntries88.tag` (the variant's tag is written in its place).
///
#[derive(Debug, Clone, PartialEq)]
pub enum RegisterUnitEntries88Body {
    /// Tag 0.
    Tag0(RegisterUnitEntries88Tag0),
    /// Tag 1.
    Tag1(RegisterUnitEntries88Tag1),
    /// Tag 2.
    Tag2(RegisterUnitEntries88Tag2),
}

impl Default for RegisterUnitEntries88Body {
    fn default() -> Self {
        Self::Tag0(Default::default())
    }
}

impl RegisterUnitEntries88Body {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<RegisterUnitEntries88Tag0 as Wire>::MIN_BITS, <RegisterUnitEntries88Tag1 as Wire>::MIN_BITS, <RegisterUnitEntries88Tag2 as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 3] = ["Tag0", "Tag1", "Tag2"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 3] = [0, 1, 2];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::Tag0(_) => 0,
            Self::Tag1(_) => 1,
            Self::Tag2(_) => 2,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Tag0(_) => "Tag0",
            Self::Tag1(_) => "Tag1",
            Self::Tag2(_) => "Tag2",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::Tag0(b) => b.encode(w),
            Self::Tag1(b) => b.encode(w),
            Self::Tag2(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::Tag0(RegisterUnitEntries88Tag0::decode(r)?),
            1 => Self::Tag1(RegisterUnitEntries88Tag1::decode(r)?),
            2 => Self::Tag2(RegisterUnitEntries88Tag2::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Tagged union `RegisterUnitRecord94890.body_4`, selected by `RegisterUnitRecord94890.tag_4` (the variant's tag is written in its place).
///
/// tag 0: one bit; tag 1 calls FUN_1400946c0 (not traced: a decode error here); other tags are rejected by the client
#[derive(Debug, Clone, PartialEq)]
pub enum RegisterUnitRecord94890Body {
    /// Tag 0.
    Bit(RegisterUnitBit),
}

impl Default for RegisterUnitRecord94890Body {
    fn default() -> Self {
        Self::Bit(Default::default())
    }
}

impl RegisterUnitRecord94890Body {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<RegisterUnitBit as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 1] = ["Bit"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 1] = [0];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::Bit(_) => 0,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Bit(_) => "Bit",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::Bit(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::Bit(RegisterUnitBit::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Tagged union `CombatLog.body`, selected by `CombatLog.type` (the variant's tag is written in its place).
///
/// the body struct selected by `type` in the table below: the reader calls `table[type]` (0x140c1e870) with the destination message+8
#[derive(Debug, Clone, PartialEq)]
pub enum CombatLogBody {
    /// Tag 0.
    Absorption(CombatLogAmount),
    /// Tag 1.
    CCState(CombatLogCCState),
    /// Tag 2.
    CCStateBreak(CombatLogCCStateBreak),
    /// Tag 3.
    Damage(CombatLogDamage),
    /// Tag 4.
    DamageShields(CombatLogDamage),
    /// Tag 5.
    Reflect(CombatLogReflect),
    /// Tag 6.
    MultiHit(CombatLogDamage),
    /// Tag 7.
    MultiHitShields(CombatLogDamage),
    /// Tag 8.
    FallingDamage(CombatLogFallingDamage),
    /// Tag 9.
    LifeSteal(CombatLogLifeSteal),
    /// Tag 10.
    DelayDeath(CombatLogSpellHeader),
    /// Tag 11.
    Dispel(CombatLogDispel),
    /// Tag 12.
    Heal(CombatLogHeal),
    /// Tag 13.
    MultiHeal(CombatLogHeal),
    /// Tag 14.
    ModifyInterruptArmor(CombatLogAmount),
    /// Tag 15.
    Transference(CombatLogTransference),
    /// Tag 16.
    VitalModifier(CombatLogVitalModifier),
    /// Tag 17.
    Deflect(CombatLogFlag),
    /// Tag 18.
    Immunity(CombatLogSpellHeader),
    /// Tag 19.
    Interrupted(CombatLogInterrupted),
    /// Tag 20.
    KillStreak(CombatLogKillStreak),
    /// Tag 21.
    KillPvp(CombatLogSpellHeader),
    /// Tag 22.
    Death(CombatLogUnit),
    /// Tag 23.
    Resurrect(CombatLogUnit),
    /// Tag 24.
    Stealth(CombatLogStealth),
    /// Tag 25.
    Mount(CombatLogFlag),
    /// Tag 26.
    Pet(CombatLogPet),
    /// Tag 27.
    Experience(CombatLogExperience),
    /// Tag 28.
    Modifying(CombatLogModifying),
    /// Tag 29.
    DurabilityLoss(CombatLogDurabilityLoss),
    /// Tag 30.
    ItemDestroyed(CombatLogItem),
    /// Tag 31.
    ActionSetChanged(CombatLogUnit),
    /// Tag 32.
    BuildSwitch(CombatLogBuildSwitch),
    /// Tag 33.
    Datacube(CombatLogDatacube),
    /// Tag 34.
    Unused34(CombatLogUnit),
    /// Tag 35.
    HealingAbsorption(CombatLogAmount),
}

impl Default for CombatLogBody {
    fn default() -> Self {
        Self::Absorption(Default::default())
    }
}

impl CombatLogBody {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<CombatLogAmount as Wire>::MIN_BITS, <CombatLogCCState as Wire>::MIN_BITS, <CombatLogCCStateBreak as Wire>::MIN_BITS, <CombatLogDamage as Wire>::MIN_BITS, <CombatLogDamage as Wire>::MIN_BITS, <CombatLogReflect as Wire>::MIN_BITS, <CombatLogDamage as Wire>::MIN_BITS, <CombatLogDamage as Wire>::MIN_BITS, <CombatLogFallingDamage as Wire>::MIN_BITS, <CombatLogLifeSteal as Wire>::MIN_BITS, <CombatLogSpellHeader as Wire>::MIN_BITS, <CombatLogDispel as Wire>::MIN_BITS, <CombatLogHeal as Wire>::MIN_BITS, <CombatLogHeal as Wire>::MIN_BITS, <CombatLogAmount as Wire>::MIN_BITS, <CombatLogTransference as Wire>::MIN_BITS, <CombatLogVitalModifier as Wire>::MIN_BITS, <CombatLogFlag as Wire>::MIN_BITS, <CombatLogSpellHeader as Wire>::MIN_BITS, <CombatLogInterrupted as Wire>::MIN_BITS, <CombatLogKillStreak as Wire>::MIN_BITS, <CombatLogSpellHeader as Wire>::MIN_BITS, <CombatLogUnit as Wire>::MIN_BITS, <CombatLogUnit as Wire>::MIN_BITS, <CombatLogStealth as Wire>::MIN_BITS, <CombatLogFlag as Wire>::MIN_BITS, <CombatLogPet as Wire>::MIN_BITS, <CombatLogExperience as Wire>::MIN_BITS, <CombatLogModifying as Wire>::MIN_BITS, <CombatLogDurabilityLoss as Wire>::MIN_BITS, <CombatLogItem as Wire>::MIN_BITS, <CombatLogUnit as Wire>::MIN_BITS, <CombatLogBuildSwitch as Wire>::MIN_BITS, <CombatLogDatacube as Wire>::MIN_BITS, <CombatLogUnit as Wire>::MIN_BITS, <CombatLogAmount as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 36] = ["Absorption", "CCState", "CCStateBreak", "Damage", "DamageShields", "Reflect", "MultiHit", "MultiHitShields", "FallingDamage", "LifeSteal", "DelayDeath", "Dispel", "Heal", "MultiHeal", "ModifyInterruptArmor", "Transference", "VitalModifier", "Deflect", "Immunity", "Interrupted", "KillStreak", "KillPvp", "Death", "Resurrect", "Stealth", "Mount", "Pet", "Experience", "Modifying", "DurabilityLoss", "ItemDestroyed", "ActionSetChanged", "BuildSwitch", "Datacube", "Unused34", "HealingAbsorption"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 36] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::Absorption(_) => 0,
            Self::CCState(_) => 1,
            Self::CCStateBreak(_) => 2,
            Self::Damage(_) => 3,
            Self::DamageShields(_) => 4,
            Self::Reflect(_) => 5,
            Self::MultiHit(_) => 6,
            Self::MultiHitShields(_) => 7,
            Self::FallingDamage(_) => 8,
            Self::LifeSteal(_) => 9,
            Self::DelayDeath(_) => 10,
            Self::Dispel(_) => 11,
            Self::Heal(_) => 12,
            Self::MultiHeal(_) => 13,
            Self::ModifyInterruptArmor(_) => 14,
            Self::Transference(_) => 15,
            Self::VitalModifier(_) => 16,
            Self::Deflect(_) => 17,
            Self::Immunity(_) => 18,
            Self::Interrupted(_) => 19,
            Self::KillStreak(_) => 20,
            Self::KillPvp(_) => 21,
            Self::Death(_) => 22,
            Self::Resurrect(_) => 23,
            Self::Stealth(_) => 24,
            Self::Mount(_) => 25,
            Self::Pet(_) => 26,
            Self::Experience(_) => 27,
            Self::Modifying(_) => 28,
            Self::DurabilityLoss(_) => 29,
            Self::ItemDestroyed(_) => 30,
            Self::ActionSetChanged(_) => 31,
            Self::BuildSwitch(_) => 32,
            Self::Datacube(_) => 33,
            Self::Unused34(_) => 34,
            Self::HealingAbsorption(_) => 35,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Absorption(_) => "Absorption",
            Self::CCState(_) => "CCState",
            Self::CCStateBreak(_) => "CCStateBreak",
            Self::Damage(_) => "Damage",
            Self::DamageShields(_) => "DamageShields",
            Self::Reflect(_) => "Reflect",
            Self::MultiHit(_) => "MultiHit",
            Self::MultiHitShields(_) => "MultiHitShields",
            Self::FallingDamage(_) => "FallingDamage",
            Self::LifeSteal(_) => "LifeSteal",
            Self::DelayDeath(_) => "DelayDeath",
            Self::Dispel(_) => "Dispel",
            Self::Heal(_) => "Heal",
            Self::MultiHeal(_) => "MultiHeal",
            Self::ModifyInterruptArmor(_) => "ModifyInterruptArmor",
            Self::Transference(_) => "Transference",
            Self::VitalModifier(_) => "VitalModifier",
            Self::Deflect(_) => "Deflect",
            Self::Immunity(_) => "Immunity",
            Self::Interrupted(_) => "Interrupted",
            Self::KillStreak(_) => "KillStreak",
            Self::KillPvp(_) => "KillPvp",
            Self::Death(_) => "Death",
            Self::Resurrect(_) => "Resurrect",
            Self::Stealth(_) => "Stealth",
            Self::Mount(_) => "Mount",
            Self::Pet(_) => "Pet",
            Self::Experience(_) => "Experience",
            Self::Modifying(_) => "Modifying",
            Self::DurabilityLoss(_) => "DurabilityLoss",
            Self::ItemDestroyed(_) => "ItemDestroyed",
            Self::ActionSetChanged(_) => "ActionSetChanged",
            Self::BuildSwitch(_) => "BuildSwitch",
            Self::Datacube(_) => "Datacube",
            Self::Unused34(_) => "Unused34",
            Self::HealingAbsorption(_) => "HealingAbsorption",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::Absorption(b) => b.encode(w),
            Self::CCState(b) => b.encode(w),
            Self::CCStateBreak(b) => b.encode(w),
            Self::Damage(b) => b.encode(w),
            Self::DamageShields(b) => b.encode(w),
            Self::Reflect(b) => b.encode(w),
            Self::MultiHit(b) => b.encode(w),
            Self::MultiHitShields(b) => b.encode(w),
            Self::FallingDamage(b) => b.encode(w),
            Self::LifeSteal(b) => b.encode(w),
            Self::DelayDeath(b) => b.encode(w),
            Self::Dispel(b) => b.encode(w),
            Self::Heal(b) => b.encode(w),
            Self::MultiHeal(b) => b.encode(w),
            Self::ModifyInterruptArmor(b) => b.encode(w),
            Self::Transference(b) => b.encode(w),
            Self::VitalModifier(b) => b.encode(w),
            Self::Deflect(b) => b.encode(w),
            Self::Immunity(b) => b.encode(w),
            Self::Interrupted(b) => b.encode(w),
            Self::KillStreak(b) => b.encode(w),
            Self::KillPvp(b) => b.encode(w),
            Self::Death(b) => b.encode(w),
            Self::Resurrect(b) => b.encode(w),
            Self::Stealth(b) => b.encode(w),
            Self::Mount(b) => b.encode(w),
            Self::Pet(b) => b.encode(w),
            Self::Experience(b) => b.encode(w),
            Self::Modifying(b) => b.encode(w),
            Self::DurabilityLoss(b) => b.encode(w),
            Self::ItemDestroyed(b) => b.encode(w),
            Self::ActionSetChanged(b) => b.encode(w),
            Self::BuildSwitch(b) => b.encode(w),
            Self::Datacube(b) => b.encode(w),
            Self::Unused34(b) => b.encode(w),
            Self::HealingAbsorption(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::Absorption(CombatLogAmount::decode(r)?),
            1 => Self::CCState(CombatLogCCState::decode(r)?),
            2 => Self::CCStateBreak(CombatLogCCStateBreak::decode(r)?),
            3 => Self::Damage(CombatLogDamage::decode(r)?),
            4 => Self::DamageShields(CombatLogDamage::decode(r)?),
            5 => Self::Reflect(CombatLogReflect::decode(r)?),
            6 => Self::MultiHit(CombatLogDamage::decode(r)?),
            7 => Self::MultiHitShields(CombatLogDamage::decode(r)?),
            8 => Self::FallingDamage(CombatLogFallingDamage::decode(r)?),
            9 => Self::LifeSteal(CombatLogLifeSteal::decode(r)?),
            10 => Self::DelayDeath(CombatLogSpellHeader::decode(r)?),
            11 => Self::Dispel(CombatLogDispel::decode(r)?),
            12 => Self::Heal(CombatLogHeal::decode(r)?),
            13 => Self::MultiHeal(CombatLogHeal::decode(r)?),
            14 => Self::ModifyInterruptArmor(CombatLogAmount::decode(r)?),
            15 => Self::Transference(CombatLogTransference::decode(r)?),
            16 => Self::VitalModifier(CombatLogVitalModifier::decode(r)?),
            17 => Self::Deflect(CombatLogFlag::decode(r)?),
            18 => Self::Immunity(CombatLogSpellHeader::decode(r)?),
            19 => Self::Interrupted(CombatLogInterrupted::decode(r)?),
            20 => Self::KillStreak(CombatLogKillStreak::decode(r)?),
            21 => Self::KillPvp(CombatLogSpellHeader::decode(r)?),
            22 => Self::Death(CombatLogUnit::decode(r)?),
            23 => Self::Resurrect(CombatLogUnit::decode(r)?),
            24 => Self::Stealth(CombatLogStealth::decode(r)?),
            25 => Self::Mount(CombatLogFlag::decode(r)?),
            26 => Self::Pet(CombatLogPet::decode(r)?),
            27 => Self::Experience(CombatLogExperience::decode(r)?),
            28 => Self::Modifying(CombatLogModifying::decode(r)?),
            29 => Self::DurabilityLoss(CombatLogDurabilityLoss::decode(r)?),
            30 => Self::ItemDestroyed(CombatLogItem::decode(r)?),
            31 => Self::ActionSetChanged(CombatLogUnit::decode(r)?),
            32 => Self::BuildSwitch(CombatLogBuildSwitch::decode(r)?),
            33 => Self::Datacube(CombatLogDatacube::decode(r)?),
            34 => Self::Unused34(CombatLogUnit::decode(r)?),
            35 => Self::HealingAbsorption(CombatLogAmount::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Tagged union `RegisterWorldUnit.kind_body_08`, selected by `RegisterWorldUnit.unit_kind` (the variant's tag is written in its place).
///
/// Kind-specific reader output. Only the kinds the spec gives a body for; any other kind is a decode error
#[derive(Debug, Clone, PartialEq)]
pub enum RegisterUnitKindBody {
    /// Tag 0.
    NonPlayer(RegisterUnitCreature),
    /// Tag 1.
    Chest(RegisterUnitRecordOnly),
    /// Tag 2.
    Destructible(RegisterUnitRecordOnly),
    /// Tag 3.
    Vehicle(RegisterUnitVehicle),
    /// Tag 4.
    Door(RegisterUnitRecordOnly),
    /// Tag 5.
    Harvest(RegisterUnitRecordOnly),
    /// Tag 6.
    Corpse(RegisterUnitRecordOnly),
    /// Tag 7.
    Mount(RegisterUnitMount),
    /// Tag 8.
    Collectible(RegisterUnitCreature),
    /// Tag 9.
    Taxi(RegisterUnitVehicle),
    /// Tag 10.
    Simple(RegisterUnitCreature),
    /// Tag 11.
    Platform(RegisterUnitCreature),
    /// Tag 12.
    Mailbox(RegisterUnitRecordOnly),
    /// Tag 13.
    Turret(RegisterUnitCreature),
    /// Tag 14.
    InstancePortal(RegisterUnitPortal),
    /// Tag 15.
    Plug(RegisterUnitPlug),
    /// Tag 18.
    PinataLoot(RegisterUnitPinataLoot),
    /// Tag 19.
    BindPoint(RegisterUnitRecordOnly),
    /// Tag 20.
    PlayerCandidate(RegisterUnitKind20),
    /// Tag 24.
    ScanBot(RegisterUnitScanBot),
    /// Tag 30.
    DestructibleDoor(RegisterUnitRecordOnly),
    /// Tag 32.
    SimpleCollidable(RegisterUnitCreature),
}

impl Default for RegisterUnitKindBody {
    fn default() -> Self {
        Self::NonPlayer(Default::default())
    }
}

impl RegisterUnitKindBody {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<RegisterUnitCreature as Wire>::MIN_BITS, <RegisterUnitRecordOnly as Wire>::MIN_BITS, <RegisterUnitRecordOnly as Wire>::MIN_BITS, <RegisterUnitVehicle as Wire>::MIN_BITS, <RegisterUnitRecordOnly as Wire>::MIN_BITS, <RegisterUnitRecordOnly as Wire>::MIN_BITS, <RegisterUnitRecordOnly as Wire>::MIN_BITS, <RegisterUnitMount as Wire>::MIN_BITS, <RegisterUnitCreature as Wire>::MIN_BITS, <RegisterUnitVehicle as Wire>::MIN_BITS, <RegisterUnitCreature as Wire>::MIN_BITS, <RegisterUnitCreature as Wire>::MIN_BITS, <RegisterUnitRecordOnly as Wire>::MIN_BITS, <RegisterUnitCreature as Wire>::MIN_BITS, <RegisterUnitPortal as Wire>::MIN_BITS, <RegisterUnitPlug as Wire>::MIN_BITS, <RegisterUnitPinataLoot as Wire>::MIN_BITS, <RegisterUnitRecordOnly as Wire>::MIN_BITS, <RegisterUnitKind20 as Wire>::MIN_BITS, <RegisterUnitScanBot as Wire>::MIN_BITS, <RegisterUnitRecordOnly as Wire>::MIN_BITS, <RegisterUnitCreature as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 22] = ["NonPlayer", "Chest", "Destructible", "Vehicle", "Door", "Harvest", "Corpse", "Mount", "Collectible", "Taxi", "Simple", "Platform", "Mailbox", "Turret", "InstancePortal", "Plug", "PinataLoot", "BindPoint", "PlayerCandidate", "ScanBot", "DestructibleDoor", "SimpleCollidable"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 22] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 18, 19, 20, 24, 30, 32];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::NonPlayer(_) => 0,
            Self::Chest(_) => 1,
            Self::Destructible(_) => 2,
            Self::Vehicle(_) => 3,
            Self::Door(_) => 4,
            Self::Harvest(_) => 5,
            Self::Corpse(_) => 6,
            Self::Mount(_) => 7,
            Self::Collectible(_) => 8,
            Self::Taxi(_) => 9,
            Self::Simple(_) => 10,
            Self::Platform(_) => 11,
            Self::Mailbox(_) => 12,
            Self::Turret(_) => 13,
            Self::InstancePortal(_) => 14,
            Self::Plug(_) => 15,
            Self::PinataLoot(_) => 18,
            Self::BindPoint(_) => 19,
            Self::PlayerCandidate(_) => 20,
            Self::ScanBot(_) => 24,
            Self::DestructibleDoor(_) => 30,
            Self::SimpleCollidable(_) => 32,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::NonPlayer(_) => "NonPlayer",
            Self::Chest(_) => "Chest",
            Self::Destructible(_) => "Destructible",
            Self::Vehicle(_) => "Vehicle",
            Self::Door(_) => "Door",
            Self::Harvest(_) => "Harvest",
            Self::Corpse(_) => "Corpse",
            Self::Mount(_) => "Mount",
            Self::Collectible(_) => "Collectible",
            Self::Taxi(_) => "Taxi",
            Self::Simple(_) => "Simple",
            Self::Platform(_) => "Platform",
            Self::Mailbox(_) => "Mailbox",
            Self::Turret(_) => "Turret",
            Self::InstancePortal(_) => "InstancePortal",
            Self::Plug(_) => "Plug",
            Self::PinataLoot(_) => "PinataLoot",
            Self::BindPoint(_) => "BindPoint",
            Self::PlayerCandidate(_) => "PlayerCandidate",
            Self::ScanBot(_) => "ScanBot",
            Self::DestructibleDoor(_) => "DestructibleDoor",
            Self::SimpleCollidable(_) => "SimpleCollidable",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::NonPlayer(b) => b.encode(w),
            Self::Chest(b) => b.encode(w),
            Self::Destructible(b) => b.encode(w),
            Self::Vehicle(b) => b.encode(w),
            Self::Door(b) => b.encode(w),
            Self::Harvest(b) => b.encode(w),
            Self::Corpse(b) => b.encode(w),
            Self::Mount(b) => b.encode(w),
            Self::Collectible(b) => b.encode(w),
            Self::Taxi(b) => b.encode(w),
            Self::Simple(b) => b.encode(w),
            Self::Platform(b) => b.encode(w),
            Self::Mailbox(b) => b.encode(w),
            Self::Turret(b) => b.encode(w),
            Self::InstancePortal(b) => b.encode(w),
            Self::Plug(b) => b.encode(w),
            Self::PinataLoot(b) => b.encode(w),
            Self::BindPoint(b) => b.encode(w),
            Self::PlayerCandidate(b) => b.encode(w),
            Self::ScanBot(b) => b.encode(w),
            Self::DestructibleDoor(b) => b.encode(w),
            Self::SimpleCollidable(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::NonPlayer(RegisterUnitCreature::decode(r)?),
            1 => Self::Chest(RegisterUnitRecordOnly::decode(r)?),
            2 => Self::Destructible(RegisterUnitRecordOnly::decode(r)?),
            3 => Self::Vehicle(RegisterUnitVehicle::decode(r)?),
            4 => Self::Door(RegisterUnitRecordOnly::decode(r)?),
            5 => Self::Harvest(RegisterUnitRecordOnly::decode(r)?),
            6 => Self::Corpse(RegisterUnitRecordOnly::decode(r)?),
            7 => Self::Mount(RegisterUnitMount::decode(r)?),
            8 => Self::Collectible(RegisterUnitCreature::decode(r)?),
            9 => Self::Taxi(RegisterUnitVehicle::decode(r)?),
            10 => Self::Simple(RegisterUnitCreature::decode(r)?),
            11 => Self::Platform(RegisterUnitCreature::decode(r)?),
            12 => Self::Mailbox(RegisterUnitRecordOnly::decode(r)?),
            13 => Self::Turret(RegisterUnitCreature::decode(r)?),
            14 => Self::InstancePortal(RegisterUnitPortal::decode(r)?),
            15 => Self::Plug(RegisterUnitPlug::decode(r)?),
            18 => Self::PinataLoot(RegisterUnitPinataLoot::decode(r)?),
            19 => Self::BindPoint(RegisterUnitRecordOnly::decode(r)?),
            20 => Self::PlayerCandidate(RegisterUnitKind20::decode(r)?),
            24 => Self::ScanBot(RegisterUnitScanBot::decode(r)?),
            30 => Self::DestructibleDoor(RegisterUnitRecordOnly::decode(r)?),
            32 => Self::SimpleCollidable(RegisterUnitCreature::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Tagged union `RegisterWorldUnit.variant_e8`, selected by `RegisterWorldUnit.variant_e8_tag` (the variant's tag is written in its place).
///
/// Tag 0 or 1, codec table at `0x140c1eb78`
#[derive(Debug, Clone, PartialEq)]
pub enum RegisterUnitVariantE8 {
    /// Tag 0.
    Bit(RegisterUnitBit),
    /// Tag 1.
    Tag1(RegisterUnitVariantE8Tag1),
}

impl Default for RegisterUnitVariantE8 {
    fn default() -> Self {
        Self::Bit(Default::default())
    }
}

impl RegisterUnitVariantE8 {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<RegisterUnitBit as Wire>::MIN_BITS, <RegisterUnitVariantE8Tag1 as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 2] = ["Bit", "Tag1"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 2] = [0, 1];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::Bit(_) => 0,
            Self::Tag1(_) => 1,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Bit(_) => "Bit",
            Self::Tag1(_) => "Tag1",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::Bit(b) => b.encode(w),
            Self::Tag1(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::Bit(RegisterUnitBit::decode(r)?),
            1 => Self::Tag1(RegisterUnitVariantE8Tag1::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Tagged union `RegisterWorldUnit.variant_f0`, selected by `RegisterWorldUnit.variant_f0_tag` (the variant's tag is written in its place).
///
/// Tag 0 or 1, codec table at `0x140c1eb68`
#[derive(Debug, Clone, PartialEq)]
pub enum RegisterUnitVariantF0 {
    /// Tag 0.
    Bit(RegisterUnitBit),
    /// Tag 1.
    Tag1(RegisterUnitVariantF0Tag1),
}

impl Default for RegisterUnitVariantF0 {
    fn default() -> Self {
        Self::Bit(Default::default())
    }
}

impl RegisterUnitVariantF0 {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<RegisterUnitBit as Wire>::MIN_BITS, <RegisterUnitVariantF0Tag1 as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 2] = ["Bit", "Tag1"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 2] = [0, 1];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::Bit(_) => 0,
            Self::Tag1(_) => 1,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Bit(_) => "Bit",
            Self::Tag1(_) => "Tag1",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::Bit(b) => b.encode(w),
            Self::Tag1(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::Bit(RegisterUnitBit::decode(r)?),
            1 => Self::Tag1(RegisterUnitVariantF0Tag1::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Tagged union `RegisterWorldUnit.variant_108`, selected by `RegisterWorldUnit.variant_108_tag` (the variant's tag is written in its place).
///
/// Tag 0 or 1, codec table at `0x140c1eb58`
#[derive(Debug, Clone, PartialEq)]
pub enum RegisterUnitVariant108 {
    /// Tag 0.
    Bit(RegisterUnitBit),
    /// Tag 1.
    Tag1(RegisterUnitVariant108Tag1),
}

impl Default for RegisterUnitVariant108 {
    fn default() -> Self {
        Self::Bit(Default::default())
    }
}

impl RegisterUnitVariant108 {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<RegisterUnitBit as Wire>::MIN_BITS, <RegisterUnitVariant108Tag1 as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 2] = ["Bit", "Tag1"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 2] = [0, 1];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::Bit(_) => 0,
            Self::Tag1(_) => 1,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Bit(_) => "Bit",
            Self::Tag1(_) => "Tag1",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::Bit(b) => b.encode(w),
            Self::Tag1(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::Bit(RegisterUnitBit::decode(r)?),
            1 => Self::Tag1(RegisterUnitVariant108Tag1::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Nested structure ChallengeEntry.
///
/// read FUN_1400aa930 / write FUN_1400aa550, fixed 598 bits (in-memory 0x60): one challenge runtime state record in 0x00C7 ChallengeStateList (copied into DAT_140c65948+0x30 by FUN_14048ded0)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChallengeEntry {
    /// Challenge.tbl row ID (+0x00, Challenges:GetId)
    /// Wire: 14 bits.
    pub challenge_id: u16,
    /// Challenge.challengeTypeEnum (+0x04, 0..7, indexes active slot mgr+0x68+8*type; type 5 coerced to 4 only in Lua getter FUN_140685170)
    /// Wire: 4 bits.
    pub challenge_type: u8,
    /// dynamic Item2.tbl ID synthesized into a temporary VirtualItem when challengeTypeEnum == 5 and virtualItemIdDisplay == 0 (+0x08, FUN_14048d3d0)
    /// Wire: 32 bits.
    pub target_or_item_id: u32,
    /// 32-bit state word copied into runtime entry (+0x0c, unread on client)
    /// Wire: 32 bits.
    pub reserved_0c: u32,
    /// 32-bit state word copied into runtime entry (+0x10, unread on client)
    /// Wire: 32 bits.
    pub reserved_10: u32,
    /// discrete progress count (+0x14, Challenges:GetCurrentCount for non-percent/non-time-tiered)
    /// Wire: 32 bits.
    pub current_count: u32,
    /// current target tier count (+0x18, Challenges:GetTotalCount; > 1 check in FUN_14048f880)
    /// Wire: 32 bits.
    pub total_count: u32,
    /// multi-role progress word (+0x1c): time-tiered count when challengeFlags & 8; Combat overall percent 0..100 (*0.01f in FUN_14048f9f0) when type == 0 && (flags & 0x140) == 0 && total_count > 1; 32-bit checklist mask when type == 7
    /// Wire: 32 bits.
    pub progress_or_checklist_bits: u32,
    /// achieved tier during current run (+0x20, 0 = unearned, 1..3 = Bronze..Gold)
    /// Wire: 32 bits.
    pub current_tier: u32,
    /// highest achieved ChallengeTier (+0x24, 0..2 = Bronze..Gold or 0xffffffff if never completed)
    /// Wire: 32 bits.
    pub display_tier: u32,
    /// total completions (+0x28, updates ZoneCompletion category 2 via FUN_1404cf010)
    /// Wire: 32 bits.
    pub completion_count: u32,
    /// 1 when player is inside the challenge start/eligible area (+0x2c, FUN_14048d5a0)
    pub in_start_area: bool,
    /// 1 when challenge is currently running (+0x30, timer flag 0x2)
    pub is_activated: bool,
    /// 1 when challenge is on cooldown (+0x34, timer flag 0x4)
    pub is_in_cooldown: bool,
    /// 1 while out-of-area grace timer is running (+0x38, timer flag 0x8)
    pub left_area_flag: bool,
    /// active timer ms remaining (+0x3c; += now_ms on receipt)
    /// Wire: 32 bits.
    pub active_time_remaining_ms: u32,
    /// total challenge duration in ms (+0x40, GetDuration returns * 0.001f)
    /// Wire: 32 bits.
    pub duration_ms: u32,
    /// cooldown ms remaining (+0x44; += now_ms on receipt)
    /// Wire: 32 bits.
    pub cooldown_remaining_ms: u32,
    /// remaining activations before cooldown when challengeFlags & 0x10 is set (+0x48, FUN_140685ad0)
    /// Wire: 32 bits.
    pub remaining_charges: u32,
    /// out-of-area warning timer ms remaining (+0x4c; += now_ms on receipt)
    /// Wire: 32 bits.
    pub left_area_remaining_ms: u32,
    /// 32-bit state word copied into runtime entry (+0x50, unread on client)
    /// Wire: 32 bits.
    pub reserved_50: u32,
    /// 12 raw bytes (+0x54..+0x5f, FUN_140337160): three u32 tier goal counts copied into CChallengeDef+0x2c..+0x34 on first 0x00C7 receipt
    pub tier_goal_counts: [u32; 3],
}

impl Wire for ChallengeEntry {
    const MIN_BITS: usize = 14 + 4 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 1 + 1 + 1 + 1 + 32 + 32 + 32 + 32 + 32 + 32 + 3 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.challenge_id as u64, 14, "ChallengeEntry.challenge_id")?;
        w.write_uint(self.challenge_type as u64, 4, "ChallengeEntry.challenge_type")?;
        w.put(self.target_or_item_id as u64, 32);
        w.put(self.reserved_0c as u64, 32);
        w.put(self.reserved_10 as u64, 32);
        w.put(self.current_count as u64, 32);
        w.put(self.total_count as u64, 32);
        w.put(self.progress_or_checklist_bits as u64, 32);
        w.put(self.current_tier as u64, 32);
        w.put(self.display_tier as u64, 32);
        w.put(self.completion_count as u64, 32);
        w.write_bool(self.in_start_area);
        w.write_bool(self.is_activated);
        w.write_bool(self.is_in_cooldown);
        w.write_bool(self.left_area_flag);
        w.put(self.active_time_remaining_ms as u64, 32);
        w.put(self.duration_ms as u64, 32);
        w.put(self.cooldown_remaining_ms as u64, 32);
        w.put(self.remaining_charges as u64, 32);
        w.put(self.left_area_remaining_ms as u64, 32);
        w.put(self.reserved_50 as u64, 32);
        for e in self.tier_goal_counts.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_challenge_id = r.read_bits(14)? as u16;
        let f_challenge_type = r.read_bits(4)? as u8;
        let f_target_or_item_id = r.read_bits(32)? as u32;
        let f_reserved_0c = r.read_bits(32)? as u32;
        let f_reserved_10 = r.read_bits(32)? as u32;
        let f_current_count = r.read_bits(32)? as u32;
        let f_total_count = r.read_bits(32)? as u32;
        let f_progress_or_checklist_bits = r.read_bits(32)? as u32;
        let f_current_tier = r.read_bits(32)? as u32;
        let f_display_tier = r.read_bits(32)? as u32;
        let f_completion_count = r.read_bits(32)? as u32;
        let f_in_start_area = r.read_bool()?;
        let f_is_activated = r.read_bool()?;
        let f_is_in_cooldown = r.read_bool()?;
        let f_left_area_flag = r.read_bool()?;
        let f_active_time_remaining_ms = r.read_bits(32)? as u32;
        let f_duration_ms = r.read_bits(32)? as u32;
        let f_cooldown_remaining_ms = r.read_bits(32)? as u32;
        let f_remaining_charges = r.read_bits(32)? as u32;
        let f_left_area_remaining_ms = r.read_bits(32)? as u32;
        let f_reserved_50 = r.read_bits(32)? as u32;
        let f_tier_goal_counts = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { challenge_id: f_challenge_id, challenge_type: f_challenge_type, target_or_item_id: f_target_or_item_id, reserved_0c: f_reserved_0c, reserved_10: f_reserved_10, current_count: f_current_count, total_count: f_total_count, progress_or_checklist_bits: f_progress_or_checklist_bits, current_tier: f_current_tier, display_tier: f_display_tier, completion_count: f_completion_count, in_start_area: f_in_start_area, is_activated: f_is_activated, is_in_cooldown: f_is_in_cooldown, left_area_flag: f_left_area_flag, active_time_remaining_ms: f_active_time_remaining_ms, duration_ms: f_duration_ms, cooldown_remaining_ms: f_cooldown_remaining_ms, remaining_charges: f_remaining_charges, left_area_remaining_ms: f_left_area_remaining_ms, reserved_50: f_reserved_50, tier_goal_counts: f_tier_goal_counts })
    }
}

/// Nested structure RewardTrackEntry.
///
/// read FUN_14008fcb0 (in-memory 0x28): element of 0x07D3 RewardTracksSnapshot and body of 0x07CD RewardTrackEntryUpdate (applied to DAT_140c65a38 by FUN_1404d16d0)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardTrackEntry {
    /// RewardTrack.tbl row ID (+0x00, maxid = 40)
    /// Wire: 14 bits.
    pub reward_track_id: u16,
    /// current reward points accumulated on this track (+0x04, stored at track+0x24)
    /// Wire: 32 bits.
    pub progress_points: u32,
    /// bitmask of claimed milestone tiers (+0x08, bit 1<<milestone_idx, stored at track+0x20)
    /// Wire: 32 bits.
    pub claimed_reward_mask: u32,
    /// track completion count (+0x10, stored at track+0x28; checked > 0 by FUN_1404d1d50)
    /// Wire: 32 bits.
    pub completion_count: u32,
    /// raw block of reward_count x 4 bytes (FUN_140337160): RewardTrackRewards.tbl row IDs
    pub reward_ids: Vec<u32>,
    /// 1 if this track is the active track for its RewardTrack.rewardTrackTypeEnum (+0x20)
    pub is_active: bool,
}

impl Wire for RewardTrackEntry {
    const MIN_BITS: usize = 14 + 32 + 32 + 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.reward_track_id as u64, 14, "RewardTrackEntry.reward_track_id")?;
        w.put(self.progress_points as u64, 32);
        w.put(self.claimed_reward_mask as u64, 32);
        let n_reward_count = self.reward_ids.len();
        w.write_count(n_reward_count, 32, "RewardTrackEntry.reward_count")?;
        w.put(self.completion_count as u64, 32);
        for e in self.reward_ids.iter() {
            w.put(*e as u64, 32);
        }
        w.write_bool(self.is_active);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_reward_track_id = r.read_bits(14)? as u16;
        let f_progress_points = r.read_bits(32)? as u32;
        let f_claimed_reward_mask = r.read_bits(32)? as u32;
        let n_reward_count = r.read_count(32, 32, "RewardTrackEntry.reward_count")?;
        let f_completion_count = r.read_bits(32)? as u32;
        let mut f_reward_ids = Vec::with_capacity(n_reward_count);
        for _ in 0..n_reward_count { f_reward_ids.push(r.read_bits(32)? as u32); }
        let f_is_active = r.read_bool()?;
        Ok(Self { reward_track_id: f_reward_track_id, progress_points: f_progress_points, claimed_reward_mask: f_claimed_reward_mask, completion_count: f_completion_count, reward_ids: f_reward_ids, is_active: f_is_active })
    }
}

/// Nested structure CostumeRecord.
///
/// Client functions: read `FUN_1400a4390`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostumeRecord {
    /// Wire: 32 bits (signed).
    pub costume_index: i32,
    /// Wire: 32 bits.
    pub slot_visibility_mask: u32,
    /// Wire: 2 bits.
    pub costume_scope: u8,
    pub slot_item_ids: [u32; 7],
    pub slot_dyes_packed: [u32; 7],
}

impl Wire for CostumeRecord {
    const MIN_BITS: usize = 32 + 32 + 2 + 7 * (32) + 7 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_int(self.costume_index as i64, 32, "CostumeRecord.costume_index")?;
        w.put(self.slot_visibility_mask as u64, 32);
        w.write_uint(self.costume_scope as u64, 2, "CostumeRecord.costume_scope")?;
        for e in self.slot_item_ids.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.slot_dyes_packed.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_costume_index = r.read_int(32)? as i32;
        let f_slot_visibility_mask = r.read_bits(32)? as u32;
        let f_costume_scope = r.read_bits(2)? as u8;
        let f_slot_item_ids = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_slot_dyes_packed = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { costume_index: f_costume_index, slot_visibility_mask: f_slot_visibility_mask, costume_scope: f_costume_scope, slot_item_ids: f_slot_item_ids, slot_dyes_packed: f_slot_dyes_packed })
    }
}

/// Nested structure CostumeSlotEntry.
///
/// Client functions: write `FUN_1400a63a0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostumeSlotEntry {
    /// Wire: 18 bits.
    pub item_id: u32,
    pub dyes: [u32; 3],
}

impl Wire for CostumeSlotEntry {
    const MIN_BITS: usize = 18 + 3 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.item_id as u64, 18, "CostumeSlotEntry.item_id")?;
        for e in self.dyes.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_id = r.read_bits(18)? as u32;
        let f_dyes = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { item_id: f_item_id, dyes: f_dyes })
    }
}

/// Nested structure CharacterIdentity.
///
/// reader FUN_1400852f0 / writer FUN_140085170: the player unit's own pair (unit+0x1A0 14 bits, unit+0x1A8 u64); a group member's key, never an index
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterIdentity {
    /// unit+0x1A0
    /// Wire: 14 bits.
    pub realm_id: u16,
    /// unit+0x1A8
    /// Wire: 64 bits.
    pub character_id: u64,
}

impl Wire for CharacterIdentity {
    const MIN_BITS: usize = 14 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.realm_id as u64, 14, "CharacterIdentity.realm_id")?;
        w.put(self.character_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_realm_id = r.read_bits(14)? as u16;
        let f_character_id = r.read_bits(64)? as u64;
        Ok(Self { realm_id: f_realm_id, character_id: f_character_id })
    }
}

/// Nested structure GroupMemberShortStat.
///
/// FUN_1400823c0: one {u16, u8} record (meaning not traced)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMemberShortStat {
    /// Wire: 16 bits.
    pub value: u16,
    /// Wire: 8 bits.
    pub kind: u8,
}

impl Wire for GroupMemberShortStat {
    const MIN_BITS: usize = 16 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value as u64, 16);
        w.put(self.kind as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value = r.read_bits(16)? as u16;
        let f_kind = r.read_bits(8)? as u8;
        Ok(Self { value: f_value, kind: f_kind })
    }
}

/// Nested structure GroupMemberLocation.
///
/// FUN_1400a8bf0
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMemberLocation {
    /// Wire: 14 bits.
    pub realm_id: u16,
    /// Wire: 15 bits.
    pub world_id: u16,
    /// Wire: 32 bits.
    pub unknown_80: u32,
    /// Wire: 32 bits.
    pub unknown_88: u32,
}

impl Wire for GroupMemberLocation {
    const MIN_BITS: usize = 14 + 15 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.realm_id as u64, 14, "GroupMemberLocation.realm_id")?;
        w.write_uint(self.world_id as u64, 15, "GroupMemberLocation.world_id")?;
        w.put(self.unknown_80 as u64, 32);
        w.put(self.unknown_88 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_realm_id = r.read_bits(14)? as u16;
        let f_world_id = r.read_bits(15)? as u16;
        let f_unknown_80 = r.read_bits(32)? as u32;
        let f_unknown_88 = r.read_bits(32)? as u32;
        Ok(Self { realm_id: f_realm_id, world_id: f_world_id, unknown_80: f_unknown_80, unknown_88: f_unknown_88 })
    }
}

/// Nested structure GroupPrimeLevel.
///
/// FUN_1400ad150: {15 bits world id, u16 level}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupPrimeLevel {
    /// Wire: 15 bits.
    pub world_id: u16,
    /// Wire: 16 bits.
    pub level: u16,
}

impl Wire for GroupPrimeLevel {
    const MIN_BITS: usize = 15 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.world_id as u64, 15, "GroupPrimeLevel.world_id")?;
        w.put(self.level as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_world_id = r.read_bits(15)? as u16;
        let f_level = r.read_bits(16)? as u16;
        Ok(Self { world_id: f_world_id, level: f_level })
    }
}

/// Nested structure GroupMemberInfo.
///
/// FUN_140082420 (0xA8 in memory)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMemberInfo {
    pub name: WString,
    /// Wire: 14 bits.
    pub faction_id: u16,
    /// Wire: 14 bits.
    pub race_id: u16,
    /// Wire: 14 bits.
    pub class_id: u16,
    /// candidate: sex
    /// Wire: 2 bits.
    pub name_variant: u8,
    /// Wire: 7 bits.
    pub level: u8,
    /// not copied on add
    /// Wire: 7 bits.
    pub effective_level: u8,
    /// Wire: 3 bits.
    pub path: u8,
    /// Wire: 17 bits.
    pub unknown_20: u32,
    /// Wire: 16 bits.
    pub unknown_24: u16,
    pub unknown_26: [GroupMemberShortStat; 5],
    pub mentor: CharacterIdentity,
    /// Wire: 32 bits.
    pub unknown_50: u32,
    /// half floats; not applied on add
    pub stats: [u16; 12],
    pub location: GroupMemberLocation,
    pub in_group_instance: bool,
    /// Wire: 32 bits.
    pub unknown_94: u32,
    /// Wire: 32 bits.
    pub unknown_98: u32,
    pub prime_levels: Vec<GroupPrimeLevel>,
}

impl Wire for GroupMemberInfo {
    const MIN_BITS: usize = 8 + 14 + 14 + 14 + 2 + 7 + 7 + 3 + 17 + 16 + 5 * (<GroupMemberShortStat as Wire>::MIN_BITS) + <CharacterIdentity as Wire>::MIN_BITS + 32 + 12 * (16) + <GroupMemberLocation as Wire>::MIN_BITS + 1 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.name, "GroupMemberInfo.name")?;
        w.write_uint(self.faction_id as u64, 14, "GroupMemberInfo.faction_id")?;
        w.write_uint(self.race_id as u64, 14, "GroupMemberInfo.race_id")?;
        w.write_uint(self.class_id as u64, 14, "GroupMemberInfo.class_id")?;
        w.write_uint(self.name_variant as u64, 2, "GroupMemberInfo.name_variant")?;
        w.write_uint(self.level as u64, 7, "GroupMemberInfo.level")?;
        w.write_uint(self.effective_level as u64, 7, "GroupMemberInfo.effective_level")?;
        w.write_uint(self.path as u64, 3, "GroupMemberInfo.path")?;
        w.write_uint(self.unknown_20 as u64, 17, "GroupMemberInfo.unknown_20")?;
        w.put(self.unknown_24 as u64, 16);
        for e in self.unknown_26.iter() {
            (*e).encode(w)?;
        }
        self.mentor.encode(w)?;
        w.put(self.unknown_50 as u64, 32);
        for e in self.stats.iter() {
            w.put(*e as u64, 16);
        }
        self.location.encode(w)?;
        w.write_bool(self.in_group_instance);
        w.put(self.unknown_94 as u64, 32);
        w.put(self.unknown_98 as u64, 32);
        let n_prime_count = self.prime_levels.len();
        w.write_count(n_prime_count, 32, "GroupMemberInfo.prime_count")?;
        for e in self.prime_levels.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_name = r.read_wstring("GroupMemberInfo.name")?;
        let f_faction_id = r.read_bits(14)? as u16;
        let f_race_id = r.read_bits(14)? as u16;
        let f_class_id = r.read_bits(14)? as u16;
        let f_name_variant = r.read_bits(2)? as u8;
        let f_level = r.read_bits(7)? as u8;
        let f_effective_level = r.read_bits(7)? as u8;
        let f_path = r.read_bits(3)? as u8;
        let f_unknown_20 = r.read_bits(17)? as u32;
        let f_unknown_24 = r.read_bits(16)? as u16;
        let f_unknown_26 = [GroupMemberShortStat::decode(r)?, GroupMemberShortStat::decode(r)?, GroupMemberShortStat::decode(r)?, GroupMemberShortStat::decode(r)?, GroupMemberShortStat::decode(r)?];
        let f_mentor = CharacterIdentity::decode(r)?;
        let f_unknown_50 = r.read_bits(32)? as u32;
        let f_stats = [r.read_bits(16)? as u16, r.read_bits(16)? as u16, r.read_bits(16)? as u16, r.read_bits(16)? as u16, r.read_bits(16)? as u16, r.read_bits(16)? as u16, r.read_bits(16)? as u16, r.read_bits(16)? as u16, r.read_bits(16)? as u16, r.read_bits(16)? as u16, r.read_bits(16)? as u16, r.read_bits(16)? as u16];
        let f_location = GroupMemberLocation::decode(r)?;
        let f_in_group_instance = r.read_bool()?;
        let f_unknown_94 = r.read_bits(32)? as u32;
        let f_unknown_98 = r.read_bits(32)? as u32;
        let n_prime_count = r.read_count(32, <GroupPrimeLevel as Wire>::MIN_BITS, "GroupMemberInfo.prime_count")?;
        let mut f_prime_levels = Vec::with_capacity(n_prime_count);
        for _ in 0..n_prime_count { f_prime_levels.push(GroupPrimeLevel::decode(r)?); }
        Ok(Self { name: f_name, faction_id: f_faction_id, race_id: f_race_id, class_id: f_class_id, name_variant: f_name_variant, level: f_level, effective_level: f_effective_level, path: f_path, unknown_20: f_unknown_20, unknown_24: f_unknown_24, unknown_26: f_unknown_26, mentor: f_mentor, unknown_50: f_unknown_50, stats: f_stats, location: f_location, in_group_instance: f_in_group_instance, unknown_94: f_unknown_94, unknown_98: f_unknown_98, prime_levels: f_prime_levels })
    }
}

/// Nested structure GroupMember.
///
/// FUN_1400828a0
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMember {
    pub identity: CharacterIdentity,
    /// member flags (0x8 disconnected, ...)
    /// Wire: 32 bits.
    pub flags: u32,
    pub info: GroupMemberInfo,
    /// Wire: 32 bits.
    pub order: u32,
}

impl Wire for GroupMember {
    const MIN_BITS: usize = <CharacterIdentity as Wire>::MIN_BITS + 32 + <GroupMemberInfo as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.identity.encode(w)?;
        w.put(self.flags as u64, 32);
        self.info.encode(w)?;
        w.put(self.order as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_identity = CharacterIdentity::decode(r)?;
        let f_flags = r.read_bits(32)? as u32;
        let f_info = GroupMemberInfo::decode(r)?;
        let f_order = r.read_bits(32)? as u32;
        Ok(Self { identity: f_identity, flags: f_flags, info: f_info, order: f_order })
    }
}

/// Nested structure GroupMark.
///
/// FUN_140080710 element: {u32 marker id, u32 unit id}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMark {
    /// Wire: 32 bits.
    pub marker_id: u32,
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for GroupMark {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.marker_id as u64, 32);
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_marker_id = r.read_bits(32)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { marker_id: f_marker_id, unit_id: f_unit_id })
    }
}

/// Nested structure GroupInfo.
///
/// FUN_140082950
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupInfo {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// 0x1 ordinary group (decides primary / secondary)
    /// Wire: 32 bits.
    pub flags: u32,
    /// Wire: 32 bits.
    pub max_size: u32,
    /// Wire: 3 bits.
    pub loot_rule: u8,
    /// Wire: 3 bits.
    pub threshold_rule: u8,
    /// Wire: 4 bits.
    pub threshold_quality: u8,
    /// Wire: 2 bits.
    pub harvest_rule: u8,
    pub members: Vec<GroupMember>,
    pub leader: CharacterIdentity,
    /// Wire: 14 bits.
    pub unknown_40: u16,
    pub marks: Vec<GroupMark>,
}

impl Wire for GroupInfo {
    const MIN_BITS: usize = 64 + 32 + 32 + 32 + 3 + 3 + 4 + 2 + <CharacterIdentity as Wire>::MIN_BITS + 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.put(self.flags as u64, 32);
        let n_member_count = self.members.len();
        w.write_count(n_member_count, 32, "GroupInfo.member_count")?;
        w.put(self.max_size as u64, 32);
        w.write_uint(self.loot_rule as u64, 3, "GroupInfo.loot_rule")?;
        w.write_uint(self.threshold_rule as u64, 3, "GroupInfo.threshold_rule")?;
        w.write_uint(self.threshold_quality as u64, 4, "GroupInfo.threshold_quality")?;
        w.write_uint(self.harvest_rule as u64, 2, "GroupInfo.harvest_rule")?;
        for e in self.members.iter() {
            (*e).encode(w)?;
        }
        self.leader.encode(w)?;
        w.write_uint(self.unknown_40 as u64, 14, "GroupInfo.unknown_40")?;
        let n_mark_count = self.marks.len();
        w.write_count(n_mark_count, 32, "GroupInfo.mark_count")?;
        for e in self.marks.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_flags = r.read_bits(32)? as u32;
        let n_member_count = r.read_count(32, <GroupMember as Wire>::MIN_BITS, "GroupInfo.member_count")?;
        let f_max_size = r.read_bits(32)? as u32;
        let f_loot_rule = r.read_bits(3)? as u8;
        let f_threshold_rule = r.read_bits(3)? as u8;
        let f_threshold_quality = r.read_bits(4)? as u8;
        let f_harvest_rule = r.read_bits(2)? as u8;
        let mut f_members = Vec::with_capacity(n_member_count);
        for _ in 0..n_member_count { f_members.push(GroupMember::decode(r)?); }
        let f_leader = CharacterIdentity::decode(r)?;
        let f_unknown_40 = r.read_bits(14)? as u16;
        let n_mark_count = r.read_count(32, <GroupMark as Wire>::MIN_BITS, "GroupInfo.mark_count")?;
        let mut f_marks = Vec::with_capacity(n_mark_count);
        for _ in 0..n_mark_count { f_marks.push(GroupMark::decode(r)?); }
        Ok(Self { group_id: f_group_id, flags: f_flags, max_size: f_max_size, loot_rule: f_loot_rule, threshold_rule: f_threshold_rule, threshold_quality: f_threshold_quality, harvest_rule: f_harvest_rule, members: f_members, leader: f_leader, unknown_40: f_unknown_40, marks: f_marks })
    }
}

/// Nested structure LootRollEntry.
///
/// FUN_140086e70: {Identity, u32 roll}; roll > 100 = need, shown roll - 100
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootRollEntry {
    pub roller: CharacterIdentity,
    /// Wire: 32 bits.
    pub roll: u32,
}

impl Wire for LootRollEntry {
    const MIN_BITS: usize = <CharacterIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.roller.encode(w)?;
        w.put(self.roll as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_roller = CharacterIdentity::decode(r)?;
        let f_roll = r.read_bits(32)? as u32;
        Ok(Self { roller: f_roller, roll: f_roll })
    }
}

/// Nested structure GroupWorldPosition.
///
/// FUN_1400a8a30: world coordinates x, y, z in 0x0469
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupWorldPosition {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Wire for GroupWorldPosition {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_f32(self.x);
        w.write_f32(self.y);
        w.write_f32(self.z);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_x = r.read_f32()?;
        let f_y = r.read_f32()?;
        let f_z = r.read_f32()?;
        Ok(Self { x: f_x, y: f_y, z: f_z })
    }
}

/// Nested structure HazardStateEntry.
///
/// read FUN_1400aaff0 / write FUN_1400aad70 (size FUN_1400aaef0), fixed 200 bits (in-memory 0x34): active environmental hazard meter record in 0x010A HazardStateUpdate
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HazardStateEntry {
    /// Hazard.tbl row ID (+0x00, maxid = 259)
    /// Wire: 14 bits.
    pub hazard_id: u16,
    /// Hazard.hazardTypeEnum (+0x04, 0 Breath, 1 Radiation, 2 Temperature, 3 Proximity, 4 Timer)
    /// Wire: 3 bits.
    pub hazard_type: u8,
    /// current hazard meter value (+0x08)
    pub meter_value: f32,
    /// effective max or threshold value (+0x0c)
    pub meter_max: f32,
    /// volume or unit identifier (+0x10, 0xffffffff when none)
    /// Wire: 32 bits.
    pub source_id: u32,
    /// 18-bit Spell4.tbl or LocalizedText.tbl override ID (+0x14)
    /// Wire: 18 bits.
    pub spell_or_tooltip_id: u32,
    /// unit ID passed to HazardShowMinimapUnit / HazardRemoveMinimapUnit (+0x18)
    /// Wire: 32 bits.
    pub minimap_unit_id: u32,
    /// auxiliary 32-bit value (+0x1c)
    /// Wire: 32 bits.
    pub aux_value: u32,
    /// enables HazardShowMinimapUnit when Hazard.flags & 8 is set (+0x20)
    pub has_minimap_unit: bool,
    /// inverted countdown mode matching Hazard.flags & 1 (+0x24, FUN_1404a6190)
    pub count_down: bool,
    /// true when currently inside/exposed to the hazard (+0x28, FUN_1404a03e0)
    pub in_hazard: bool,
    /// 1-bit state flag (+0x2c)
    pub flag_2c: bool,
    /// 1-bit state flag (+0x30)
    pub flag_30: bool,
}

impl Wire for HazardStateEntry {
    const MIN_BITS: usize = 14 + 3 + 32 + 32 + 32 + 18 + 32 + 32 + 1 + 1 + 1 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.hazard_id as u64, 14, "HazardStateEntry.hazard_id")?;
        w.write_uint(self.hazard_type as u64, 3, "HazardStateEntry.hazard_type")?;
        w.write_f32(self.meter_value);
        w.write_f32(self.meter_max);
        w.put(self.source_id as u64, 32);
        w.write_uint(self.spell_or_tooltip_id as u64, 18, "HazardStateEntry.spell_or_tooltip_id")?;
        w.put(self.minimap_unit_id as u64, 32);
        w.put(self.aux_value as u64, 32);
        w.write_bool(self.has_minimap_unit);
        w.write_bool(self.count_down);
        w.write_bool(self.in_hazard);
        w.write_bool(self.flag_2c);
        w.write_bool(self.flag_30);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_hazard_id = r.read_bits(14)? as u16;
        let f_hazard_type = r.read_bits(3)? as u8;
        let f_meter_value = r.read_f32()?;
        let f_meter_max = r.read_f32()?;
        let f_source_id = r.read_bits(32)? as u32;
        let f_spell_or_tooltip_id = r.read_bits(18)? as u32;
        let f_minimap_unit_id = r.read_bits(32)? as u32;
        let f_aux_value = r.read_bits(32)? as u32;
        let f_has_minimap_unit = r.read_bool()?;
        let f_count_down = r.read_bool()?;
        let f_in_hazard = r.read_bool()?;
        let f_flag_2c = r.read_bool()?;
        let f_flag_30 = r.read_bool()?;
        Ok(Self { hazard_id: f_hazard_id, hazard_type: f_hazard_type, meter_value: f_meter_value, meter_max: f_meter_max, source_id: f_source_id, spell_or_tooltip_id: f_spell_or_tooltip_id, minimap_unit_id: f_minimap_unit_id, aux_value: f_aux_value, has_minimap_unit: f_has_minimap_unit, count_down: f_count_down, in_hazard: f_in_hazard, flag_2c: f_flag_2c, flag_30: f_flag_30 })
    }
}

/// Nested structure HazardMarkerPoint.
///
/// read FUN_1400ab410 / write FUN_1400ab310, fixed 65 bits (in-memory 0x0c): per-hazard or per-type meter max scale/offset modifier in 0x010B HazardRegionMarkersUpdate (FUN_1404a60e0)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HazardMarkerPoint {
    /// multiplicative scale applied to meter_max (+0x00, default 1.0)
    pub scale: f32,
    /// additive offset applied to meter_max (+0x04, default 0.0)
    pub offset: f32,
    /// 1-bit marker flag (+0x08)
    pub flag: bool,
}

impl Wire for HazardMarkerPoint {
    const MIN_BITS: usize = 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_f32(self.scale);
        w.write_f32(self.offset);
        w.write_bool(self.flag);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_scale = r.read_f32()?;
        let f_offset = r.read_f32()?;
        let f_flag = r.read_bool()?;
        Ok(Self { scale: f_scale, offset: f_offset, flag: f_flag })
    }
}

/// Nested structure HousingIdentity.
///
/// writer FUN_140085170 / reader FUN_1400852f0: 14 bits realm, 64 bits id (in memory {u32 +0, u64 +8}); a residence's identity in the housing messages
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingIdentity {
    /// Wire: 14 bits.
    pub realm_id: u16,
    /// Wire: 64 bits.
    pub id: u64,
}

impl Wire for HousingIdentity {
    const MIN_BITS: usize = 14 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.realm_id as u64, 14, "HousingIdentity.realm_id")?;
        w.put(self.id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_realm_id = r.read_bits(14)? as u16;
        let f_id = r.read_bits(64)? as u64;
        Ok(Self { realm_id: f_realm_id, id: f_id })
    }
}

/// Nested structure DecorEntry.
///
/// writer FUN_14009d0a0 / reader FUN_14009d350: 700 bits in both directions, in memory 0x68
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DecorEntry {
    /// +0x00 / +0x08
    pub residence: HousingIdentity,
    /// +0x10: the decor's own id (Decor:GetId); 0 on a C2S place from a preview that has none yet
    /// Wire: 64 bits.
    pub decor_id: u64,
    /// +0x18 wire decor type: 0 Crate, 2 DefaultHook, 3 Wallpaper, 4 FreePlace, 6 Landscape, 7 WarplotFreePlace, 8 Mannequin; 1, 5 and above 8 are skipped by the client
    /// Wire: 32 bits.
    pub decor_type: u32,
    /// +0x1C type-specific: Mannequin slot (low 16) | pose << 16; others copied through
    /// Wire: 32 bits.
    pub type_data: u32,
    /// +0x20: interior wallpaper: the interior zone id
    /// Wire: 32 bits.
    pub hook_sector: u32,
    /// +0x24: interior wallpaper: the option 1..6
    /// Wire: 32 bits.
    pub hook_index: u32,
    /// +0x28: the plot the position lies on, 0x7FFFFFFF = none
    /// Wire: 32 bits.
    pub plot_index: u32,
    /// +0x2C
    pub scale: f32,
    /// +0x30 x, y, z
    pub position: [f32; 3],
    /// +0x3C quaternion x, y, z, w
    pub rotation: [f32; 4],
    /// +0x4C HousingDecorInfo id (HousingWallpaperInfo id for type 3); S2C 0 = this decor no longer exists
    /// Wire: 32 bits.
    pub info_id: u32,
    /// +0x50 the world unit bound to the decor (as 0x053A), 0 = none
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// +0x58 link target, 0 = unlinked
    /// Wire: 64 bits.
    pub parent_decor_id: u64,
    /// +0x60 the colour-shift id
    /// Wire: 14 bits.
    pub color: u16,
}

impl Wire for DecorEntry {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 64 + 32 + 32 + 32 + 32 + 32 + 32 + 3 * (32) + 4 * (32) + 32 + 32 + 64 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.put(self.decor_id as u64, 64);
        w.put(self.decor_type as u64, 32);
        w.put(self.type_data as u64, 32);
        w.put(self.hook_sector as u64, 32);
        w.put(self.hook_index as u64, 32);
        w.put(self.plot_index as u64, 32);
        w.write_f32(self.scale);
        for e in self.position.iter() {
            w.write_f32(*e);
        }
        for e in self.rotation.iter() {
            w.write_f32(*e);
        }
        w.put(self.info_id as u64, 32);
        w.put(self.unit_id as u64, 32);
        w.put(self.parent_decor_id as u64, 64);
        w.write_uint(self.color as u64, 14, "DecorEntry.color")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_decor_id = r.read_bits(64)? as u64;
        let f_decor_type = r.read_bits(32)? as u32;
        let f_type_data = r.read_bits(32)? as u32;
        let f_hook_sector = r.read_bits(32)? as u32;
        let f_hook_index = r.read_bits(32)? as u32;
        let f_plot_index = r.read_bits(32)? as u32;
        let f_scale = r.read_f32()?;
        let f_position = [r.read_f32()?, r.read_f32()?, r.read_f32()?];
        let f_rotation = [r.read_f32()?, r.read_f32()?, r.read_f32()?, r.read_f32()?];
        let f_info_id = r.read_bits(32)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_parent_decor_id = r.read_bits(64)? as u64;
        let f_color = r.read_bits(14)? as u16;
        Ok(Self { residence: f_residence, decor_id: f_decor_id, decor_type: f_decor_type, type_data: f_type_data, hook_sector: f_hook_sector, hook_index: f_hook_index, plot_index: f_plot_index, scale: f_scale, position: f_position, rotation: f_rotation, info_id: f_info_id, unit_id: f_unit_id, parent_decor_id: f_parent_decor_id, color: f_color })
    }
}

/// Nested structure HousingResidenceRecord.
///
/// entry FUN_14009ccc0 (in memory 0xB0)
#[derive(Debug, Clone, PartialEq)]
pub struct HousingResidenceRecord {
    /// +0x00 / +0x08: the match key
    pub residence: HousingIdentity,
    /// no reader found
    /// Wire: 64 bits.
    pub unknown_10: u64,
    /// +0x18: == my character id (and realm == my realm) -> my residence
    /// Wire: 64 bits.
    pub owner_character_id: u64,
    /// +0x20: warplot / community guild
    /// Wire: 64 bits.
    pub guild_id: u64,
    /// +0x28: 1 a player house, 5 community, 2 and 3 warplot variants
    /// Wire: 14 bits.
    pub residence_type: u16,
    /// Wire: 32 bits.
    pub unknown_2c: u32,
    /// +0x30 GetPropertyName
    pub name: WString,
    /// +0x38 HousingPropertyInfo id: the record is ignored if the row does not exist
    /// Wire: 32 bits.
    pub property_info_id: u32,
    /// +0x3C HousingResidenceInfo id (getter FUN_1402074e0 on residence+0x44): the house the baked roof, entryway and door are checked against and the door spots are read from; 0 = none
    /// Wire: 32 bits.
    pub residence_info_id: u32,
    /// +0x40 HousingWallpaperInfo
    /// Wire: 32 bits.
    pub exterior_wallpaper: u32,
    /// +0x44 HousingDecorInfo
    /// Wire: 32 bits.
    pub entryway: u32,
    /// +0x48 HousingDecorInfo
    /// Wire: 32 bits.
    pub roof: u32,
    /// +0x4C HousingDecorInfo
    /// Wire: 32 bits.
    pub door: u32,
    /// +0x50 HousingWallpaperInfo
    /// Wire: 32 bits.
    pub sky: u32,
    /// +0x54 HousingWallpaperInfo
    /// Wire: 32 bits.
    pub music: u32,
    /// +0x58 HousingWallpaperInfo
    /// Wire: 32 bits.
    pub ground: u32,
    /// +0x5C: 0x1 ground clutter hidden, 0x2 sky plots hidden
    /// Wire: 32 bits.
    pub flags: u32,
    /// +0x60 GetNeighborHarvestSplit
    /// Wire: 32 bits.
    pub harvest_split: u32,
    /// +0x64 GetNeighborGardenSplit
    /// Wire: 32 bits.
    pub garden_split: u32,
    /// +0x68: 64 raw bytes, no reader found
    pub raw_68: [u8; 64],
    /// +0xA8: 1 = destroy this residence (it must be listed, or the batch is aborted)
    pub remove: bool,
}

impl Default for HousingResidenceRecord {
    fn default() -> Self {
        Self {
            residence: Default::default(),
            unknown_10: Default::default(),
            owner_character_id: Default::default(),
            guild_id: Default::default(),
            residence_type: Default::default(),
            unknown_2c: Default::default(),
            name: Default::default(),
            property_info_id: Default::default(),
            residence_info_id: Default::default(),
            exterior_wallpaper: Default::default(),
            entryway: Default::default(),
            roof: Default::default(),
            door: Default::default(),
            sky: Default::default(),
            music: Default::default(),
            ground: Default::default(),
            flags: Default::default(),
            harvest_split: Default::default(),
            garden_split: Default::default(),
            raw_68: [0u8; 64],
            remove: Default::default(),
        }
    }
}

impl Wire for HousingResidenceRecord {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 64 + 64 + 64 + 14 + 32 + 8 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 512 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.put(self.unknown_10 as u64, 64);
        w.put(self.owner_character_id as u64, 64);
        w.put(self.guild_id as u64, 64);
        w.write_uint(self.residence_type as u64, 14, "HousingResidenceRecord.residence_type")?;
        w.put(self.unknown_2c as u64, 32);
        w.write_wstring(&self.name, "HousingResidenceRecord.name")?;
        w.put(self.property_info_id as u64, 32);
        w.put(self.residence_info_id as u64, 32);
        w.put(self.exterior_wallpaper as u64, 32);
        w.put(self.entryway as u64, 32);
        w.put(self.roof as u64, 32);
        w.put(self.door as u64, 32);
        w.put(self.sky as u64, 32);
        w.put(self.music as u64, 32);
        w.put(self.ground as u64, 32);
        w.put(self.flags as u64, 32);
        w.put(self.harvest_split as u64, 32);
        w.put(self.garden_split as u64, 32);
        w.write_bytes(&self.raw_68);
        w.write_bool(self.remove);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_unknown_10 = r.read_bits(64)? as u64;
        let f_owner_character_id = r.read_bits(64)? as u64;
        let f_guild_id = r.read_bits(64)? as u64;
        let f_residence_type = r.read_bits(14)? as u16;
        let f_unknown_2c = r.read_bits(32)? as u32;
        let f_name = r.read_wstring("HousingResidenceRecord.name")?;
        let f_property_info_id = r.read_bits(32)? as u32;
        let f_residence_info_id = r.read_bits(32)? as u32;
        let f_exterior_wallpaper = r.read_bits(32)? as u32;
        let f_entryway = r.read_bits(32)? as u32;
        let f_roof = r.read_bits(32)? as u32;
        let f_door = r.read_bits(32)? as u32;
        let f_sky = r.read_bits(32)? as u32;
        let f_music = r.read_bits(32)? as u32;
        let f_ground = r.read_bits(32)? as u32;
        let f_flags = r.read_bits(32)? as u32;
        let f_harvest_split = r.read_bits(32)? as u32;
        let f_garden_split = r.read_bits(32)? as u32;
        let mut f_raw_68 = [0u8; 64];
        r.read_bytes_into(&mut f_raw_68)?;
        let f_remove = r.read_bool()?;
        Ok(Self { residence: f_residence, unknown_10: f_unknown_10, owner_character_id: f_owner_character_id, guild_id: f_guild_id, residence_type: f_residence_type, unknown_2c: f_unknown_2c, name: f_name, property_info_id: f_property_info_id, residence_info_id: f_residence_info_id, exterior_wallpaper: f_exterior_wallpaper, entryway: f_entryway, roof: f_roof, door: f_door, sky: f_sky, music: f_music, ground: f_ground, flags: f_flags, harvest_split: f_harvest_split, garden_split: f_garden_split, raw_68: f_raw_68, remove: f_remove })
    }
}

/// Nested structure HousingPlotRecord.
///
/// entry FUN_14009e4a0 (611 bits, in memory 0x50); the position in the array is the plot index
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingPlotRecord {
    /// Wire: 32 bits.
    pub unknown_0: u32,
    /// +0x04 HousingPlugItem, 0 = empty
    /// Wire: 32 bits.
    pub plug_item_id: u32,
    /// +0x08 GetPlugFacing
    /// Wire: 32 bits.
    pub plug_facing: u32,
    /// +0x0C HousingPlotInfo id
    /// Wire: 32 bits.
    pub plot_info_id: u32,
    /// +0x10: 20 raw bytes, no reader found
    pub raw_10: [u8; 20],
    /// +0x24 NeedsRepair compares slot i with the plug contribution requirement
    pub contribution_totals: [u32; 5],
    /// +0x38 GetChargesRemaining
    /// Wire: 32 bits (signed).
    pub charges_remaining: i32,
    /// +0x3C days until upkeep expiry, relative to now
    pub upkeep_days: f32,
    /// +0x40: 4 = built; anything else non-zero = building
    /// Wire: 3 bits.
    pub state: u8,
    /// +0x44 0..7, index into HousingBuild.modelSequenceId
    /// Wire: 32 bits.
    pub build_stage: u32,
    /// +0x48 0..1
    pub build_progress: f32,
    /// +0x4C days for the build timer, relative to now
    pub build_days: f32,
}

impl Wire for HousingPlotRecord {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 160 + 5 * (32) + 32 + 32 + 3 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 32);
        w.put(self.plug_item_id as u64, 32);
        w.put(self.plug_facing as u64, 32);
        w.put(self.plot_info_id as u64, 32);
        w.write_bytes(&self.raw_10);
        for e in self.contribution_totals.iter() {
            w.put(*e as u64, 32);
        }
        w.write_int(self.charges_remaining as i64, 32, "HousingPlotRecord.charges_remaining")?;
        w.write_f32(self.upkeep_days);
        w.write_uint(self.state as u64, 3, "HousingPlotRecord.state")?;
        w.put(self.build_stage as u64, 32);
        w.write_f32(self.build_progress);
        w.write_f32(self.build_days);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(32)? as u32;
        let f_plug_item_id = r.read_bits(32)? as u32;
        let f_plug_facing = r.read_bits(32)? as u32;
        let f_plot_info_id = r.read_bits(32)? as u32;
        let mut f_raw_10 = [0u8; 20];
        r.read_bytes_into(&mut f_raw_10)?;
        let f_contribution_totals = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_charges_remaining = r.read_int(32)? as i32;
        let f_upkeep_days = r.read_f32()?;
        let f_state = r.read_bits(3)? as u8;
        let f_build_stage = r.read_bits(32)? as u32;
        let f_build_progress = r.read_f32()?;
        let f_build_days = r.read_f32()?;
        Ok(Self { unknown_0: f_unknown_0, plug_item_id: f_plug_item_id, plug_facing: f_plug_facing, plot_info_id: f_plot_info_id, raw_10: f_raw_10, contribution_totals: f_contribution_totals, charges_remaining: f_charges_remaining, upkeep_days: f_upkeep_days, state: f_state, build_stage: f_build_stage, build_progress: f_build_progress, build_days: f_build_days })
    }
}

/// Nested structure HousingNeighborEntry.
///
/// entry FUN_14009cf10
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingNeighborEntry {
    /// +0x00 copied to the local neighbour's +0
    /// Wire: 64 bits.
    pub id_0: u64,
    /// +0x08 not kept
    /// Wire: 64 bits.
    pub unknown_8: u64,
    /// +0x10 / +0x18: the neighbour character
    pub character: CharacterIdentity,
    /// +0x20 NeighborPermissionLevel: 0 Normal, 1 Roommate, 2 Account
    /// Wire: 32 bits.
    pub permission: u32,
}

impl Wire for HousingNeighborEntry {
    const MIN_BITS: usize = 64 + 64 + <CharacterIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.id_0 as u64, 64);
        w.put(self.unknown_8 as u64, 64);
        self.character.encode(w)?;
        w.put(self.permission as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_id_0 = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(64)? as u64;
        let f_character = CharacterIdentity::decode(r)?;
        let f_permission = r.read_bits(32)? as u32;
        Ok(Self { id_0: f_id_0, unknown_8: f_unknown_8, character: f_character, permission: f_permission })
    }
}

/// Nested structure HousingNeighborhoodRecord.
///
/// entry FUN_14009cbe0
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingNeighborhoodRecord {
    /// Wire: 64 bits.
    pub unknown_0: u64,
    /// Wire: 14 bits.
    pub unknown_8: u16,
    /// Wire: 14 bits.
    pub unknown_c: u16,
    /// Wire: 64 bits.
    pub unknown_10: u64,
    /// +0x18
    pub name: WString,
    pub unknown_20: [u32; 3],
}

impl Wire for HousingNeighborhoodRecord {
    const MIN_BITS: usize = 64 + 14 + 14 + 64 + 8 + 3 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 64);
        w.write_uint(self.unknown_8 as u64, 14, "HousingNeighborhoodRecord.unknown_8")?;
        w.write_uint(self.unknown_c as u64, 14, "HousingNeighborhoodRecord.unknown_c")?;
        w.put(self.unknown_10 as u64, 64);
        w.write_wstring(&self.name, "HousingNeighborhoodRecord.name")?;
        for e in self.unknown_20.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(14)? as u16;
        let f_unknown_c = r.read_bits(14)? as u16;
        let f_unknown_10 = r.read_bits(64)? as u64;
        let f_name = r.read_wstring("HousingNeighborhoodRecord.name")?;
        let f_unknown_20 = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { unknown_0: f_unknown_0, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_10: f_unknown_10, name: f_name, unknown_20: f_unknown_20 })
    }
}

/// Nested structure HousingPlacedResidence.
///
/// entry FUN_14009d010
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingPlacedResidence {
    pub residence: HousingIdentity,
    pub player_name: WString,
    /// Wire: 32 bits.
    pub property_index: u32,
}

impl Wire for HousingPlacedResidence {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.write_wstring(&self.player_name, "HousingPlacedResidence.player_name")?;
        w.put(self.property_index as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_player_name = r.read_wstring("HousingPlacedResidence.player_name")?;
        let f_property_index = r.read_bits(32)? as u32;
        Ok(Self { residence: f_residence, player_name: f_player_name, property_index: f_property_index })
    }
}

/// Nested structure HousingSearchRecord.
///
/// entry FUN_14009cf80
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingSearchRecord {
    /// what 0x0531 sends back
    pub ident: HousingIdentity,
    pub name: WString,
    pub owner_name: WString,
}

impl Wire for HousingSearchRecord {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.ident.encode(w)?;
        w.write_wstring(&self.name, "HousingSearchRecord.name")?;
        w.write_wstring(&self.owner_name, "HousingSearchRecord.owner_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_ident = HousingIdentity::decode(r)?;
        let f_name = r.read_wstring("HousingSearchRecord.name")?;
        let f_owner_name = r.read_wstring("HousingSearchRecord.owner_name")?;
        Ok(Self { ident: f_ident, name: f_name, owner_name: f_owner_name })
    }
}

/// Nested structure HousingPlugCatalogEntry.
///
/// 0x0508 entry
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingPlugCatalogEntry {
    /// Wire: 64 bits.
    pub unknown_0: u64,
    /// Wire: 32 bits.
    pub plug_item_id: u32,
    /// Wire: 32 bits.
    pub unknown_c: u32,
    /// Wire: 32 bits.
    pub unknown_10: u32,
}

impl Wire for HousingPlugCatalogEntry {
    const MIN_BITS: usize = 64 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 64);
        w.put(self.plug_item_id as u64, 32);
        w.put(self.unknown_c as u64, 32);
        w.put(self.unknown_10 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(64)? as u64;
        let f_plug_item_id = r.read_bits(32)? as u32;
        let f_unknown_c = r.read_bits(32)? as u32;
        let f_unknown_10 = r.read_bits(32)? as u32;
        Ok(Self { unknown_0: f_unknown_0, plug_item_id: f_plug_item_id, unknown_c: f_unknown_c, unknown_10: f_unknown_10 })
    }
}

/// Nested structure RegisterUnitPlug.
///
/// 0x0262 kind 15 Plug (reader table 0x140c1ea30, setup FUN_140456960 at 0x1404576f3 -> FUN_1403dc9f0): the client loads the plug world into the socket
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitPlug {
    /// WorldSocket id (unit+0x172C); a missing row fails the whole 0x0262
    /// Wire: 14 bits.
    pub socket_id: u16,
    /// World id of the plug: HousingPlugItem.worldIdPlug0N, N = the facing (unit+0x1730)
    /// Wire: 15 bits.
    pub world_id: u16,
    /// unit+0x1734; meaning not determined
    /// Wire: 6 bits.
    pub param: u8,
}

impl Wire for RegisterUnitPlug {
    const MIN_BITS: usize = 14 + 15 + 6;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.socket_id as u64, 14, "RegisterUnitPlug.socket_id")?;
        w.write_uint(self.world_id as u64, 15, "RegisterUnitPlug.world_id")?;
        w.write_uint(self.param as u64, 6, "RegisterUnitPlug.param")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_socket_id = r.read_bits(14)? as u16;
        let f_world_id = r.read_bits(15)? as u16;
        let f_param = r.read_bits(6)? as u8;
        Ok(Self { socket_id: f_socket_id, world_id: f_world_id, param: f_param })
    }
}

/// Nested structure HousingPlugCostBlock.
///
/// 0x0510: one 20-byte block; for op 1 and 4 the first u32 is the contribution requirement
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingPlugCostBlock {
    pub words: [u32; 5],
}

impl Wire for HousingPlugCostBlock {
    const MIN_BITS: usize = 5 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        for e in self.words.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_words = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { words: f_words })
    }
}

/// Nested structure ZoneCompletionEntry.
///
/// inline in reader FUN_14008eb30 (46 bits, in-memory 0x08): one Datacube.tbl row (first array) or one DatacubeVolume.tbl row (second array) and its mask
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ZoneCompletionEntry {
    /// Datacube.tbl id (first array, maxid 887) or DatacubeVolume.tbl id (second array, maxid 446)
    /// Wire: 14 bits.
    pub entry_id: u16,
    /// pieces collected, bit = the world unit's checklist index (unit+0x35f8, FUN_1404a8180); a Chronicle (type 1) with popcount < unlockCount is partial, every other datacube row is complete; a volume is complete when popcount >= its datacube count (FUN_1404a80b0)
    /// Wire: 32 bits.
    pub checklist_bitmask: u32,
}

impl Wire for ZoneCompletionEntry {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.entry_id as u64, 14, "ZoneCompletionEntry.entry_id")?;
        w.put(self.checklist_bitmask as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_entry_id = r.read_bits(14)? as u16;
        let f_checklist_bitmask = r.read_bits(32)? as u32;
        Ok(Self { entry_id: f_entry_id, checklist_bitmask: f_checklist_bitmask })
    }
}

/// Nested structure MailAttachment.
///
/// reader FUN_1400a9450 (in-memory 0x60): one attachment of a MailEntry; Lua arAttachments {itemAttached, nStackCount, nServerIndex}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailAttachment {
    /// Item2 row; an unknown id is left out of arAttachments. The client writes 0xFFFFFFFF here when 0x05A8 removes it
    /// Wire: 18 bits.
    pub item_id: u32,
    /// nStackCount
    /// Wire: 32 bits.
    pub stack_count: u32,
    /// +0x08: not read by GetMessageInfo or the take path (the server sends the attachment's stable slot)
    /// Wire: 32 bits.
    pub unknown_8: u32,
    /// +0x10: item instance data for the tooltip item (FUN_14040bd50) [candidate]; 0
    /// Wire: 64 bits.
    pub unknown_10: u64,
    /// +0x18: packed 3-bit groups (as ChatFormatItem) [candidate]; 0
    /// Wire: 32 bits.
    pub unknown_18: u32,
    /// +0x20: packed 10/14-bit groups (as ChatFormatItem) [candidate]; 0
    /// Wire: 64 bits.
    pub unknown_20: u64,
    /// +0x28: passed to the item builder with the two arrays [candidate]; 0
    /// Wire: 18 bits.
    pub unknown_28: u32,
    /// +0x2C: 20 raw bytes (FUN_140337160 0x14) [candidate: the ItemRecord multipliers]; zeros
    pub values_2c: [u32; 5],
    /// +0x40: 32 raw bytes (FUN_140337160 0x20) [candidate]; zeros
    pub values_40: [u32; 8],
}

impl Wire for MailAttachment {
    const MIN_BITS: usize = 18 + 32 + 32 + 64 + 32 + 64 + 18 + 5 * (32) + 8 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.item_id as u64, 18, "MailAttachment.item_id")?;
        w.put(self.stack_count as u64, 32);
        w.put(self.unknown_8 as u64, 32);
        w.put(self.unknown_10 as u64, 64);
        w.put(self.unknown_18 as u64, 32);
        w.put(self.unknown_20 as u64, 64);
        w.write_uint(self.unknown_28 as u64, 18, "MailAttachment.unknown_28")?;
        for e in self.values_2c.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.values_40.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_id = r.read_bits(18)? as u32;
        let f_stack_count = r.read_bits(32)? as u32;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_unknown_10 = r.read_bits(64)? as u64;
        let f_unknown_18 = r.read_bits(32)? as u32;
        let f_unknown_20 = r.read_bits(64)? as u64;
        let f_unknown_28 = r.read_bits(18)? as u32;
        let f_values_2c = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_values_40 = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { item_id: f_item_id, stack_count: f_stack_count, unknown_8: f_unknown_8, unknown_10: f_unknown_10, unknown_18: f_unknown_18, unknown_20: f_unknown_20, unknown_28: f_unknown_28, values_2c: f_values_2c, values_40: f_values_40 })
    }
}

/// Nested structure MailEntry.
///
/// reader FUN_1400a9900 (in-memory 0x68): one mail of 0x05A3; the client's mail object (0x88, FUN_14079fd90) copies it
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailEntry {
    /// the mail's id; Lua strId (its decimal string). Every request names the mail by it
    /// Wire: 64 bits.
    pub mail_id: u64,
    /// MailSystemLib.EmailType_*: 0 Character, 1 Creature, 2 GMMail, 4 CommodityAuction, 5 ItemAuction; only 0 can be returned
    /// Wire: 32 bits.
    pub sender_type: u32,
    /// used only with body_text_id != 0 (how body is parsed as the template's arguments); 0
    /// Wire: 14 bits.
    pub body_template: u16,
    /// strSubject when subject_text_id = 0
    pub subject: WString,
    /// strBody when body_text_id = 0
    pub body: WString,
    /// non-zero: a LocalizedText row instead of subject
    /// Wire: 21 bits.
    pub subject_text_id: u32,
    /// non-zero: a LocalizedText row formatted with body_template + body
    /// Wire: 21 bits.
    pub body_text_id: u32,
    /// Creature2 row naming a non-player sender (strSenderName); 0 = none
    /// Wire: 18 bits.
    pub sender_creature_id: u32,
    /// the Money type of gift_amount when 1..14, else 1 (credits)
    /// Wire: 4 bits.
    pub gift_currency_type: u8,
    /// monGift: money to take. Zeroed by a successful 0x05A2 action 2 or 3
    /// Wire: 64 bits.
    pub gift_amount: u64,
    /// monCod: cash on delivery (credits); the attachments wait for Pay CoD
    /// Wire: 64 bits.
    pub cod_amount: u64,
    /// days from now until it expires (FUN_1401e82f0 makes it absolute)
    pub expiry_days: f32,
    /// 0x02 read, 0x04 saved, 0x08 not returnable, 0x20 no expiry, 0x40 gift
    /// Wire: 32 bits.
    pub flags: u32,
    /// a player sender (FUN_1400852f0): the client names it from its name cache or asks with 0x0597 kind 0
    pub sender: ChatCharacterIdentity,
    pub attachments: Vec<MailAttachment>,
}

impl Wire for MailEntry {
    const MIN_BITS: usize = 64 + 32 + 14 + 8 + 8 + 21 + 21 + 18 + 4 + 64 + 64 + 32 + 32 + <ChatCharacterIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.mail_id as u64, 64);
        w.put(self.sender_type as u64, 32);
        w.write_uint(self.body_template as u64, 14, "MailEntry.body_template")?;
        w.write_wstring(&self.subject, "MailEntry.subject")?;
        w.write_wstring(&self.body, "MailEntry.body")?;
        w.write_uint(self.subject_text_id as u64, 21, "MailEntry.subject_text_id")?;
        w.write_uint(self.body_text_id as u64, 21, "MailEntry.body_text_id")?;
        w.write_uint(self.sender_creature_id as u64, 18, "MailEntry.sender_creature_id")?;
        w.write_uint(self.gift_currency_type as u64, 4, "MailEntry.gift_currency_type")?;
        w.put(self.gift_amount as u64, 64);
        w.put(self.cod_amount as u64, 64);
        w.write_f32(self.expiry_days);
        w.put(self.flags as u64, 32);
        self.sender.encode(w)?;
        let n_attachment_count = self.attachments.len();
        w.write_count(n_attachment_count, 32, "MailEntry.attachment_count")?;
        for e in self.attachments.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_mail_id = r.read_bits(64)? as u64;
        let f_sender_type = r.read_bits(32)? as u32;
        let f_body_template = r.read_bits(14)? as u16;
        let f_subject = r.read_wstring("MailEntry.subject")?;
        let f_body = r.read_wstring("MailEntry.body")?;
        let f_subject_text_id = r.read_bits(21)? as u32;
        let f_body_text_id = r.read_bits(21)? as u32;
        let f_sender_creature_id = r.read_bits(18)? as u32;
        let f_gift_currency_type = r.read_bits(4)? as u8;
        let f_gift_amount = r.read_bits(64)? as u64;
        let f_cod_amount = r.read_bits(64)? as u64;
        let f_expiry_days = r.read_f32()?;
        let f_flags = r.read_bits(32)? as u32;
        let f_sender = ChatCharacterIdentity::decode(r)?;
        let n_attachment_count = r.read_count(32, <MailAttachment as Wire>::MIN_BITS, "MailEntry.attachment_count")?;
        let mut f_attachments = Vec::with_capacity(n_attachment_count);
        for _ in 0..n_attachment_count { f_attachments.push(MailAttachment::decode(r)?); }
        Ok(Self { mail_id: f_mail_id, sender_type: f_sender_type, body_template: f_body_template, subject: f_subject, body: f_body, subject_text_id: f_subject_text_id, body_text_id: f_body_text_id, sender_creature_id: f_sender_creature_id, gift_currency_type: f_gift_currency_type, gift_amount: f_gift_amount, cod_amount: f_cod_amount, expiry_days: f_expiry_days, flags: f_flags, sender: f_sender, attachments: f_attachments })
    }
}

/// Nested structure PetCustomizationRecord.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PetCustomizationRecord {
    /// Wire: 2 bits.
    pub pet_type: u8,
    /// Wire: 32 bits.
    pub pet_id: u32,
    pub custom_name: WString,
    pub flair_slot_ids: [u32; 4],
}

impl Wire for PetCustomizationRecord {
    const MIN_BITS: usize = 2 + 32 + 8 + 4 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.pet_type as u64, 2, "PetCustomizationRecord.pet_type")?;
        w.put(self.pet_id as u64, 32);
        w.write_wstring(&self.custom_name, "PetCustomizationRecord.custom_name")?;
        for e in self.flair_slot_ids.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_pet_type = r.read_bits(2)? as u8;
        let f_pet_id = r.read_bits(32)? as u32;
        let f_custom_name = r.read_wstring("PetCustomizationRecord.custom_name")?;
        let f_flair_slot_ids = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { pet_type: f_pet_type, pet_id: f_pet_id, custom_name: f_custom_name, flair_slot_ids: f_flair_slot_ids })
    }
}

/// Nested structure PathMissionRecord.
///
/// reader FUN_14008d580: one mission of a 0x06B5 episode snapshot, {15 mission, 1 complete, u32 progress, u32 state} (the same reader is the whole of 0x06BB).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathMissionRecord {
    /// PathMission row id.
    /// Wire: 15 bits.
    pub mission_id: u16,
    /// The mission is complete.
    pub complete: bool,
    /// Mission progress. The meaning depends on the mission type (PathMission.pathMissionTypeEnum): a count, a 0..100 percentage (Scan), or a bitmask with one bit per node / clue / checklist entry; not used (0) for Holdout, Door, Experimentation, PowerMap, ExploreZone and script missions.
    /// Wire: 32 bits.
    pub progress: u32,
    /// Mission state bits. The meaning depends on the mission type: bit 0 = started for Soldier types 4-7; bit 0 = revealed for Scan (2) and ScanChecklist (14) (clear: the mission reads as NoMission, hidden); bit 30 (0x40000000) = hunt started for ScavengerHunt (13); bits not named are not read by the client.
    /// Wire: 32 bits.
    pub state: u32,
}

impl Wire for PathMissionRecord {
    const MIN_BITS: usize = 15 + 1 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.mission_id as u64, 15, "PathMissionRecord.mission_id")?;
        w.write_bool(self.complete);
        w.put(self.progress as u64, 32);
        w.put(self.state as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_mission_id = r.read_bits(15)? as u16;
        let f_complete = r.read_bool()?;
        let f_progress = r.read_bits(32)? as u32;
        let f_state = r.read_bits(32)? as u32;
        Ok(Self { mission_id: f_mission_id, complete: f_complete, progress: f_progress, state: f_state })
    }
}

/// Nested structure PathMissionUnlockRecord.
///
/// reader FUN_14008d600: one mission of 0x06BA, the mission record followed by {3 reason, u32 group}.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathMissionUnlockRecord {
    /// PathMission row id.
    /// Wire: 15 bits.
    pub mission_id: u16,
    /// The mission is complete.
    pub complete: bool,
    /// Mission progress. The meaning depends on the mission type (PathMission.pathMissionTypeEnum): a count, a 0..100 percentage (Scan), or a bitmask with one bit per node / clue / checklist entry; not used (0) for Holdout, Door, Experimentation, PowerMap, ExploreZone and script missions.
    /// Wire: 32 bits.
    pub progress: u32,
    /// Mission state bits. The meaning depends on the mission type: bit 0 = started for Soldier types 4-7; bit 0 = revealed for Scan (2) and ScanChecklist (14) (clear: the mission reads as NoMission, hidden); bit 30 (0x40000000) = hunt started for ScavengerHunt (13); bits not named are not read by the client.
    /// Wire: 32 bits.
    pub state: u32,
    /// Which communicator call a new, incomplete mission with group 0 shows: 1 = PathMission.localizedTextIdUnlock, 6 = localizedTextIdCommunicator, any other value none. Which values retail sent besides these is unknown; **PROVISIONAL**: 1 is assumed for the entry sequence.
    /// Wire: 3 bits.
    pub reason: u8,
    /// 0 = the mission is announced by itself (PlayerPathMissionUnlocked). Non-zero = no unlock event; the new missions of one group are passed together as PlayerPathAdd(table, group), which no shipped Lua handles. When retail sent a non-zero group is unknown.
    /// Wire: 32 bits.
    pub group: u32,
}

impl Wire for PathMissionUnlockRecord {
    const MIN_BITS: usize = 15 + 1 + 32 + 32 + 3 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.mission_id as u64, 15, "PathMissionUnlockRecord.mission_id")?;
        w.write_bool(self.complete);
        w.put(self.progress as u64, 32);
        w.put(self.state as u64, 32);
        w.write_uint(self.reason as u64, 3, "PathMissionUnlockRecord.reason")?;
        w.put(self.group as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_mission_id = r.read_bits(15)? as u16;
        let f_complete = r.read_bool()?;
        let f_progress = r.read_bits(32)? as u32;
        let f_state = r.read_bits(32)? as u32;
        let f_reason = r.read_bits(3)? as u8;
        let f_group = r.read_bits(32)? as u32;
        Ok(Self { mission_id: f_mission_id, complete: f_complete, progress: f_progress, state: f_state, reason: f_reason, group: f_group })
    }
}

/// Nested structure SettlerGroupRecord.
///
/// reader FUN_14007a730: the build status of one settler improvement group, {14 group, u32 tier, u32 remaining ms, u32 x} (0x066E list element, 0x0671 body).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerGroupRecord {
    /// PathSettlerImprovementGroup row id (one depot spot with up to four tiers).
    /// Wire: 14 bits.
    pub group_id: u16,
    /// The group's current tier (GetCurrentTier); 0xFFFFFFFF (-1) for none (inferred).
    /// Wire: 32 bits.
    pub current_tier: u32,
    /// Remaining time in milliseconds (GetRemainingTime); the client shows 0 when the group's durationPerBundleMs is -1 (infinite).
    /// Wire: 32 bits.
    pub remaining_ms: u32,
    /// Stored at group+0x70; no reader was found in the client.
    /// Wire: 32 bits.
    pub unknown_70: u32,
}

impl Wire for SettlerGroupRecord {
    const MIN_BITS: usize = 14 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.group_id as u64, 14, "SettlerGroupRecord.group_id")?;
        w.put(self.current_tier as u64, 32);
        w.put(self.remaining_ms as u64, 32);
        w.put(self.unknown_70 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(14)? as u16;
        let f_current_tier = r.read_bits(32)? as u32;
        let f_remaining_ms = r.read_bits(32)? as u32;
        let f_unknown_70 = r.read_bits(32)? as u32;
        Ok(Self { group_id: f_group_id, current_tier: f_current_tier, remaining_ms: f_remaining_ms, unknown_70: f_unknown_70 })
    }
}

/// Nested structure SettlerTierName.
///
/// one tier entry of 0x08B6 (reader FUN_14007a8d0), {wstring name, u32 tier}.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerTierName {
    /// Tier name (Lua strName of Unit:GetSettlerImprovementInfo).
    pub name: WString,
    /// Tier number (Lua nTier). The spec file reads it as 0-based, exported +1 as nTier.
    /// Wire: 32 bits.
    pub tier: u32,
}

impl Wire for SettlerTierName {
    const MIN_BITS: usize = 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.name, "SettlerTierName.name")?;
        w.put(self.tier as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_name = r.read_wstring("SettlerTierName.name")?;
        let f_tier = r.read_bits(32)? as u32;
        Ok(Self { name: f_name, tier: f_tier })
    }
}

/// Nested structure HoldoutUnit.
///
/// one unit entry of 0x067B (reader FUN_14007a0a0), {u32 unit, u32 kind}: the record is the unit pair ONLY, the eight status fields follow the list once.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HoldoutUnit {
    /// The unit.
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 0 defend unit (GetDefendUnits; GetDefendHealth sums their health), 1 auxiliary (GetAuxiliaryUnits), 2 escaping (GetEscapingUnits).
    /// Wire: 32 bits.
    pub kind: u32,
}

impl Wire for HoldoutUnit {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.kind as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_kind = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, kind: f_kind })
    }
}

/// Nested structure PublicEventObjectiveByte.
///
/// read FUN_14007b1d0, fixed 8 bits: variant 0 of PublicEventObjectiveState (standard objectives)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventObjectiveByte {
    /// 8-bit value; 0 for a standard objective
    /// Wire: 8 bits.
    pub value: u8,
}

impl Wire for PublicEventObjectiveByte {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value = r.read_bits(8)? as u8;
        Ok(Self { value: f_value })
    }
}

/// Nested structure PublicEventCustomStatPair.
///
/// inline in FUN_14007b1f0, fixed 46 bits: one (virtual item, count) pair of a VirtualItemDepot objective
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventCustomStatPair {
    /// VirtualItem.tbl row
    /// Wire: 14 bits.
    pub virtual_item_id: u16,
    /// Wire: 32 bits.
    pub count: u32,
}

impl Wire for PublicEventCustomStatPair {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.virtual_item_id as u64, 14, "PublicEventCustomStatPair.virtual_item_id")?;
        w.put(self.count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_virtual_item_id = r.read_bits(14)? as u16;
        let f_count = r.read_bits(32)? as u32;
        Ok(Self { virtual_item_id: f_virtual_item_id, count: f_count })
    }
}

/// Nested structure PublicEventObjectiveCustomStats.
///
/// read FUN_14007b1f0: variant 3 of PublicEventObjectiveState (VirtualItemDepot objectives)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventObjectiveCustomStats {
    pub entries: Vec<PublicEventCustomStatPair>,
}

impl Wire for PublicEventObjectiveCustomStats {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.entries.len();
        w.write_count(n_count, 32, "PublicEventObjectiveCustomStats.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <PublicEventCustomStatPair as Wire>::MIN_BITS, "PublicEventObjectiveCustomStats.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(PublicEventCustomStatPair::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

/// Nested structure PublicEventObjectiveState.
///
/// read FUN_14007b2d0 (in-memory 0x28): an objective's live state in 0x0112, 0x0132 and 0x0134, applied via the objective's vtable +0x1b0
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventObjectiveState {
    /// PublicEventStatus: 0 Inactive, 1 Active, 2 Succeeded, 3 Failed (objective+0x10, GetStatus)
    /// Wire: 32 bits.
    pub status: u32,
    /// current count (objective+0x18); a bitmask for the checklist types
    /// Wire: 32 bits.
    pub count: u32,
    /// required count override (objective+0x1c); 0 = PublicEventObjective.count
    /// Wire: 32 bits.
    pub required_count: u32,
    /// 0.0..1.0 (objective+0x24; capture points and contested areas)
    pub progress_ratio: f32,
    /// secondary state word (objective+0x20; the client's own default is 3)
    /// Wire: 32 bits.
    pub extra_state: u32,
    /// the subclass payload (reader table 0x140c1edc8); 0 for a standard objective
    pub extra: PublicEventObjectiveExtra,
}

impl Wire for PublicEventObjectiveState {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 3 + PublicEventObjectiveExtra::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.status as u64, 32);
        w.put(self.count as u64, 32);
        w.put(self.required_count as u64, 32);
        w.write_f32(self.progress_ratio);
        w.put(self.extra_state as u64, 32);
        w.put(self.extra.tag() as u64, 3);
        self.extra.encode_body(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_status = r.read_bits(32)? as u32;
        let f_count = r.read_bits(32)? as u32;
        let f_required_count = r.read_bits(32)? as u32;
        let f_progress_ratio = r.read_f32()?;
        let f_extra_state = r.read_bits(32)? as u32;
        let t_extra_type = r.read_bits(3)?;
        let f_extra = PublicEventObjectiveExtra::decode_body(t_extra_type, r, "PublicEventObjectiveState.extra")?;
        Ok(Self { status: f_status, count: f_count, required_count: f_required_count, progress_ratio: f_progress_ratio, extra_state: f_extra_state, extra: f_extra })
    }
}

/// Nested structure PublicEventRegionPair.
///
/// read FUN_14007b430, fixed 31 bits: a (zone, hex group) map region of an objective
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventRegionPair {
    /// Wire: 14 bits.
    pub world_zone_id: u16,
    /// MapZoneHexGroup.tbl row
    /// Wire: 17 bits.
    pub hex_group_id: u32,
}

impl Wire for PublicEventRegionPair {
    const MIN_BITS: usize = 14 + 17;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.world_zone_id as u64, 14, "PublicEventRegionPair.world_zone_id")?;
        w.write_uint(self.hex_group_id as u64, 17, "PublicEventRegionPair.hex_group_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_world_zone_id = r.read_bits(14)? as u16;
        let f_hex_group_id = r.read_bits(17)? as u32;
        Ok(Self { world_zone_id: f_world_zone_id, hex_group_id: f_hex_group_id })
    }
}

/// Nested structure PublicEventObjectiveEntry.
///
/// read FUN_14007b490 (in-memory 0x58): one objective's full snapshot (0x0112's list, 0x0132's body)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventObjectiveEntry {
    /// PublicEventObjective.tbl row
    /// Wire: 15 bits.
    pub objective_id: u16,
    pub state: PublicEventObjectiveState,
    /// objective+0x28 (IsBusy: the tracker shows 'Paused'; flag 0x800 hides the objective while busy)
    pub is_busy: bool,
    /// the objective's elapsed ms (objective+0x38 = now - this): its countdown against PublicEventObjective.failureTimeMs
    /// Wire: 32 bits.
    pub elapsed_time_ms: u32,
    /// PublicEventObjectiveNotificationMode 0..5 (0 Normal)
    /// Wire: 32 bits.
    pub notification_mode: u32,
    /// WorldLocation2 rows (a raw block of 4-byte ids, FUN_140337160: the same bits as 32-bit values)
    pub location_ids: Vec<u32>,
    pub regions: Vec<PublicEventRegionPair>,
}

impl Wire for PublicEventObjectiveEntry {
    const MIN_BITS: usize = 15 + <PublicEventObjectiveState as Wire>::MIN_BITS + 1 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.objective_id as u64, 15, "PublicEventObjectiveEntry.objective_id")?;
        self.state.encode(w)?;
        w.write_bool(self.is_busy);
        w.put(self.elapsed_time_ms as u64, 32);
        w.put(self.notification_mode as u64, 32);
        let n_location_count = self.location_ids.len();
        w.write_count(n_location_count, 32, "PublicEventObjectiveEntry.location_count")?;
        for e in self.location_ids.iter() {
            w.put(*e as u64, 32);
        }
        let n_region_count = self.regions.len();
        w.write_count(n_region_count, 32, "PublicEventObjectiveEntry.region_count")?;
        for e in self.regions.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_objective_id = r.read_bits(15)? as u16;
        let f_state = PublicEventObjectiveState::decode(r)?;
        let f_is_busy = r.read_bool()?;
        let f_elapsed_time_ms = r.read_bits(32)? as u32;
        let f_notification_mode = r.read_bits(32)? as u32;
        let n_location_count = r.read_count(32, 32, "PublicEventObjectiveEntry.location_count")?;
        let mut f_location_ids = Vec::with_capacity(n_location_count);
        for _ in 0..n_location_count { f_location_ids.push(r.read_bits(32)? as u32); }
        let n_region_count = r.read_count(32, <PublicEventRegionPair as Wire>::MIN_BITS, "PublicEventObjectiveEntry.region_count")?;
        let mut f_regions = Vec::with_capacity(n_region_count);
        for _ in 0..n_region_count { f_regions.push(PublicEventRegionPair::decode(r)?); }
        Ok(Self { objective_id: f_objective_id, state: f_state, is_busy: f_is_busy, elapsed_time_ms: f_elapsed_time_ms, notification_mode: f_notification_mode, location_ids: f_location_ids, regions: f_regions })
    }
}

/// Nested structure PublicEventStatSet.
///
/// read FUN_14007b930 (in-memory 0x10): a bitmask-compressed stat vector; bit k set = stat slot k has the next value (bits 0..13 stats 0..13, 13 = MedalPoints; 14..17 stats 100..103; 18..23 custom 200..205)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventStatSet {
    /// Wire: 32 bits.
    pub stat_bitmask: u32,
    /// one value per set bit, in bit order (a raw block, FUN_140337160)
    pub values: Vec<u32>,
}

impl Wire for PublicEventStatSet {
    const MIN_BITS: usize = 32 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.stat_bitmask as u64, 32);
        let n_value_count = self.values.len();
        w.write_count(n_value_count, 5, "PublicEventStatSet.value_count")?;
        for e in self.values.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_stat_bitmask = r.read_bits(32)? as u32;
        let n_value_count = r.read_count(5, 32, "PublicEventStatSet.value_count")?;
        let mut f_values = Vec::with_capacity(n_value_count);
        for _ in 0..n_value_count { f_values.push(r.read_bits(32)? as u32); }
        Ok(Self { stat_bitmask: f_stat_bitmask, values: f_values })
    }
}

/// Nested structure PublicEventTeamStats.
///
/// read FUN_14007b9e0 (in-memory 0x18): one team's stats (0x00D6, 0x0130)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventTeamStats {
    /// PublicEventTeam.tbl row
    /// Wire: 14 bits.
    pub team_id: u16,
    pub stats: PublicEventStatSet,
}

impl Wire for PublicEventTeamStats {
    const MIN_BITS: usize = 14 + <PublicEventStatSet as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.team_id as u64, 14, "PublicEventTeamStats.team_id")?;
        self.stats.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_team_id = r.read_bits(14)? as u16;
        let f_stats = PublicEventStatSet::decode(r)?;
        Ok(Self { team_id: f_team_id, stats: f_stats })
    }
}

/// Nested structure PublicEventParticipantStats.
///
/// read FUN_14007ba50 (in-memory 0x30): one participant's scoreboard row (0x00D6, 0x0130)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventParticipantStats {
    /// Wire: 14 bits.
    pub team_id: u16,
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// (realm, character), FUN_1400852f0
    pub identity: CharacterIdentity,
    /// Wire: 32 bits.
    pub class_id: u32,
    /// Wire: 32 bits.
    pub path_or_faction_id: u32,
    pub stats: PublicEventStatSet,
}

impl Wire for PublicEventParticipantStats {
    const MIN_BITS: usize = 14 + 32 + <CharacterIdentity as Wire>::MIN_BITS + 32 + 32 + <PublicEventStatSet as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.team_id as u64, 14, "PublicEventParticipantStats.team_id")?;
        w.put(self.unit_id as u64, 32);
        self.identity.encode(w)?;
        w.put(self.class_id as u64, 32);
        w.put(self.path_or_faction_id as u64, 32);
        self.stats.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_team_id = r.read_bits(14)? as u16;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_identity = CharacterIdentity::decode(r)?;
        let f_class_id = r.read_bits(32)? as u32;
        let f_path_or_faction_id = r.read_bits(32)? as u32;
        let f_stats = PublicEventStatSet::decode(r)?;
        Ok(Self { team_id: f_team_id, unit_id: f_unit_id, identity: f_identity, class_id: f_class_id, path_or_faction_id: f_path_or_faction_id, stats: f_stats })
    }
}

/// Nested structure PublicEventObjectiveOutcome.
///
/// inline in FUN_14007bb80, fixed 47 bits: one objective's final status in 0x00D6 (the end screen's Completed / Missed lists)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventObjectiveOutcome {
    /// Wire: 15 bits.
    pub objective_id: u16,
    /// PublicEventStatus (2 Succeeded, 3 Failed)
    /// Wire: 32 bits.
    pub status: u32,
}

impl Wire for PublicEventObjectiveOutcome {
    const MIN_BITS: usize = 15 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.objective_id as u64, 15, "PublicEventObjectiveOutcome.objective_id")?;
        w.put(self.status as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_objective_id = r.read_bits(15)? as u16;
        let f_status = r.read_bits(32)? as u32;
        Ok(Self { objective_id: f_objective_id, status: f_status })
    }
}

/// Nested structure PublicEventVoteTally.
///
/// read FUN_14007a040, fixed 64 bits: one (choice_index, vote_count) pair in 0x06FE PublicEventVoteSync
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventVoteTally {
    /// 0-based vote option index (+0x00, 0..4)
    /// Wire: 32 bits.
    pub choice_index: u32,
    /// current tally for choice_index (+0x04)
    /// Wire: 32 bits.
    pub vote_count: u32,
}

impl Wire for PublicEventVoteTally {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.choice_index as u64, 32);
        w.put(self.vote_count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_choice_index = r.read_bits(32)? as u32;
        let f_vote_count = r.read_bits(32)? as u32;
        Ok(Self { choice_index: f_choice_index, vote_count: f_vote_count })
    }
}

/// Nested structure RewardPropertyModifier.
///
/// reader FUN_1400acd60 (in-memory 0x10): one source of a property's value, Lua tModifiers {eOwnerType, nOwnerId, nValue}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardPropertyModifier {
    /// AccountItemLib.CodeEnumRewardModifierOwner (2 System, 5 Entitlement, ...)
    /// Wire: 4 bits.
    pub owner_type: u8,
    /// the source's id
    /// Wire: 32 bits.
    pub owner_id: u32,
    /// 0..2 (3 is rejected): 1 integer, 0 and 2 float
    /// Wire: 2 bits.
    pub value_type: u8,
    /// the contribution: an integer for value_type 1, else an f32's bits
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for RewardPropertyModifier {
    const MIN_BITS: usize = 4 + 32 + 2 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.owner_type as u64, 4, "RewardPropertyModifier.owner_type")?;
        w.put(self.owner_id as u64, 32);
        w.write_uint(self.value_type as u64, 2, "RewardPropertyModifier.value_type")?;
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_owner_type = r.read_bits(4)? as u8;
        let f_owner_id = r.read_bits(32)? as u32;
        let f_value_type = r.read_bits(2)? as u8;
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { owner_type: f_owner_type, owner_id: f_owner_id, value_type: f_value_type, value: f_value })
    }
}

/// Nested structure RewardPropertyEntry.
///
/// reader FUN_1400acec0 (in-memory 0x20): one (property, object) of the character's RewardProperty tree (world+0x1c00)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardPropertyEntry {
    /// RewardProperty.tbl id (AccountItemLib.CodeEnumRewardProperty: 14 Trading, 26 BagSlots, ...)
    /// Wire: 6 bits.
    pub property_id: u8,
    /// sub-key; 0 for the global character properties
    /// Wire: 32 bits.
    pub object_id: u32,
    /// 0..2 (3 is rejected): 1 integer (Discrete), 0 and 2 float
    /// Wire: 2 bits.
    pub value_type: u8,
    /// the effective value: an integer for value_type 1, else an f32's bits
    /// Wire: 32 bits.
    pub value: u32,
    /// the breakdown (tooltips only); empty satisfies every gate
    pub modifiers: Vec<RewardPropertyModifier>,
}

impl Wire for RewardPropertyEntry {
    const MIN_BITS: usize = 6 + 32 + 2 + 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.property_id as u64, 6, "RewardPropertyEntry.property_id")?;
        w.put(self.object_id as u64, 32);
        w.write_uint(self.value_type as u64, 2, "RewardPropertyEntry.value_type")?;
        w.put(self.value as u64, 32);
        let n_modifier_count = self.modifiers.len();
        w.write_count(n_modifier_count, 8, "RewardPropertyEntry.modifier_count")?;
        for e in self.modifiers.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_property_id = r.read_bits(6)? as u8;
        let f_object_id = r.read_bits(32)? as u32;
        let f_value_type = r.read_bits(2)? as u8;
        let f_value = r.read_bits(32)? as u32;
        let n_modifier_count = r.read_count(8, <RewardPropertyModifier as Wire>::MIN_BITS, "RewardPropertyEntry.modifier_count")?;
        let mut f_modifiers = Vec::with_capacity(n_modifier_count);
        for _ in 0..n_modifier_count { f_modifiers.push(RewardPropertyModifier::decode(r)?); }
        Ok(Self { property_id: f_property_id, object_id: f_object_id, value_type: f_value_type, value: f_value, modifiers: f_modifiers })
    }
}

/// Nested structure StoreCategoryEntry.
///
/// reader FUN_1400a1170 (in-memory 0x20): a category of the catalog, linked under its parent by FUN_14044cff0 at 0x0987
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreCategoryEntry {
    pub name: WString,
    pub description: WString,
    /// 26 = the root on Live, 76 Featured, 166 Loyalty, 214 Signature-only goods, 216 NCoin top-up
    /// Wire: 32 bits.
    pub category_id: u32,
    /// 26 for a sidebar category, a sidebar category for a sub-category, 0 for the root and the hidden ones
    /// Wire: 32 bits.
    pub parent_id: u32,
    /// sort order (positive ascending, before 0)
    /// Wire: 32 bits.
    pub priority: u32,
    /// 1 = in GetCategories' sidebar tree
    pub displayable: bool,
}

impl Wire for StoreCategoryEntry {
    const MIN_BITS: usize = 8 + 8 + 32 + 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.name, "StoreCategoryEntry.name")?;
        w.write_wstring(&self.description, "StoreCategoryEntry.description")?;
        w.put(self.category_id as u64, 32);
        w.put(self.parent_id as u64, 32);
        w.put(self.priority as u64, 32);
        w.write_bool(self.displayable);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_name = r.read_wstring("StoreCategoryEntry.name")?;
        let f_description = r.read_wstring("StoreCategoryEntry.description")?;
        let f_category_id = r.read_bits(32)? as u32;
        let f_parent_id = r.read_bits(32)? as u32;
        let f_priority = r.read_bits(32)? as u32;
        let f_displayable = r.read_bool()?;
        Ok(Self { name: f_name, description: f_description, category_id: f_category_id, parent_id: f_parent_id, priority: f_priority, displayable: f_displayable })
    }
}

/// Nested structure StoreVirtualCurrencyPackage.
///
/// reader FUN_1400a1230 (in-memory 0x20): a real-money currency package (none are sent)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreVirtualCurrencyPackage {
    /// Wire: 32 bits.
    pub package_id: u32,
    pub name: WString,
    /// Wire: 32 bits.
    pub currency_amount: u32,
    pub real_price: f32,
    /// not read by FUN_1404eec80
    /// Wire: 32 bits.
    pub bonus_or_flags: u32,
}

impl Wire for StoreVirtualCurrencyPackage {
    const MIN_BITS: usize = 32 + 8 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.package_id as u64, 32);
        w.write_wstring(&self.name, "StoreVirtualCurrencyPackage.name")?;
        w.put(self.currency_amount as u64, 32);
        w.write_f32(self.real_price);
        w.put(self.bonus_or_flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_package_id = r.read_bits(32)? as u32;
        let f_name = r.read_wstring("StoreVirtualCurrencyPackage.name")?;
        let f_currency_amount = r.read_bits(32)? as u32;
        let f_real_price = r.read_f32()?;
        let f_bonus_or_flags = r.read_bits(32)? as u32;
        Ok(Self { package_id: f_package_id, name: f_name, currency_amount: f_currency_amount, real_price: f_real_price, bonus_or_flags: f_bonus_or_flags })
    }
}

/// Nested structure StoreOfferDiscount.
///
/// reader FUN_1400a0d20 (167 bits, in-memory 0x20); evaluated by FUN_14044fa30 (type 0 is ignored)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreOfferDiscount {
    /// Wire: 5 bits.
    pub currency_type: u8,
    pub discounted_price: f32,
    /// 0 None (ignored), 1 Fixed, 2 Percentage
    /// Wire: 2 bits.
    pub discount_type: u8,
    pub discount_amount: f32,
    /// Wire: 64 bits.
    pub start_filetime: u64,
    /// must be in the future (FUN_14044da90 arms the expiry timer at the earliest)
    /// Wire: 64 bits.
    pub end_filetime: u64,
}

impl Wire for StoreOfferDiscount {
    const MIN_BITS: usize = 5 + 32 + 2 + 32 + 64 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.currency_type as u64, 5, "StoreOfferDiscount.currency_type")?;
        w.write_f32(self.discounted_price);
        w.write_uint(self.discount_type as u64, 2, "StoreOfferDiscount.discount_type")?;
        w.write_f32(self.discount_amount);
        w.put(self.start_filetime as u64, 64);
        w.put(self.end_filetime as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_currency_type = r.read_bits(5)? as u8;
        let f_discounted_price = r.read_f32()?;
        let f_discount_type = r.read_bits(2)? as u8;
        let f_discount_amount = r.read_f32()?;
        let f_start_filetime = r.read_bits(64)? as u64;
        let f_end_filetime = r.read_bits(64)? as u64;
        Ok(Self { currency_type: f_currency_type, discounted_price: f_discounted_price, discount_type: f_discount_type, discount_amount: f_discount_amount, start_filetime: f_start_filetime, end_filetime: f_end_filetime })
    }
}

/// Nested structure StoreOfferItemGameItem.
///
/// reader FUN_14007c3a0: item_type 0
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreOfferItemGameItem {
    /// AccountItem.tbl id
    /// Wire: 15 bits.
    pub account_item_id: u16,
}

impl Wire for StoreOfferItemGameItem {
    const MIN_BITS: usize = 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.account_item_id as u64, 15, "StoreOfferItemGameItem.account_item_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_account_item_id = r.read_bits(15)? as u16;
        Ok(Self { account_item_id: f_account_item_id })
    }
}

/// Nested structure StoreOfferItemSubscription.
///
/// reader FUN_14007a040: item_type 1
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreOfferItemSubscription {
    /// 4 Day, 6 Month, ...
    /// Wire: 32 bits.
    pub unit_type: u32,
    /// Wire: 32 bits.
    pub duration: u32,
}

impl Wire for StoreOfferItemSubscription {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_type as u64, 32);
        w.put(self.duration as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_type = r.read_bits(32)? as u32;
        let f_duration = r.read_bits(32)? as u32;
        Ok(Self { unit_type: f_unit_type, duration: f_duration })
    }
}

/// Nested structure StoreOfferItemInt.
///
/// reader FUN_14007ab50: item_type 2 (not exposed to Lua)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreOfferItemInt {
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for StoreOfferItemInt {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { value: f_value })
    }
}

/// Nested structure StoreOfferItem.
///
/// reader FUN_1400a0c90 (in-memory 0x10): the 32-bit type indexes the reader table 0x140c1e858
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreOfferItem {
    pub target: StoreOfferItemTarget,
    /// Wire: 32 bits.
    pub count: u32,
}

impl Wire for StoreOfferItem {
    const MIN_BITS: usize = 32 + StoreOfferItemTarget::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.target.tag() as u64, 32);
        self.target.encode_body(w)?;
        w.put(self.count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let t_item_type = r.read_bits(32)?;
        let f_target = StoreOfferItemTarget::decode_body(t_item_type, r, "StoreOfferItem.target")?;
        let f_count = r.read_bits(32)? as u32;
        Ok(Self { target: f_target, count: f_count })
    }
}

/// Nested structure StoreOffer.
///
/// reader FUN_1400a0dc0 (in-memory 0x50); unpacked for Lua by FUN_1404ed920
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreOffer {
    /// Wire: 32 bits.
    pub offer_id: u32,
    pub variant_name: WString,
    pub variant_description: WString,
    /// base_prices[0] (FUN_140337160 reads the eight bytes as one 64-bit run, the same bits as two f32): Protobucks 11; 0.0 = not sold for it
    pub base_price_premium: f32,
    /// base_prices[1]: OmniBits 6 (Loyalty 8 in category 166); 0.0 = not sold for it
    pub base_price_alternative: f32,
    /// 0 AccountInventory, 1 CurrencyTopUp, 2 SubscriptionTime, 3 LoyaltyRewards
    /// Wire: 32 bits.
    pub purchase_result_display_type: u32,
    /// Windows FILETIME; must be in the future
    /// Wire: 64 bits.
    pub expiration_filetime: u64,
    /// read on China only; NA/EU derives it from category 214
    /// Wire: 8 bits.
    pub required_tier: u8,
    pub discounts: Vec<StoreOfferDiscount>,
    pub items: Vec<StoreOfferItem>,
}

impl Wire for StoreOffer {
    const MIN_BITS: usize = 32 + 8 + 8 + 32 + 32 + 32 + 64 + 8 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.offer_id as u64, 32);
        w.write_wstring(&self.variant_name, "StoreOffer.variant_name")?;
        w.write_wstring(&self.variant_description, "StoreOffer.variant_description")?;
        w.write_f32(self.base_price_premium);
        w.write_f32(self.base_price_alternative);
        w.put(self.purchase_result_display_type as u64, 32);
        w.put(self.expiration_filetime as u64, 64);
        w.put(self.required_tier as u64, 8);
        let n_discount_count = self.discounts.len();
        w.write_count(n_discount_count, 32, "StoreOffer.discount_count")?;
        for e in self.discounts.iter() {
            (*e).encode(w)?;
        }
        let n_item_count = self.items.len();
        w.write_count(n_item_count, 32, "StoreOffer.item_count")?;
        for e in self.items.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_offer_id = r.read_bits(32)? as u32;
        let f_variant_name = r.read_wstring("StoreOffer.variant_name")?;
        let f_variant_description = r.read_wstring("StoreOffer.variant_description")?;
        let f_base_price_premium = r.read_f32()?;
        let f_base_price_alternative = r.read_f32()?;
        let f_purchase_result_display_type = r.read_bits(32)? as u32;
        let f_expiration_filetime = r.read_bits(64)? as u64;
        let f_required_tier = r.read_bits(8)? as u8;
        let n_discount_count = r.read_count(32, <StoreOfferDiscount as Wire>::MIN_BITS, "StoreOffer.discount_count")?;
        let mut f_discounts = Vec::with_capacity(n_discount_count);
        for _ in 0..n_discount_count { f_discounts.push(StoreOfferDiscount::decode(r)?); }
        let n_item_count = r.read_count(32, <StoreOfferItem as Wire>::MIN_BITS, "StoreOffer.item_count")?;
        let mut f_items = Vec::with_capacity(n_item_count);
        for _ in 0..n_item_count { f_items.push(StoreOfferItem::decode(r)?); }
        Ok(Self { offer_id: f_offer_id, variant_name: f_variant_name, variant_description: f_variant_description, base_price_premium: f_base_price_premium, base_price_alternative: f_base_price_alternative, purchase_result_display_type: f_purchase_result_display_type, expiration_filetime: f_expiration_filetime, required_tier: f_required_tier, discounts: f_discounts, items: f_items })
    }
}

/// Nested structure StoreOfferGroup.
///
/// reader FUN_1400a0fa0 (in-memory 0x40): one tile of the store
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreOfferGroup {
    /// Wire: 32 bits.
    pub offer_group_id: u32,
    /// 1 New, 2 Recommended, 4 Popular, 8 LimitedTime
    /// Wire: 32 bits.
    pub display_flags: u32,
    /// empty = StoreDisplayInfo.localizedTextIdName (FUN_1404ed920)
    pub name: WString,
    pub description: WString,
    /// StoreDisplayInfo.tbl id; 0 = from the items' AccountItem.storeDisplayInfoId
    /// Wire: 14 bits.
    pub display_info_override: u16,
    pub offers: Vec<StoreOffer>,
    pub category_ids: Vec<u32>,
    /// read as raw bytes (FUN_140337160): the same bits as 32-bit values
    pub category_priorities: Vec<u32>,
}

impl Wire for StoreOfferGroup {
    const MIN_BITS: usize = 32 + 32 + 8 + 8 + 14 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.offer_group_id as u64, 32);
        w.put(self.display_flags as u64, 32);
        w.write_wstring(&self.name, "StoreOfferGroup.name")?;
        w.write_wstring(&self.description, "StoreOfferGroup.description")?;
        w.write_uint(self.display_info_override as u64, 14, "StoreOfferGroup.display_info_override")?;
        let n_offer_count = self.offers.len();
        w.write_count(n_offer_count, 32, "StoreOfferGroup.offer_count")?;
        for e in self.offers.iter() {
            (*e).encode(w)?;
        }
        let n_category_count = self.category_ids.len();
        if self.category_priorities.len() != n_category_count { return Err(EncodeError::CountMismatch { field: "StoreOfferGroup.category_count", a: n_category_count, b: self.category_priorities.len() }); }
        w.write_count(n_category_count, 32, "StoreOfferGroup.category_count")?;
        for e in self.category_ids.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.category_priorities.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_offer_group_id = r.read_bits(32)? as u32;
        let f_display_flags = r.read_bits(32)? as u32;
        let f_name = r.read_wstring("StoreOfferGroup.name")?;
        let f_description = r.read_wstring("StoreOfferGroup.description")?;
        let f_display_info_override = r.read_bits(14)? as u16;
        let n_offer_count = r.read_count(32, <StoreOffer as Wire>::MIN_BITS, "StoreOfferGroup.offer_count")?;
        let mut f_offers = Vec::with_capacity(n_offer_count);
        for _ in 0..n_offer_count { f_offers.push(StoreOffer::decode(r)?); }
        let n_category_count = r.read_count(32, (32) + (32), "StoreOfferGroup.category_count")?;
        let mut f_category_ids = Vec::with_capacity(n_category_count);
        for _ in 0..n_category_count { f_category_ids.push(r.read_bits(32)? as u32); }
        let mut f_category_priorities = Vec::with_capacity(n_category_count);
        for _ in 0..n_category_count { f_category_priorities.push(r.read_bits(32)? as u32); }
        Ok(Self { offer_group_id: f_offer_group_id, display_flags: f_display_flags, name: f_name, description: f_description, display_info_override: f_display_info_override, offers: f_offers, category_ids: f_category_ids, category_priorities: f_category_priorities })
    }
}

/// Nested structure StorePurchaseOfferCore.
///
/// writer FUN_1400acf80 (225 bits)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorePurchaseOfferCore {
    /// Wire: 32 bits.
    pub offer_id: u32,
    /// Wire: 5 bits.
    pub currency_type: u8,
    /// FUN_14006bd80
    pub unit_price: f32,
    /// Wire: 14 bits.
    pub language_id: u16,
    /// Wire: 32 bits.
    pub category_id: u32,
    pub buyer: ItemCharacterIdentity,
    /// Wire: 32 bits.
    pub quantity: u32,
}

impl Wire for StorePurchaseOfferCore {
    const MIN_BITS: usize = 32 + 5 + 32 + 14 + 32 + <ItemCharacterIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.offer_id as u64, 32);
        w.write_uint(self.currency_type as u64, 5, "StorePurchaseOfferCore.currency_type")?;
        w.write_f32(self.unit_price);
        w.write_uint(self.language_id as u64, 14, "StorePurchaseOfferCore.language_id")?;
        w.put(self.category_id as u64, 32);
        self.buyer.encode(w)?;
        w.put(self.quantity as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_offer_id = r.read_bits(32)? as u32;
        let f_currency_type = r.read_bits(5)? as u8;
        let f_unit_price = r.read_f32()?;
        let f_language_id = r.read_bits(14)? as u16;
        let f_category_id = r.read_bits(32)? as u32;
        let f_buyer = ItemCharacterIdentity::decode(r)?;
        let f_quantity = r.read_bits(32)? as u32;
        Ok(Self { offer_id: f_offer_id, currency_type: f_currency_type, unit_price: f_unit_price, language_id: f_language_id, category_id: f_category_id, buyer: f_buyer, quantity: f_quantity })
    }
}

/// Nested structure StoreHistoryEntry.
///
/// reader FUN_1400a14c0 (in-memory 0x40)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreHistoryEntry {
    /// Wire: 64 bits.
    pub purchase_id: u64,
    /// Wire: 64 bits.
    pub purchase_filetime: u64,
    /// 0 = a real-money row
    /// Wire: 5 bits.
    pub account_currency: u8,
    /// Wire: 3 bits.
    pub real_currency: u8,
    pub price: f32,
    pub name: WString,
    pub refunded: bool,
    /// Wire: 64 bits.
    pub refunded_filetime: u64,
    /// Wire: 32 bits.
    pub quantity: u32,
}

impl Wire for StoreHistoryEntry {
    const MIN_BITS: usize = 64 + 64 + 5 + 3 + 32 + 8 + 1 + 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.purchase_id as u64, 64);
        w.put(self.purchase_filetime as u64, 64);
        w.write_uint(self.account_currency as u64, 5, "StoreHistoryEntry.account_currency")?;
        w.write_uint(self.real_currency as u64, 3, "StoreHistoryEntry.real_currency")?;
        w.write_f32(self.price);
        w.write_wstring(&self.name, "StoreHistoryEntry.name")?;
        w.write_bool(self.refunded);
        w.put(self.refunded_filetime as u64, 64);
        w.put(self.quantity as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_purchase_id = r.read_bits(64)? as u64;
        let f_purchase_filetime = r.read_bits(64)? as u64;
        let f_account_currency = r.read_bits(5)? as u8;
        let f_real_currency = r.read_bits(3)? as u8;
        let f_price = r.read_f32()?;
        let f_name = r.read_wstring("StoreHistoryEntry.name")?;
        let f_refunded = r.read_bool()?;
        let f_refunded_filetime = r.read_bits(64)? as u64;
        let f_quantity = r.read_bits(32)? as u32;
        Ok(Self { purchase_id: f_purchase_id, purchase_filetime: f_purchase_filetime, account_currency: f_account_currency, real_currency: f_real_currency, price: f_price, name: f_name, refunded: f_refunded, refunded_filetime: f_refunded_filetime, quantity: f_quantity })
    }
}

/// Nested structure AccountCurrencyEntry.
///
/// inline in FUN_1400a0430 (69 bits)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountCurrencyEntry {
    /// Wire: 5 bits.
    pub currency_type: u8,
    /// Wire: 64 bits.
    pub amount: u64,
}

impl Wire for AccountCurrencyEntry {
    const MIN_BITS: usize = 5 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.currency_type as u64, 5, "AccountCurrencyEntry.currency_type")?;
        w.put(self.amount as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_currency_type = r.read_bits(5)? as u8;
        let f_amount = r.read_bits(64)? as u64;
        Ok(Self { currency_type: f_currency_type, amount: f_amount })
    }
}

/// Nested structure AccountItemRecord.
///
/// reader FUN_1400a9c20 (180 bits, in-memory 0x28)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountItemRecord {
    /// Wire: 64 bits.
    pub guid: u64,
    /// Wire: 32 bits.
    pub account_item_id: u32,
    /// not read by GetAccountItems; 0
    /// Wire: 5 bits.
    pub unknown_0c: u8,
    /// not read; 0
    pub unknown_10: bool,
    /// {0, 0} for an account-wide item
    pub identity: ItemCharacterIdentity,
}

impl Wire for AccountItemRecord {
    const MIN_BITS: usize = 64 + 32 + 5 + 1 + <ItemCharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.guid as u64, 64);
        w.put(self.account_item_id as u64, 32);
        w.write_uint(self.unknown_0c as u64, 5, "AccountItemRecord.unknown_0c")?;
        w.write_bool(self.unknown_10);
        self.identity.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guid = r.read_bits(64)? as u64;
        let f_account_item_id = r.read_bits(32)? as u32;
        let f_unknown_0c = r.read_bits(5)? as u8;
        let f_unknown_10 = r.read_bool()?;
        let f_identity = ItemCharacterIdentity::decode(r)?;
        Ok(Self { guid: f_guid, account_item_id: f_account_item_id, unknown_0c: f_unknown_0c, unknown_10: f_unknown_10, identity: f_identity })
    }
}

/// Nested structure AccountPendingItemRecord.
///
/// reader FUN_1400a9b20 (in-memory 0x60)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountPendingItemRecord {
    /// Wire: 64 bits.
    pub guid: u64,
    /// Wire: 32 bits.
    pub account_item_id: u32,
    /// Wire: 64 bits.
    pub created_filetime: u64,
    /// must not be empty (FUN_140005bf0: empty goes to a list the stock UI never shows)
    pub group_id: WString,
    /// Wire: 32 bits.
    pub can_return_flag: u32,
    /// {0, 0} for a purchase of one's own
    pub gifter: ItemCharacterIdentity,
    /// Wire: 64 bits.
    pub unknown_38: u64,
    /// 6 OmniBits disables canGift
    /// Wire: 5 bits.
    pub purchase_currency_type: u8,
    /// Wire: 64 bits.
    pub gift_return_deadline_filetime: u64,
    pub recipient: ItemCharacterIdentity,
}

impl Wire for AccountPendingItemRecord {
    const MIN_BITS: usize = 64 + 32 + 64 + 8 + 32 + <ItemCharacterIdentity as Wire>::MIN_BITS + 64 + 5 + 64 + <ItemCharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.guid as u64, 64);
        w.put(self.account_item_id as u64, 32);
        w.put(self.created_filetime as u64, 64);
        w.write_wstring(&self.group_id, "AccountPendingItemRecord.group_id")?;
        w.put(self.can_return_flag as u64, 32);
        self.gifter.encode(w)?;
        w.put(self.unknown_38 as u64, 64);
        w.write_uint(self.purchase_currency_type as u64, 5, "AccountPendingItemRecord.purchase_currency_type")?;
        w.put(self.gift_return_deadline_filetime as u64, 64);
        self.recipient.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guid = r.read_bits(64)? as u64;
        let f_account_item_id = r.read_bits(32)? as u32;
        let f_created_filetime = r.read_bits(64)? as u64;
        let f_group_id = r.read_wstring("AccountPendingItemRecord.group_id")?;
        let f_can_return_flag = r.read_bits(32)? as u32;
        let f_gifter = ItemCharacterIdentity::decode(r)?;
        let f_unknown_38 = r.read_bits(64)? as u64;
        let f_purchase_currency_type = r.read_bits(5)? as u8;
        let f_gift_return_deadline_filetime = r.read_bits(64)? as u64;
        let f_recipient = ItemCharacterIdentity::decode(r)?;
        Ok(Self { guid: f_guid, account_item_id: f_account_item_id, created_filetime: f_created_filetime, group_id: f_group_id, can_return_flag: f_can_return_flag, gifter: f_gifter, unknown_38: f_unknown_38, purchase_currency_type: f_purchase_currency_type, gift_return_deadline_filetime: f_gift_return_deadline_filetime, recipient: f_recipient })
    }
}

/// Nested structure FortunesCurrencyReward.
///
/// reader FUN_140081f00 (37 bits, in-memory 0x08): one account-currency prize entry in 0x03D2 FortunesLootPoolSnapshot
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FortunesCurrencyReward {
    /// AccountCurrencyType.tbl id (+0x00)
    /// Wire: 5 bits.
    pub account_currency_type: u8,
    /// reward amount (+0x04)
    /// Wire: 32 bits.
    pub amount: u32,
}

impl Wire for FortunesCurrencyReward {
    const MIN_BITS: usize = 5 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.account_currency_type as u64, 5, "FortunesCurrencyReward.account_currency_type")?;
        w.put(self.amount as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_account_currency_type = r.read_bits(5)? as u8;
        let f_amount = r.read_bits(32)? as u32;
        Ok(Self { account_currency_type: f_account_currency_type, amount: f_amount })
    }
}

/// Nested structure CharacterTitleEntry.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterTitleEntry {
    /// Wire: 14 bits.
    pub title_id: u16,
    pub flag_04: bool,
    pub revoked: bool,
    /// Wire: 32 bits.
    pub lifetime_remaining_ms: u32,
}

impl Wire for CharacterTitleEntry {
    const MIN_BITS: usize = 14 + 1 + 1 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.title_id as u64, 14, "CharacterTitleEntry.title_id")?;
        w.write_bool(self.flag_04);
        w.write_bool(self.revoked);
        w.put(self.lifetime_remaining_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_title_id = r.read_bits(14)? as u16;
        let f_flag_04 = r.read_bool()?;
        let f_revoked = r.read_bool()?;
        let f_lifetime_remaining_ms = r.read_bits(32)? as u32;
        Ok(Self { title_id: f_title_id, flag_04: f_flag_04, revoked: f_revoked, lifetime_remaining_ms: f_lifetime_remaining_ms })
    }
}

/// Nested structure TradeskillRecord.
///
/// reader FUN_1400a3850 (0x3C bytes): one profession as 0x0860 carries it and 0x0856 lists it
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TradeskillRecord {
    /// Tradeskill.tbl id (+0x00)
    /// Wire: 32 bits.
    pub tradeskill_id: u32,
    /// total XP (+0x04); the client derives the tier from it (TradeskillTier.requiredXp)
    /// Wire: 32 bits.
    pub xp: u32,
    /// +0x08: bit 0 = active (learned and not dropped); the client keeps only that bit
    /// Wire: 32 bits.
    pub flags: u32,
    /// +0x0C: stored at profession +0x10, no reader found; send 0
    /// Wire: 32 bits.
    pub word3: u32,
    /// +0x10: talent points earned in total (compared with TradeskillTalentTier.pointsToUnlock)
    /// Wire: 32 bits.
    pub talent_points: u32,
    /// +0x14, 40 raw bytes: the TradeskillBonus id picked in talent tier i, 0 = none
    pub talent_ids: [u32; 10],
}

impl Wire for TradeskillRecord {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 10 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.tradeskill_id as u64, 32);
        w.put(self.xp as u64, 32);
        w.put(self.flags as u64, 32);
        w.put(self.word3 as u64, 32);
        w.put(self.talent_points as u64, 32);
        for e in self.talent_ids.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_tradeskill_id = r.read_bits(32)? as u32;
        let f_xp = r.read_bits(32)? as u32;
        let f_flags = r.read_bits(32)? as u32;
        let f_word3 = r.read_bits(32)? as u32;
        let f_talent_points = r.read_bits(32)? as u32;
        let f_talent_ids = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { tradeskill_id: f_tradeskill_id, xp: f_xp, flags: f_flags, word3: f_word3, talent_points: f_talent_points, talent_ids: f_talent_ids })
    }
}

/// Nested structure SchematicCoordinate.
///
/// reader FUN_140081df0 (the registered id 0x0855 is only this element): a discovered variant's centre
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SchematicCoordinate {
    /// TradeskillSchematic2 id
    /// Wire: 32 bits.
    pub schematic_id: u32,
    pub x: f32,
    pub y: f32,
}

impl Wire for SchematicCoordinate {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.schematic_id as u64, 32);
        w.write_f32(self.x);
        w.write_f32(self.y);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_schematic_id = r.read_bits(32)? as u32;
        let f_x = r.read_f32()?;
        let f_y = r.read_f32()?;
        Ok(Self { schematic_id: f_schematic_id, x: f_x, y: f_y })
    }
}

/// Nested structure TradeskillBonusEntry.
///
/// reader FUN_1400a3af0 (the registered id 0x084B is only this element): one active TradeskillBonus effect
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TradeskillBonusEntry {
    /// TradeskillBonus enum value (tradeskillBonusEnum00..02; the client keeps 66 slots, slot >= 66 ignored) [inferred]
    /// Wire: 32 bits.
    pub slot: u32,
    /// objectIdPrimary (0 with the other two = the unfiltered slot)
    /// Wire: 32 bits.
    pub filter1: u32,
    /// objectIdSecondary
    /// Wire: 32 bits.
    pub filter2: u32,
    /// objectIdTertiary
    /// Wire: 32 bits.
    pub filter3: u32,
    /// TradeskillBonus value
    pub value: f32,
    /// TradeskillBonus valueInt
    /// Wire: 32 bits.
    pub int_value: u32,
}

impl Wire for TradeskillBonusEntry {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.slot as u64, 32);
        w.put(self.filter1 as u64, 32);
        w.put(self.filter2 as u64, 32);
        w.put(self.filter3 as u64, 32);
        w.write_f32(self.value);
        w.put(self.int_value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_slot = r.read_bits(32)? as u32;
        let f_filter1 = r.read_bits(32)? as u32;
        let f_filter2 = r.read_bits(32)? as u32;
        let f_filter3 = r.read_bits(32)? as u32;
        let f_value = r.read_f32()?;
        let f_int_value = r.read_bits(32)? as u32;
        Ok(Self { slot: f_slot, filter1: f_filter1, filter2: f_filter2, filter3: f_filter3, value: f_value, int_value: f_int_value })
    }
}

/// Nested structure AchievementRecord.
///
/// reader FUN_14008c450: one achievement's state (field meanings not yet traced)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AchievementRecord {
    /// Wire: 15 bits.
    pub achievement_id: u16,
    /// not named here
    /// Wire: 32 bits.
    pub value_a: u32,
    /// not named here
    /// Wire: 32 bits.
    pub value_b: u32,
    /// not named here
    /// Wire: 64 bits.
    pub value_c: u64,
}

impl Wire for AchievementRecord {
    const MIN_BITS: usize = 15 + 32 + 32 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.achievement_id as u64, 15, "AchievementRecord.achievement_id")?;
        w.put(self.value_a as u64, 32);
        w.put(self.value_b as u64, 32);
        w.put(self.value_c as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_achievement_id = r.read_bits(15)? as u16;
        let f_value_a = r.read_bits(32)? as u32;
        let f_value_b = r.read_bits(32)? as u32;
        let f_value_c = r.read_bits(64)? as u64;
        Ok(Self { achievement_id: f_achievement_id, value_a: f_value_a, value_b: f_value_b, value_c: f_value_c })
    }
}

/// Nested structure CharacterInitializeItem.
///
/// One 0x025E item entry: the ItemRecord FUN_14008c0d0 reads (_STRUCTS.md), then the 6-bit reason FUN_14008cee0 adds at record offset a8
///
/// Client functions: read `FUN_14008cee0 (reason), FUN_14008c0d0 (record)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterInitializeItem {
    pub record: ItemRecord,
    /// Wire: 6 bits.
    pub reason: u8,
}

impl Wire for CharacterInitializeItem {
    const MIN_BITS: usize = <ItemRecord as Wire>::MIN_BITS + 6;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.record.encode(w)?;
        w.write_uint(self.reason as u64, 6, "CharacterInitializeItem.reason")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_record = ItemRecord::decode(r)?;
        let f_reason = r.read_bits(6)? as u8;
        Ok(Self { record: f_record, reason: f_reason })
    }
}

/// Nested structure IdPairList.
///
/// 0x025E record_b0: 14-bit value, 16-bit count, then that many (14-bit, 32-bit) pairs
///
/// Client functions: read `FUN_1400ab910`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IdPairList {
    /// Wire: 14 bits.
    pub id: u16,
    pub pairs: Vec<IdValue32>,
}

impl Wire for IdPairList {
    const MIN_BITS: usize = 14 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.id as u64, 14, "IdPairList.id")?;
        let n_count = self.pairs.len();
        w.write_count(n_count, 16, "IdPairList.count")?;
        for e in self.pairs.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_id = r.read_bits(14)? as u16;
        let n_count = r.read_count(16, <IdValue32 as Wire>::MIN_BITS, "IdPairList.count")?;
        let mut f_pairs = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_pairs.push(IdValue32::decode(r)?); }
        Ok(Self { id: f_id, pairs: f_pairs })
    }
}

/// Nested structure IdValue32.
///
/// 14-bit value then 32-bit value
///
/// Client functions: read `FUN_1400ab910 / FUN_14008cee0 (inline)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IdValue32 {
    /// Wire: 14 bits.
    pub id: u16,
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for IdValue32 {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.id as u64, 14, "IdValue32.id")?;
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_id = r.read_bits(14)? as u16;
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { id: f_id, value: f_value })
    }
}

/// Nested structure InitRecordC8.
///
/// 0x025E records_c8 element: 32, 18, 5, 5 bits
///
/// Client functions: read `FUN_14008cdf0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InitRecordC8 {
    /// Wire: 32 bits.
    pub value_0: u32,
    /// Wire: 18 bits.
    pub value_1: u32,
    /// Wire: 5 bits.
    pub value_2: u8,
    /// Wire: 5 bits.
    pub value_3: u8,
}

impl Wire for InitRecordC8 {
    const MIN_BITS: usize = 32 + 18 + 5 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value_0 as u64, 32);
        w.write_uint(self.value_1 as u64, 18, "InitRecordC8.value_1")?;
        w.write_uint(self.value_2 as u64, 5, "InitRecordC8.value_2")?;
        w.write_uint(self.value_3 as u64, 5, "InitRecordC8.value_3")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value_0 = r.read_bits(32)? as u32;
        let f_value_1 = r.read_bits(18)? as u32;
        let f_value_2 = r.read_bits(5)? as u8;
        let f_value_3 = r.read_bits(5)? as u8;
        Ok(Self { value_0: f_value_0, value_1: f_value_1, value_2: f_value_2, value_3: f_value_3 })
    }
}

/// Nested structure ActionSetTierRequest.
///
/// 0x00B1 staged tier edit: the ability and its requested absolute tier
///
/// Client functions: write `FUN_14008a810`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActionSetTierRequest {
    /// Wire: 18 bits.
    pub spell4_base_id: u32,
    /// Wire: 8 bits.
    pub tier: u8,
}

impl Wire for ActionSetTierRequest {
    const MIN_BITS: usize = 18 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spell4_base_id as u64, 18, "ActionSetTierRequest.spell4_base_id")?;
        w.put(self.tier as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spell4_base_id = r.read_bits(18)? as u32;
        let f_tier = r.read_bits(8)? as u8;
        Ok(Self { spell4_base_id: f_spell4_base_id, tier: f_tier })
    }
}

/// Nested structure Guid16.
///
/// Client functions: read `FUN_1400a8900`; write `FUN_1400a8780`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Guid16 {
    /// GUID Data1 (the client builds these with UuidFromStringA in FUN_14003a620, so the layout is Data1/Data2/Data3/Data4)
    /// Wire: 32 bits.
    pub data1: u32,
    /// GUID Data2
    /// Wire: 16 bits.
    pub data2: u16,
    /// GUID Data3
    /// Wire: 16 bits.
    pub data3: u16,
    /// GUID Data4, raw bytes (FUN_140337160, unaligned)
    pub data4: [u8; 8],
}

impl Wire for Guid16 {
    const MIN_BITS: usize = 32 + 16 + 16 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.data1 as u64, 32);
        w.put(self.data2 as u64, 16);
        w.put(self.data3 as u64, 16);
        w.write_bytes(&self.data4);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_data1 = r.read_bits(32)? as u32;
        let f_data2 = r.read_bits(16)? as u16;
        let f_data3 = r.read_bits(16)? as u16;
        let mut f_data4 = [0u8; 8];
        r.read_bytes_into(&mut f_data4)?;
        Ok(Self { data1: f_data1, data2: f_data2, data3: f_data3, data4: f_data4 })
    }
}

/// Nested structure HostPort.
///
/// Client functions: read `FUN_1400a8980`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HostPort {
    /// IPv4 address; passed with the port to FUN_140334bb0 to build the connect address (FUN_1400461e0)
    /// Wire: 32 bits.
    pub ip: u32,
    /// TCP port
    /// Wire: 16 bits.
    pub port: u16,
}

impl Wire for HostPort {
    const MIN_BITS: usize = 32 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.ip as u64, 32);
        w.put(self.port as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_ip = r.read_bits(32)? as u32;
        let f_port = r.read_bits(16)? as u16;
        Ok(Self { ip: f_ip, port: f_port })
    }
}

/// Nested structure RealmEntry.
///
/// Client functions: read `FUN_1400ac130`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmEntry {
    /// realm id. FUN_140045b70 compares entry+0 with the current realm id (DAT_140c635f0+0x1680) and sends it in 0x07DF; Lua key nRealmId
    /// Wire: 32 bits.
    pub realm_id: u32,
    /// realm name (Lua key strName)
    pub name: WString,
    /// not resolved; candidates from the Lua keys GetRealmList builds: nPopulation, nCount
    /// Wire: 32 bits.
    pub unknown_10: u32,
    /// not resolved (see unknown_10)
    /// Wire: 32 bits.
    pub unknown_14: u32,
    /// 2-bit enum; candidates nRealmStatus (PreGameLib.CodeEnumRealmStatus) or nRealmPVPType (CodeEnumRealmPVPType). The copy into the 0x68-byte client entry (FUN_1400a7cf0) was not read
    /// Wire: 2 bits.
    pub unknown_18: u8,
    /// 3-bit enum, see unknown_18
    /// Wire: 3 bits.
    pub unknown_1c: u8,
    /// 3-bit enum, see unknown_18
    /// Wire: 3 bits.
    pub unknown_20: u8,
    /// Wire: 32 bits.
    pub unknown_24: u32,
    /// raw 16 bytes (FUN_140337160)
    pub unknown_28: [u8; 16],
    /// nested, see RealmNote
    pub note: RealmNote,
    /// Wire: 16 bits.
    pub unknown_50: u16,
    /// Wire: 16 bits.
    pub unknown_52: u16,
    /// Wire: 16 bits.
    pub unknown_54: u16,
    /// Wire: 16 bits.
    pub unknown_56: u16,
}

impl Wire for RealmEntry {
    const MIN_BITS: usize = 32 + 8 + 32 + 32 + 2 + 3 + 3 + 32 + 128 + <RealmNote as Wire>::MIN_BITS + 16 + 16 + 16 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.realm_id as u64, 32);
        w.write_wstring(&self.name, "RealmEntry.name")?;
        w.put(self.unknown_10 as u64, 32);
        w.put(self.unknown_14 as u64, 32);
        w.write_uint(self.unknown_18 as u64, 2, "RealmEntry.unknown_18")?;
        w.write_uint(self.unknown_1c as u64, 3, "RealmEntry.unknown_1c")?;
        w.write_uint(self.unknown_20 as u64, 3, "RealmEntry.unknown_20")?;
        w.put(self.unknown_24 as u64, 32);
        w.write_bytes(&self.unknown_28);
        self.note.encode(w)?;
        w.put(self.unknown_50 as u64, 16);
        w.put(self.unknown_52 as u64, 16);
        w.put(self.unknown_54 as u64, 16);
        w.put(self.unknown_56 as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_realm_id = r.read_bits(32)? as u32;
        let f_name = r.read_wstring("RealmEntry.name")?;
        let f_unknown_10 = r.read_bits(32)? as u32;
        let f_unknown_14 = r.read_bits(32)? as u32;
        let f_unknown_18 = r.read_bits(2)? as u8;
        let f_unknown_1c = r.read_bits(3)? as u8;
        let f_unknown_20 = r.read_bits(3)? as u8;
        let f_unknown_24 = r.read_bits(32)? as u32;
        let mut f_unknown_28 = [0u8; 16];
        r.read_bytes_into(&mut f_unknown_28)?;
        let f_note = RealmNote::decode(r)?;
        let f_unknown_50 = r.read_bits(16)? as u16;
        let f_unknown_52 = r.read_bits(16)? as u16;
        let f_unknown_54 = r.read_bits(16)? as u16;
        let f_unknown_56 = r.read_bits(16)? as u16;
        Ok(Self { realm_id: f_realm_id, name: f_name, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_24: f_unknown_24, unknown_28: f_unknown_28, note: f_note, unknown_50: f_unknown_50, unknown_52: f_unknown_52, unknown_54: f_unknown_54, unknown_56: f_unknown_56 })
    }
}

/// Nested structure RealmNote.
///
/// Client functions: read `FUN_1400abc00`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmNote {
    /// Wire: 14 bits.
    pub unknown_0: u16,
    /// Wire: 32 bits.
    pub unknown_4: u32,
    /// likely the realm note shown by RealmSelect (Lua key strNote in FUN_140046790); not confirmed field-by-field
    pub text: WString,
    /// Wire: 64 bits.
    pub unknown_10: u64,
}

impl Wire for RealmNote {
    const MIN_BITS: usize = 14 + 32 + 8 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.unknown_0 as u64, 14, "RealmNote.unknown_0")?;
        w.put(self.unknown_4 as u64, 32);
        w.write_wstring(&self.text, "RealmNote.text")?;
        w.put(self.unknown_10 as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(14)? as u16;
        let f_unknown_4 = r.read_bits(32)? as u32;
        let f_text = r.read_wstring("RealmNote.text")?;
        let f_unknown_10 = r.read_bits(64)? as u64;
        Ok(Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, text: f_text, unknown_10: f_unknown_10 })
    }
}

/// Nested structure RealmMessageGroup.
///
/// Client functions: read `FUN_1400ac590`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmMessageGroup {
    /// Wire: 32 bits.
    pub unknown_0: u32,
    /// realm messages; FUN_140045e30 copies them into the list PreGameLib.GetLastRealmMessages returns
    pub messages: Vec<WString>,
}

impl Wire for RealmMessageGroup {
    const MIN_BITS: usize = 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 32);
        let n_count = self.messages.len();
        w.write_count(n_count, 8, "RealmMessageGroup.count")?;
        for e in self.messages.iter() {
            w.write_wstring(&(*e), "RealmMessageGroup.messages")?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(32)? as u32;
        let n_count = r.read_count(8, 8, "RealmMessageGroup.count")?;
        let mut f_messages = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_messages.push(r.read_wstring("RealmMessageGroup.messages")?); }
        Ok(Self { unknown_0: f_unknown_0, messages: f_messages })
    }
}

/// Nested structure CharacterEntry.
///
/// Client functions: read `FUN_14007f720`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterEntry {
    /// character id; the id FUN_140024d60 (SelectCharacter) sends in 0x07DD and FUN_140022190 matches on rename
    /// Wire: 64 bits.
    pub character_id: u64,
    /// character name (copied to the client entry at +8, Lua tChar.strName)
    pub name: WString,
    /// 2-bit; candidate idGender
    /// Wire: 2 bits.
    pub unknown_10: u8,
    /// 5-bit; candidate idRace
    /// Wire: 5 bits.
    pub unknown_14: u8,
    /// 5-bit; candidate idClass
    /// Wire: 5 bits.
    pub unknown_18: u8,
    /// candidate idFaction or nLevel
    /// Wire: 32 bits.
    pub unknown_1c: u32,
    /// candidate idFaction or nLevel
    /// Wire: 32 bits.
    pub unknown_20: u32,
    /// see Visual16
    pub visuals_a: Vec<Visual16>,
    /// see Visual16
    pub visuals_b: Vec<Visual16>,
    /// 15-bit id
    /// Wire: 15 bits.
    pub unknown_40: u16,
    /// 15-bit id
    /// Wire: 15 bits.
    pub unknown_44: u16,
    /// 14-bit id; candidate zone/world (Lua tChar.strZone is a string the client resolves)
    /// Wire: 14 bits.
    pub unknown_48: u16,
    /// five 32-bit reads via FUN_1400ab810; likely position/rotation of the character on the select screen; not confirmed
    pub unknown_4c: [f32; 5],
    /// 3-bit; candidate idPath (4 paths)
    /// Wire: 3 bits.
    pub unknown_60: u8,
    pub unknown_64: bool,
    pub unknown_68: bool,
    /// Wire: 32 bits.
    pub unknown_6c: u32,
    /// raw u32 array (FUN_140337160, count*4 bytes)
    pub custom_labels: Vec<u32>,
    /// raw u32 array
    pub custom_values: Vec<u32>,
    /// raw 32-bit array (float or u32 not determined from the reader)
    /// Spec question: element type (f32 or u32) not determined from the reader; kept as raw u32 bits
    pub bones: Vec<u32>,
    /// 32-bit read (FUN_14006c1c0)
    /// Wire: 32 bits.
    /// Spec question: 32-bit read (FUN_14006c1c0) shared by u32 and f32; the spec does not say which, kept as raw u32 bits
    pub unknown_98: u32,
}

impl Wire for CharacterEntry {
    const MIN_BITS: usize = 64 + 8 + 2 + 5 + 5 + 32 + 32 + 32 + 32 + 15 + 15 + 14 + 5 * (32) + 3 + 1 + 1 + 32 + 4 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.character_id as u64, 64);
        w.write_wstring(&self.name, "CharacterEntry.name")?;
        w.write_uint(self.unknown_10 as u64, 2, "CharacterEntry.unknown_10")?;
        w.write_uint(self.unknown_14 as u64, 5, "CharacterEntry.unknown_14")?;
        w.write_uint(self.unknown_18 as u64, 5, "CharacterEntry.unknown_18")?;
        w.put(self.unknown_1c as u64, 32);
        w.put(self.unknown_20 as u64, 32);
        let n_count_a = self.visuals_a.len();
        w.write_count(n_count_a, 32, "CharacterEntry.count_a")?;
        for e in self.visuals_a.iter() {
            (*e).encode(w)?;
        }
        let n_count_b = self.visuals_b.len();
        w.write_count(n_count_b, 32, "CharacterEntry.count_b")?;
        for e in self.visuals_b.iter() {
            (*e).encode(w)?;
        }
        w.write_uint(self.unknown_40 as u64, 15, "CharacterEntry.unknown_40")?;
        w.write_uint(self.unknown_44 as u64, 15, "CharacterEntry.unknown_44")?;
        w.write_uint(self.unknown_48 as u64, 14, "CharacterEntry.unknown_48")?;
        for e in self.unknown_4c.iter() {
            w.write_f32(*e);
        }
        w.write_uint(self.unknown_60 as u64, 3, "CharacterEntry.unknown_60")?;
        w.write_bool(self.unknown_64);
        w.write_bool(self.unknown_68);
        w.put(self.unknown_6c as u64, 32);
        let n_custom_count = self.custom_labels.len();
        if self.custom_values.len() != n_custom_count { return Err(EncodeError::CountMismatch { field: "CharacterEntry.custom_count", a: n_custom_count, b: self.custom_values.len() }); }
        w.write_count(n_custom_count, 4, "CharacterEntry.custom_count")?;
        for e in self.custom_labels.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.custom_values.iter() {
            w.put(*e as u64, 32);
        }
        let n_bone_count = self.bones.len();
        w.write_count(n_bone_count, 32, "CharacterEntry.bone_count")?;
        for e in self.bones.iter() {
            w.put(*e as u64, 32);
        }
        w.put(self.unknown_98 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_id = r.read_bits(64)? as u64;
        let f_name = r.read_wstring("CharacterEntry.name")?;
        let f_unknown_10 = r.read_bits(2)? as u8;
        let f_unknown_14 = r.read_bits(5)? as u8;
        let f_unknown_18 = r.read_bits(5)? as u8;
        let f_unknown_1c = r.read_bits(32)? as u32;
        let f_unknown_20 = r.read_bits(32)? as u32;
        let n_count_a = r.read_count(32, <Visual16 as Wire>::MIN_BITS, "CharacterEntry.count_a")?;
        let mut f_visuals_a = Vec::with_capacity(n_count_a);
        for _ in 0..n_count_a { f_visuals_a.push(Visual16::decode(r)?); }
        let n_count_b = r.read_count(32, <Visual16 as Wire>::MIN_BITS, "CharacterEntry.count_b")?;
        let mut f_visuals_b = Vec::with_capacity(n_count_b);
        for _ in 0..n_count_b { f_visuals_b.push(Visual16::decode(r)?); }
        let f_unknown_40 = r.read_bits(15)? as u16;
        let f_unknown_44 = r.read_bits(15)? as u16;
        let f_unknown_48 = r.read_bits(14)? as u16;
        let f_unknown_4c = [r.read_f32()?, r.read_f32()?, r.read_f32()?, r.read_f32()?, r.read_f32()?];
        let f_unknown_60 = r.read_bits(3)? as u8;
        let f_unknown_64 = r.read_bool()?;
        let f_unknown_68 = r.read_bool()?;
        let f_unknown_6c = r.read_bits(32)? as u32;
        let n_custom_count = r.read_count(4, (32) + (32), "CharacterEntry.custom_count")?;
        let mut f_custom_labels = Vec::with_capacity(n_custom_count);
        for _ in 0..n_custom_count { f_custom_labels.push(r.read_bits(32)? as u32); }
        let mut f_custom_values = Vec::with_capacity(n_custom_count);
        for _ in 0..n_custom_count { f_custom_values.push(r.read_bits(32)? as u32); }
        let n_bone_count = r.read_count(32, 32, "CharacterEntry.bone_count")?;
        let mut f_bones = Vec::with_capacity(n_bone_count);
        for _ in 0..n_bone_count { f_bones.push(r.read_bits(32)? as u32); }
        let f_unknown_98 = r.read_bits(32)? as u32;
        Ok(Self { character_id: f_character_id, name: f_name, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, visuals_a: f_visuals_a, visuals_b: f_visuals_b, unknown_40: f_unknown_40, unknown_44: f_unknown_44, unknown_48: f_unknown_48, unknown_4c: f_unknown_4c, unknown_60: f_unknown_60, unknown_64: f_unknown_64, unknown_68: f_unknown_68, unknown_6c: f_unknown_6c, custom_labels: f_custom_labels, custom_values: f_custom_values, bones: f_bones, unknown_98: f_unknown_98 })
    }
}

/// Nested structure Visual16.
///
/// Client functions: read `FUN_1400ab890`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Visual16 {
    /// 7-bit
    /// Wire: 7 bits.
    pub unknown_0: u8,
    /// 15-bit
    /// Wire: 15 bits.
    pub unknown_4: u16,
    /// 14-bit
    /// Wire: 14 bits.
    pub unknown_8: u16,
    /// Wire: 32 bits.
    pub unknown_c: u32,
}

impl Wire for Visual16 {
    const MIN_BITS: usize = 7 + 15 + 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.unknown_0 as u64, 7, "Visual16.unknown_0")?;
        w.write_uint(self.unknown_4 as u64, 15, "Visual16.unknown_4")?;
        w.write_uint(self.unknown_8 as u64, 14, "Visual16.unknown_8")?;
        w.put(self.unknown_c as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(7)? as u8;
        let f_unknown_4 = r.read_bits(15)? as u16;
        let f_unknown_8 = r.read_bits(14)? as u16;
        let f_unknown_c = r.read_bits(32)? as u32;
        Ok(Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c })
    }
}

/// Nested structure CreateOption64.
///
/// Client functions: read `FUN_14007f510`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CreateOption64 {
    /// Wire: 64 bits.
    pub unknown_0: u64,
    /// Wire: 32 bits.
    pub unknown_8: u32,
    pub name: WString,
    /// Wire: 32 bits.
    pub unknown_18: u32,
    /// Wire: 14 bits.
    pub unknown_1c: u16,
    /// Wire: 14 bits.
    pub unknown_20: u16,
    /// Wire: 2 bits.
    pub unknown_24: u8,
    /// Wire: 14 bits.
    pub unknown_28: u16,
    /// Wire: 3 bits.
    pub unknown_2c: u8,
    /// Wire: 15 bits.
    pub unknown_30: u16,
    /// Wire: 15 bits.
    pub unknown_34: u16,
    /// 32-bit read (FUN_14006c1c0)
    /// Wire: 32 bits.
    /// Spec question: 32-bit read (FUN_14006c1c0) shared by u32 and f32; the spec does not say which, kept as raw u32 bits
    pub unknown_38: u32,
}

impl Wire for CreateOption64 {
    const MIN_BITS: usize = 64 + 32 + 8 + 32 + 14 + 14 + 2 + 14 + 3 + 15 + 15 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 64);
        w.put(self.unknown_8 as u64, 32);
        w.write_wstring(&self.name, "CreateOption64.name")?;
        w.put(self.unknown_18 as u64, 32);
        w.write_uint(self.unknown_1c as u64, 14, "CreateOption64.unknown_1c")?;
        w.write_uint(self.unknown_20 as u64, 14, "CreateOption64.unknown_20")?;
        w.write_uint(self.unknown_24 as u64, 2, "CreateOption64.unknown_24")?;
        w.write_uint(self.unknown_28 as u64, 14, "CreateOption64.unknown_28")?;
        w.write_uint(self.unknown_2c as u64, 3, "CreateOption64.unknown_2c")?;
        w.write_uint(self.unknown_30 as u64, 15, "CreateOption64.unknown_30")?;
        w.write_uint(self.unknown_34 as u64, 15, "CreateOption64.unknown_34")?;
        w.put(self.unknown_38 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_name = r.read_wstring("CreateOption64.name")?;
        let f_unknown_18 = r.read_bits(32)? as u32;
        let f_unknown_1c = r.read_bits(14)? as u16;
        let f_unknown_20 = r.read_bits(14)? as u16;
        let f_unknown_24 = r.read_bits(2)? as u8;
        let f_unknown_28 = r.read_bits(14)? as u16;
        let f_unknown_2c = r.read_bits(3)? as u8;
        let f_unknown_30 = r.read_bits(15)? as u16;
        let f_unknown_34 = r.read_bits(15)? as u16;
        let f_unknown_38 = r.read_bits(32)? as u32;
        Ok(Self { unknown_0: f_unknown_0, unknown_8: f_unknown_8, name: f_name, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_24: f_unknown_24, unknown_28: f_unknown_28, unknown_2c: f_unknown_2c, unknown_30: f_unknown_30, unknown_34: f_unknown_34, unknown_38: f_unknown_38 })
    }
}

/// Nested structure HardwareA.
///
/// Client functions: write `FUN_14007d9c0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HardwareA {
    pub text_0: WString,
    pub text_8: WString,
    pub text_10: WString,
    /// Wire: 32 bits.
    pub unknown_18: u32,
    /// Wire: 32 bits.
    pub unknown_1c: u32,
    /// Wire: 32 bits.
    pub unknown_20: u32,
    /// Wire: 32 bits.
    pub unknown_24: u32,
    /// Wire: 32 bits.
    pub unknown_28: u32,
}

impl Wire for HardwareA {
    const MIN_BITS: usize = 8 + 8 + 8 + 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.text_0, "HardwareA.text_0")?;
        w.write_wstring(&self.text_8, "HardwareA.text_8")?;
        w.write_wstring(&self.text_10, "HardwareA.text_10")?;
        w.put(self.unknown_18 as u64, 32);
        w.put(self.unknown_1c as u64, 32);
        w.put(self.unknown_20 as u64, 32);
        w.put(self.unknown_24 as u64, 32);
        w.put(self.unknown_28 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_text_0 = r.read_wstring("HardwareA.text_0")?;
        let f_text_8 = r.read_wstring("HardwareA.text_8")?;
        let f_text_10 = r.read_wstring("HardwareA.text_10")?;
        let f_unknown_18 = r.read_bits(32)? as u32;
        let f_unknown_1c = r.read_bits(32)? as u32;
        let f_unknown_20 = r.read_bits(32)? as u32;
        let f_unknown_24 = r.read_bits(32)? as u32;
        let f_unknown_28 = r.read_bits(32)? as u32;
        Ok(Self { text_0: f_text_0, text_8: f_text_8, text_10: f_text_10, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_24: f_unknown_24, unknown_28: f_unknown_28 })
    }
}

/// Nested structure HardwareB.
///
/// Client functions: write `FUN_14007da70`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HardwareB {
    pub text_0: WString,
    /// Wire: 32 bits.
    pub unknown_8: u32,
    /// Wire: 32 bits.
    pub unknown_c: u32,
    /// Wire: 32 bits.
    pub unknown_10: u32,
    /// Wire: 32 bits.
    pub unknown_14: u32,
    /// Wire: 32 bits.
    pub unknown_18: u32,
}

impl Wire for HardwareB {
    const MIN_BITS: usize = 8 + 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.text_0, "HardwareB.text_0")?;
        w.put(self.unknown_8 as u64, 32);
        w.put(self.unknown_c as u64, 32);
        w.put(self.unknown_10 as u64, 32);
        w.put(self.unknown_14 as u64, 32);
        w.put(self.unknown_18 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_text_0 = r.read_wstring("HardwareB.text_0")?;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_unknown_c = r.read_bits(32)? as u32;
        let f_unknown_10 = r.read_bits(32)? as u32;
        let f_unknown_14 = r.read_bits(32)? as u32;
        let f_unknown_18 = r.read_bits(32)? as u32;
        Ok(Self { text_0: f_text_0, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18 })
    }
}

/// Nested structure HardwareC.
///
/// Client functions: write `FUN_14007d4a0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HardwareC {
    /// Wire: 32 bits.
    pub unknown_0: u32,
    /// Wire: 32 bits.
    pub unknown_4: u32,
    /// Wire: 32 bits.
    pub unknown_8: u32,
    /// Wire: 32 bits.
    pub unknown_c: u32,
}

impl Wire for HardwareC {
    const MIN_BITS: usize = 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 32);
        w.put(self.unknown_4 as u64, 32);
        w.put(self.unknown_8 as u64, 32);
        w.put(self.unknown_c as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(32)? as u32;
        let f_unknown_4 = r.read_bits(32)? as u32;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_unknown_c = r.read_bits(32)? as u32;
        Ok(Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c })
    }
}

/// Nested structure Vector3.
///
/// Client functions: read `FUN_1400a8a30`; write `FUN_1400a89e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Vector3 {
    pub x: f32,
    /// height: the client's fall and floor checks compare this component (unit+0x11e4)
    pub y: f32,
    pub z: f32,
}

impl Wire for Vector3 {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_f32(self.x);
        w.write_f32(self.y);
        w.write_f32(self.z);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_x = r.read_f32()?;
        let f_y = r.read_f32()?;
        let f_z = r.read_f32()?;
        Ok(Self { x: f_x, y: f_y, z: f_z })
    }
}

/// Nested structure HalfVector3.
///
/// Client functions: read `FUN_1400a8b70`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HalfVector3 {
    /// half float
    pub x: F16,
    /// half float
    pub y: F16,
    /// half float
    pub z: F16,
}

impl Wire for HalfVector3 {
    const MIN_BITS: usize = 16 + 16 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.x.0 as u64, 16);
        w.put(self.y.0 as u64, 16);
        w.put(self.z.0 as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_x = F16(r.read_bits(16)? as u16);
        let f_y = F16(r.read_bits(16)? as u16);
        let f_z = F16(r.read_bits(16)? as u16);
        Ok(Self { x: f_x, y: f_y, z: f_z })
    }
}

/// Nested structure Half.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Half {
    /// half float
    pub value: F16,
}

impl Wire for Half {
    const MIN_BITS: usize = 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value.0 as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value = F16(r.read_bits(16)? as u16);
        Ok(Self { value: f_value })
    }
}

/// Nested structure LogoutInfo.
///
/// Client functions: read `FUN_1400ad1b0`.
#[derive(Debug, Clone, PartialEq)]
pub struct LogoutInfo {
    /// read by GetGameExitInfo as a number stored under the Lua key at 0x140b41be8 (key text not read)
    /// Wire: 32 bits.
    pub unknown_0: u32,
    /// Wire: 32 bits.
    pub unknown_4: u32,
    /// raw bytes (FUN_140337160, unaligned). GetGameExitInfo walks 8-byte entries from here and adds one Lua row per non-zero entry; entry layout not derived
    pub unknown_8: [u8; 120],
    /// raw bytes; not derived
    pub unknown_80: [u8; 152],
}

impl Default for LogoutInfo {
    fn default() -> Self {
        Self {
            unknown_0: Default::default(),
            unknown_4: Default::default(),
            unknown_8: [0u8; 120],
            unknown_80: [0u8; 152],
        }
    }
}

impl Wire for LogoutInfo {
    const MIN_BITS: usize = 32 + 32 + 960 + 1216;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 32);
        w.put(self.unknown_4 as u64, 32);
        w.write_bytes(&self.unknown_8);
        w.write_bytes(&self.unknown_80);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(32)? as u32;
        let f_unknown_4 = r.read_bits(32)? as u32;
        let mut f_unknown_8 = [0u8; 120];
        r.read_bytes_into(&mut f_unknown_8)?;
        let mut f_unknown_80 = [0u8; 152];
        r.read_bytes_into(&mut f_unknown_80)?;
        Ok(Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_80: f_unknown_80 })
    }
}

/// Nested structure DestroyEventInfo.
///
/// Client functions: read `FUN_1400a4920`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DestroyEventInfo {
    /// the unit the handler removes (message dword 2)
    /// Wire: 32 bits.
    pub removed_unit_id: u32,
    /// message dword 3; FUN_1403da850 / FUN_1403dab40 take it as the kind of cause; value 7 makes the handler look `cause_id` up as an item
    /// Wire: 32 bits.
    pub cause_type: u32,
    /// message dword 4; id within `cause_type`
    /// Wire: 32 bits.
    pub cause_id: u32,
    /// message dword 5; third argument of FUN_1403da850
    /// Wire: 32 bits.
    pub unknown_c: u32,
    pub unknown_10: bool,
    pub unknown_14: bool,
    pub unknown_18: bool,
    pub unknown_1c: bool,
    /// Wire: 32 bits.
    pub unknown_20: u32,
    /// Wire: 64 bits.
    pub unknown_28: u64,
    /// Wire: 32 bits.
    pub unknown_30: u32,
    /// message dword 0xF; last argument of FUN_1403dab40
    /// Wire: 32 bits.
    pub unknown_34: u32,
    /// see DestroyEventEntry
    pub entries: Vec<DestroyEventEntry>,
}

impl Wire for DestroyEventInfo {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 1 + 1 + 1 + 1 + 32 + 64 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.removed_unit_id as u64, 32);
        w.put(self.cause_type as u64, 32);
        w.put(self.cause_id as u64, 32);
        w.put(self.unknown_c as u64, 32);
        w.write_bool(self.unknown_10);
        w.write_bool(self.unknown_14);
        w.write_bool(self.unknown_18);
        w.write_bool(self.unknown_1c);
        w.put(self.unknown_20 as u64, 32);
        w.put(self.unknown_28 as u64, 64);
        w.put(self.unknown_30 as u64, 32);
        w.put(self.unknown_34 as u64, 32);
        let n_entry_count = self.entries.len();
        w.write_count(n_entry_count, 32, "DestroyEventInfo.entry_count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_removed_unit_id = r.read_bits(32)? as u32;
        let f_cause_type = r.read_bits(32)? as u32;
        let f_cause_id = r.read_bits(32)? as u32;
        let f_unknown_c = r.read_bits(32)? as u32;
        let f_unknown_10 = r.read_bool()?;
        let f_unknown_14 = r.read_bool()?;
        let f_unknown_18 = r.read_bool()?;
        let f_unknown_1c = r.read_bool()?;
        let f_unknown_20 = r.read_bits(32)? as u32;
        let f_unknown_28 = r.read_bits(64)? as u64;
        let f_unknown_30 = r.read_bits(32)? as u32;
        let f_unknown_34 = r.read_bits(32)? as u32;
        let n_entry_count = r.read_count(32, <DestroyEventEntry as Wire>::MIN_BITS, "DestroyEventInfo.entry_count")?;
        let mut f_entries = Vec::with_capacity(n_entry_count);
        for _ in 0..n_entry_count { f_entries.push(DestroyEventEntry::decode(r)?); }
        Ok(Self { removed_unit_id: f_removed_unit_id, cause_type: f_cause_type, cause_id: f_cause_id, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_28: f_unknown_28, unknown_30: f_unknown_30, unknown_34: f_unknown_34, entries: f_entries })
    }
}

/// Nested structure DestroyEventEntry.
///
/// Client functions: read `FUN_1400852f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DestroyEventEntry {
    /// Wire: 14 bits.
    pub unknown_0: u16,
    /// Wire: 64 bits.
    pub unknown_8: u64,
}

impl Wire for DestroyEventEntry {
    const MIN_BITS: usize = 14 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.unknown_0 as u64, 14, "DestroyEventEntry.unknown_0")?;
        w.put(self.unknown_8 as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(14)? as u16;
        let f_unknown_8 = r.read_bits(64)? as u64;
        Ok(Self { unknown_0: f_unknown_0, unknown_8: f_unknown_8 })
    }
}

/// Nested structure EntityCommand.
///
/// Client functions: read `FUN_1400af930`; write `FUN_1400af840`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EntityCommand {
    /// the body struct selected by `type` in the table below: the codec calls `table[type]` (readers at 0x140c1f070, writers at 0x140c1ef80, size functions at 0x140c1ee90; 30 entries each)
    pub body: EntityCommandBody,
}

impl Wire for EntityCommand {
    const MIN_BITS: usize = 5 + EntityCommandBody::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.body.tag() as u64, 5);
        self.body.encode_body(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let t_type = r.read_bits(5)?;
        let f_body = EntityCommandBody::decode_body(t_type, r, "EntityCommand.body")?;
        Ok(Self { body: f_body })
    }
}

/// Nested structure CommandU32.
///
/// Client functions: read `FUN_14007ab50`; write `FUN_14007d010`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandU32 {
    /// type 0: time in ms (sender's clock: client clock in 0x0637, server clock in 0x0638); type 1: platform unit id; type 24: state flags; type 27: mode
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for CommandU32 {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { value: f_value })
    }
}

/// Nested structure CommandFlag.
///
/// Client functions: read `FUN_1400807f0`; write `FUN_14007e610`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandFlag {
    /// the only field. Types 10, 13 and 21 pass their handler the same "changed" out-parameter the `blend` commands use; meaning not derived
    pub unknown_0: bool,
}

impl Wire for CommandFlag {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.unknown_0);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bool()?;
        Ok(Self { unknown_0: f_unknown_0 })
    }
}

/// Nested structure CommandVector.
///
/// Client functions: read `FUN_1400ad350`; write `FUN_1400ad240`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandVector {
    /// type 2: position x; type 14: first rotation component
    pub x: f32,
    /// type 2: position y (height)
    pub y: f32,
    /// type 2: position z
    pub z: f32,
    /// see EntityCommand
    pub blend: bool,
}

impl Wire for CommandVector {
    const MIN_BITS: usize = 32 + 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_f32(self.x);
        w.write_f32(self.y);
        w.write_f32(self.z);
        w.write_bool(self.blend);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_x = r.read_f32()?;
        let f_y = r.read_f32()?;
        let f_z = r.read_f32()?;
        let f_blend = r.read_bool()?;
        Ok(Self { x: f_x, y: f_y, z: f_z, blend: f_blend })
    }
}

/// Nested structure CommandVectorKeys.
///
/// Client functions: read `FUN_1400ad750`; write `FUN_1400ad400`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandVectorKeys {
    /// key times; read as one raw block of count x 4 bytes
    pub times: Vec<u32>,
    /// key values
    pub values: Vec<Vector3>,
    /// 2-bit enum (candidate: interpolation type)
    /// Wire: 2 bits.
    pub unknown_18: u8,
    /// (candidate: time offset)
    /// Wire: 32 bits.
    pub unknown_1c: u32,
    pub blend: bool,
}

impl Wire for CommandVectorKeys {
    const MIN_BITS: usize = 10 + 2 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.times.len();
        if self.values.len() != n_count { return Err(EncodeError::CountMismatch { field: "CommandVectorKeys.count", a: n_count, b: self.values.len() }); }
        w.write_count(n_count, 10, "CommandVectorKeys.count")?;
        for e in self.times.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.values.iter() {
            (*e).encode(w)?;
        }
        w.write_uint(self.unknown_18 as u64, 2, "CommandVectorKeys.unknown_18")?;
        w.put(self.unknown_1c as u64, 32);
        w.write_bool(self.blend);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(10, (32) + (<Vector3 as Wire>::MIN_BITS), "CommandVectorKeys.count")?;
        let mut f_times = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_times.push(r.read_bits(32)? as u32); }
        let mut f_values = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_values.push(Vector3::decode(r)?); }
        let f_unknown_18 = r.read_bits(2)? as u8;
        let f_unknown_1c = r.read_bits(32)? as u32;
        let f_blend = r.read_bool()?;
        Ok(Self { times: f_times, values: f_values, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, blend: f_blend })
    }
}

/// Nested structure CommandPositionPath.
///
/// Client functions: read `FUN_1400adc00`; write `FUN_1400ad8a0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandPositionPath {
    /// read point by point
    pub points: Vec<Vector3>,
    /// 16-bit value; candidate: a half float speed (the handler was not read)
    /// Wire: 16 bits.
    pub unknown_10: u16,
    /// Wire: 2 bits.
    pub unknown_14: u8,
    /// Wire: 4 bits.
    pub unknown_18: u8,
    /// Wire: 32 bits.
    pub unknown_1c: u32,
    pub blend: bool,
}

impl Wire for CommandPositionPath {
    const MIN_BITS: usize = 10 + 16 + 2 + 4 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.points.len();
        w.write_count(n_count, 10, "CommandPositionPath.count")?;
        for e in self.points.iter() {
            (*e).encode(w)?;
        }
        w.put(self.unknown_10 as u64, 16);
        w.write_uint(self.unknown_14 as u64, 2, "CommandPositionPath.unknown_14")?;
        w.write_uint(self.unknown_18 as u64, 4, "CommandPositionPath.unknown_18")?;
        w.put(self.unknown_1c as u64, 32);
        w.write_bool(self.blend);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(10, <Vector3 as Wire>::MIN_BITS, "CommandPositionPath.count")?;
        let mut f_points = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_points.push(Vector3::decode(r)?); }
        let f_unknown_10 = r.read_bits(16)? as u16;
        let f_unknown_14 = r.read_bits(2)? as u8;
        let f_unknown_18 = r.read_bits(4)? as u8;
        let f_unknown_1c = r.read_bits(32)? as u32;
        let f_blend = r.read_bool()?;
        Ok(Self { points: f_points, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, blend: f_blend })
    }
}

/// Nested structure CommandPosition5.
///
/// Client functions: read `FUN_1400adec0`; write `FUN_1400add60`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandPosition5 {
    /// Wire: 32 bits.
    pub unknown_0: u32,
    /// 32-bit read with the float primitive
    pub unknown_4: f32,
    pub unknown_8: f32,
    pub unknown_c: HalfVector3,
    /// Wire: 4 bits.
    pub unknown_14: u8,
    /// Wire: 32 bits.
    pub unknown_18: u32,
    pub unknown_1c: bool,
    pub unknown_20: bool,
    pub unknown_24: bool,
}

impl Wire for CommandPosition5 {
    const MIN_BITS: usize = 32 + 32 + 32 + <HalfVector3 as Wire>::MIN_BITS + 4 + 32 + 1 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 32);
        w.write_f32(self.unknown_4);
        w.write_f32(self.unknown_8);
        self.unknown_c.encode(w)?;
        w.write_uint(self.unknown_14 as u64, 4, "CommandPosition5.unknown_14")?;
        w.put(self.unknown_18 as u64, 32);
        w.write_bool(self.unknown_1c);
        w.write_bool(self.unknown_20);
        w.write_bool(self.unknown_24);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(32)? as u32;
        let f_unknown_4 = r.read_f32()?;
        let f_unknown_8 = r.read_f32()?;
        let f_unknown_c = HalfVector3::decode(r)?;
        let f_unknown_14 = r.read_bits(4)? as u8;
        let f_unknown_18 = r.read_bits(32)? as u32;
        let f_unknown_1c = r.read_bool()?;
        let f_unknown_20 = r.read_bool()?;
        let f_unknown_24 = r.read_bool()?;
        Ok(Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_24: f_unknown_24 })
    }
}

/// Nested structure CommandPosition6.
///
/// Client functions: read `FUN_1400ae180`; write `FUN_1400adfd0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandPosition6 {
    /// raw block of count x 4 bytes
    pub values: Vec<u32>,
    /// 16-bit value; candidate: half float, as in the bodies whose handlers were read (types 8, 11, 22)
    /// Wire: 16 bits.
    pub unknown_10: u16,
    pub unknown_14: f32,
    pub unknown_18: f32,
    pub unknown_1c: f32,
    pub unknown_20: HalfVector3,
    /// Wire: 4 bits.
    pub unknown_28: u8,
    /// Wire: 32 bits.
    pub unknown_2c: u32,
    /// Wire: 32 bits.
    pub unknown_30: u32,
    pub unknown_34: bool,
    pub unknown_38: bool,
}

impl Wire for CommandPosition6 {
    const MIN_BITS: usize = 10 + 16 + 32 + 32 + 32 + <HalfVector3 as Wire>::MIN_BITS + 4 + 32 + 32 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.values.len();
        w.write_count(n_count, 10, "CommandPosition6.count")?;
        for e in self.values.iter() {
            w.put(*e as u64, 32);
        }
        w.put(self.unknown_10 as u64, 16);
        w.write_f32(self.unknown_14);
        w.write_f32(self.unknown_18);
        w.write_f32(self.unknown_1c);
        self.unknown_20.encode(w)?;
        w.write_uint(self.unknown_28 as u64, 4, "CommandPosition6.unknown_28")?;
        w.put(self.unknown_2c as u64, 32);
        w.put(self.unknown_30 as u64, 32);
        w.write_bool(self.unknown_34);
        w.write_bool(self.unknown_38);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(10, 32, "CommandPosition6.count")?;
        let mut f_values = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_values.push(r.read_bits(32)? as u32); }
        let f_unknown_10 = r.read_bits(16)? as u16;
        let f_unknown_14 = r.read_f32()?;
        let f_unknown_18 = r.read_f32()?;
        let f_unknown_1c = r.read_f32()?;
        let f_unknown_20 = HalfVector3::decode(r)?;
        let f_unknown_28 = r.read_bits(4)? as u8;
        let f_unknown_2c = r.read_bits(32)? as u32;
        let f_unknown_30 = r.read_bits(32)? as u32;
        let f_unknown_34 = r.read_bool()?;
        let f_unknown_38 = r.read_bool()?;
        Ok(Self { values: f_values, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_28: f_unknown_28, unknown_2c: f_unknown_2c, unknown_30: f_unknown_30, unknown_34: f_unknown_34, unknown_38: f_unknown_38 })
    }
}

/// Nested structure CommandPosition7.
///
/// Client functions: read `FUN_1400ae470`; write `FUN_1400ae300`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandPosition7 {
    pub unknown_0: f32,
    pub unknown_4: f32,
    pub unknown_8: f32,
    pub unknown_c: Vector3,
    /// Wire: 32 bits.
    pub unknown_18: u32,
    pub unknown_1c: f32,
    /// Wire: 32 bits.
    pub unknown_20: u32,
    pub unknown_24: bool,
}

impl Wire for CommandPosition7 {
    const MIN_BITS: usize = 32 + 32 + 32 + <Vector3 as Wire>::MIN_BITS + 32 + 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_f32(self.unknown_0);
        w.write_f32(self.unknown_4);
        w.write_f32(self.unknown_8);
        self.unknown_c.encode(w)?;
        w.put(self.unknown_18 as u64, 32);
        w.write_f32(self.unknown_1c);
        w.put(self.unknown_20 as u64, 32);
        w.write_bool(self.unknown_24);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_f32()?;
        let f_unknown_4 = r.read_f32()?;
        let f_unknown_8 = r.read_f32()?;
        let f_unknown_c = Vector3::decode(r)?;
        let f_unknown_18 = r.read_bits(32)? as u32;
        let f_unknown_1c = r.read_f32()?;
        let f_unknown_20 = r.read_bits(32)? as u32;
        let f_unknown_24 = r.read_bool()?;
        Ok(Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_24: f_unknown_24 })
    }
}

/// Nested structure CommandHalfVector.
///
/// Client functions: read `FUN_1400ae640`; write `FUN_1400ae530`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandHalfVector {
    /// type 8: velocity; type 11: move direction. The handlers unpack each half with FUN_1401c9770
    pub value: HalfVector3,
    pub blend: bool,
}

impl Wire for CommandHalfVector {
    const MIN_BITS: usize = <HalfVector3 as Wire>::MIN_BITS + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.value.encode(w)?;
        w.write_bool(self.blend);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value = HalfVector3::decode(r)?;
        let f_blend = r.read_bool()?;
        Ok(Self { value: f_value, blend: f_blend })
    }
}

/// Nested structure CommandHalfVectorKeys.
///
/// Client functions: read `FUN_1400ae800`; write `FUN_1400ae6d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandHalfVectorKeys {
    /// raw block of count x 4 bytes
    pub times: Vec<u32>,
    /// raw block of count x 6 bytes
    pub values: Vec<HalfVector3>,
    /// Wire: 2 bits.
    pub unknown_18: u8,
    /// Wire: 32 bits.
    pub unknown_1c: u32,
    pub blend: bool,
}

impl Wire for CommandHalfVectorKeys {
    const MIN_BITS: usize = 10 + 2 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.times.len();
        if self.values.len() != n_count { return Err(EncodeError::CountMismatch { field: "CommandHalfVectorKeys.count", a: n_count, b: self.values.len() }); }
        w.write_count(n_count, 10, "CommandHalfVectorKeys.count")?;
        for e in self.times.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.values.iter() {
            (*e).encode(w)?;
        }
        w.write_uint(self.unknown_18 as u64, 2, "CommandHalfVectorKeys.unknown_18")?;
        w.put(self.unknown_1c as u64, 32);
        w.write_bool(self.blend);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(10, (32) + (<HalfVector3 as Wire>::MIN_BITS), "CommandHalfVectorKeys.count")?;
        let mut f_times = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_times.push(r.read_bits(32)? as u32); }
        let mut f_values = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_values.push(HalfVector3::decode(r)?); }
        let f_unknown_18 = r.read_bits(2)? as u8;
        let f_unknown_1c = r.read_bits(32)? as u32;
        let f_blend = r.read_bool()?;
        Ok(Self { times: f_times, values: f_values, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, blend: f_blend })
    }
}

/// Nested structure CommandRotation16.
///
/// Client functions: read `FUN_1400aea40`; write `FUN_1400ae910`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandRotation16 {
    /// Wire: 32 bits.
    pub unknown_0: u32,
    /// 16-bit value; candidate: half float, as in the bodies whose handlers were read (types 8, 11, 22)
    /// Wire: 16 bits.
    pub unknown_4: u16,
    pub unknown_8: f32,
    /// Wire: 4 bits.
    pub unknown_c: u8,
    /// Wire: 32 bits.
    pub unknown_10: u32,
    pub unknown_14: bool,
    pub unknown_18: bool,
}

impl Wire for CommandRotation16 {
    const MIN_BITS: usize = 32 + 16 + 32 + 4 + 32 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 32);
        w.put(self.unknown_4 as u64, 16);
        w.write_f32(self.unknown_8);
        w.write_uint(self.unknown_c as u64, 4, "CommandRotation16.unknown_c")?;
        w.put(self.unknown_10 as u64, 32);
        w.write_bool(self.unknown_14);
        w.write_bool(self.unknown_18);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(32)? as u32;
        let f_unknown_4 = r.read_bits(16)? as u16;
        let f_unknown_8 = r.read_f32()?;
        let f_unknown_c = r.read_bits(4)? as u8;
        let f_unknown_10 = r.read_bits(32)? as u32;
        let f_unknown_14 = r.read_bool()?;
        let f_unknown_18 = r.read_bool()?;
        Ok(Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18 })
    }
}

/// Nested structure CommandRotation17.
///
/// Client functions: read `FUN_1400aecb0`; write `FUN_1400aeb30`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandRotation17 {
    /// raw block of count x 4 bytes
    pub values: Vec<u32>,
    /// 16-bit value; candidate: half float, as in the bodies whose handlers were read (types 8, 11, 22)
    /// Wire: 16 bits.
    pub unknown_10: u16,
    pub unknown_14: f32,
    pub unknown_18: f32,
    pub unknown_1c: f32,
    /// Wire: 4 bits.
    pub unknown_20: u8,
    /// Wire: 32 bits.
    pub unknown_24: u32,
    /// Wire: 32 bits.
    pub unknown_28: u32,
    pub unknown_2c: bool,
}

impl Wire for CommandRotation17 {
    const MIN_BITS: usize = 10 + 16 + 32 + 32 + 32 + 4 + 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.values.len();
        w.write_count(n_count, 10, "CommandRotation17.count")?;
        for e in self.values.iter() {
            w.put(*e as u64, 32);
        }
        w.put(self.unknown_10 as u64, 16);
        w.write_f32(self.unknown_14);
        w.write_f32(self.unknown_18);
        w.write_f32(self.unknown_1c);
        w.write_uint(self.unknown_20 as u64, 4, "CommandRotation17.unknown_20")?;
        w.put(self.unknown_24 as u64, 32);
        w.put(self.unknown_28 as u64, 32);
        w.write_bool(self.unknown_2c);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(10, 32, "CommandRotation17.count")?;
        let mut f_values = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_values.push(r.read_bits(32)? as u32); }
        let f_unknown_10 = r.read_bits(16)? as u16;
        let f_unknown_14 = r.read_f32()?;
        let f_unknown_18 = r.read_f32()?;
        let f_unknown_1c = r.read_f32()?;
        let f_unknown_20 = r.read_bits(4)? as u8;
        let f_unknown_24 = r.read_bits(32)? as u32;
        let f_unknown_28 = r.read_bits(32)? as u32;
        let f_unknown_2c = r.read_bool()?;
        Ok(Self { values: f_values, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_24: f_unknown_24, unknown_28: f_unknown_28, unknown_2c: f_unknown_2c })
    }
}

/// Nested structure CommandRotationUnit.
///
/// Client functions: read `FUN_14007c340`; write `FUN_14007aea0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandRotationUnit {
    /// candidate: the unit to face (not confirmed; FUN_140715730 was not read)
    /// Wire: 32 bits.
    pub unknown_0: u32,
    pub blend: bool,
}

impl Wire for CommandRotationUnit {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 32);
        w.write_bool(self.blend);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(32)? as u32;
        let f_blend = r.read_bool()?;
        Ok(Self { unknown_0: f_unknown_0, blend: f_blend })
    }
}

/// Nested structure CommandRotation20.
///
/// Client functions: read `FUN_1400aef30`; write `FUN_1400aee00`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandRotation20 {
    pub unknown_0: f32,
    pub unknown_4: f32,
    pub unknown_8: f32,
    /// Wire: 32 bits.
    pub unknown_c: u32,
    /// 16-bit value; candidate: half float, as in the bodies whose handlers were read (types 8, 11, 22)
    /// Wire: 16 bits.
    pub unknown_10: u16,
    /// Wire: 32 bits.
    pub unknown_14: u32,
    pub unknown_18: bool,
}

impl Wire for CommandRotation20 {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 16 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_f32(self.unknown_0);
        w.write_f32(self.unknown_4);
        w.write_f32(self.unknown_8);
        w.put(self.unknown_c as u64, 32);
        w.put(self.unknown_10 as u64, 16);
        w.put(self.unknown_14 as u64, 32);
        w.write_bool(self.unknown_18);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_f32()?;
        let f_unknown_4 = r.read_f32()?;
        let f_unknown_8 = r.read_f32()?;
        let f_unknown_c = r.read_bits(32)? as u32;
        let f_unknown_10 = r.read_bits(16)? as u16;
        let f_unknown_14 = r.read_bits(32)? as u32;
        let f_unknown_18 = r.read_bool()?;
        Ok(Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18 })
    }
}

/// Nested structure CommandHalf.
///
/// Client functions: read `FUN_1400af0e0`; write `FUN_1400af000`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandHalf {
    /// half float (unpacked with FUN_1401c9770 by FUN_140715f60)
    pub value: F16,
    pub blend: bool,
}

impl Wire for CommandHalf {
    const MIN_BITS: usize = 16 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value.0 as u64, 16);
        w.write_bool(self.blend);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value = F16(r.read_bits(16)? as u16);
        let f_blend = r.read_bool()?;
        Ok(Self { value: f_value, blend: f_blend })
    }
}

/// Nested structure CommandHalfKeys.
///
/// Client functions: read `FUN_1400af480`; write `FUN_1400af180`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandHalfKeys {
    /// raw block of count x 4 bytes
    pub times: Vec<u32>,
    /// read one 16-bit value at a time
    pub values: Vec<Half>,
    /// Wire: 2 bits.
    pub unknown_18: u8,
    /// Wire: 32 bits.
    pub unknown_1c: u32,
    pub blend: bool,
}

impl Wire for CommandHalfKeys {
    const MIN_BITS: usize = 8 + 2 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.times.len();
        if self.values.len() != n_count { return Err(EncodeError::CountMismatch { field: "CommandHalfKeys.count", a: n_count, b: self.values.len() }); }
        w.write_count(n_count, 8, "CommandHalfKeys.count")?;
        for e in self.times.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.values.iter() {
            (*e).encode(w)?;
        }
        w.write_uint(self.unknown_18 as u64, 2, "CommandHalfKeys.unknown_18")?;
        w.put(self.unknown_1c as u64, 32);
        w.write_bool(self.blend);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(8, (32) + (<Half as Wire>::MIN_BITS), "CommandHalfKeys.count")?;
        let mut f_times = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_times.push(r.read_bits(32)? as u32); }
        let mut f_values = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_values.push(Half::decode(r)?); }
        let f_unknown_18 = r.read_bits(2)? as u8;
        let f_unknown_1c = r.read_bits(32)? as u32;
        let f_blend = r.read_bool()?;
        Ok(Self { times: f_times, values: f_values, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, blend: f_blend })
    }
}

/// Nested structure CommandU32Keys.
///
/// Client functions: read `FUN_1400af6c0`; write `FUN_1400af5d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandU32Keys {
    /// raw block of count x 4 bytes
    pub times: Vec<u32>,
    /// raw block of count x 4 bytes
    pub values: Vec<u32>,
    /// Wire: 32 bits.
    pub unknown_18: u32,
}

impl Wire for CommandU32Keys {
    const MIN_BITS: usize = 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.times.len();
        if self.values.len() != n_count { return Err(EncodeError::CountMismatch { field: "CommandU32Keys.count", a: n_count, b: self.values.len() }); }
        w.write_count(n_count, 8, "CommandU32Keys.count")?;
        for e in self.times.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.values.iter() {
            w.put(*e as u64, 32);
        }
        w.put(self.unknown_18 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(8, (32) + (32), "CommandU32Keys.count")?;
        let mut f_times = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_times.push(r.read_bits(32)? as u32); }
        let mut f_values = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_values.push(r.read_bits(32)? as u32); }
        let f_unknown_18 = r.read_bits(32)? as u32;
        Ok(Self { times: f_times, values: f_values, unknown_18: f_unknown_18 })
    }
}

/// Nested structure SpellTargetInfo.
///
/// Client functions: read `FUN_140094aa0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellTargetInfo {
    /// the unit; an unknown id skips the entry
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// stored at node+0x44; no reader found
    /// Wire: 8 bits.
    pub unknown_4: u8,
    /// stored at node+0x54. Bit 2 (value 4): play the spell's impact visuals on this unit (FUN_14053f710, FUN_140543630); other bits not derived
    /// Wire: 8 bits.
    pub flags: u8,
    /// node+0x50: the stack count of the buff entry this target gets (`nCount` of `unit:GetBuffs()`)
    /// Wire: 16 bits.
    pub stack_count: u16,
    /// node+0x58. Value 1 marks the entry that counts as the hit on the cast's primary target: with it the client picks the "primary target" impact visual (kind 4 instead of 2) and records the combat events 6 (player is the caster) and 2 (player is the target) through FUN_14039c720. Other values not derived
    /// Wire: 4 bits.
    pub hit_kind: u8,
    /// the effects applied to this unit
    pub effects: Vec<SpellEffectInfo>,
}

impl Wire for SpellTargetInfo {
    const MIN_BITS: usize = 32 + 8 + 8 + 16 + 4 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.unknown_4 as u64, 8);
        w.put(self.flags as u64, 8);
        w.put(self.stack_count as u64, 16);
        w.write_uint(self.hit_kind as u64, 4, "SpellTargetInfo.hit_kind")?;
        let n_effect_count = self.effects.len();
        w.write_count(n_effect_count, 8, "SpellTargetInfo.effect_count")?;
        for e in self.effects.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_unknown_4 = r.read_bits(8)? as u8;
        let f_flags = r.read_bits(8)? as u8;
        let f_stack_count = r.read_bits(16)? as u16;
        let f_hit_kind = r.read_bits(4)? as u8;
        let n_effect_count = r.read_count(8, <SpellEffectInfo as Wire>::MIN_BITS, "SpellTargetInfo.effect_count")?;
        let mut f_effects = Vec::with_capacity(n_effect_count);
        for _ in 0..n_effect_count { f_effects.push(SpellEffectInfo::decode(r)?); }
        Ok(Self { unit_id: f_unit_id, unknown_4: f_unknown_4, flags: f_flags, stack_count: f_stack_count, hit_kind: f_hit_kind, effects: f_effects })
    }
}

/// Nested structure SpellEffectInfo.
///
/// Client functions: read `FUN_140094890`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellEffectInfo {
    /// `Spell4Effects.tbl` row (FUN_1404e1c50); an unknown id fails the entry
    /// Wire: 19 bits.
    pub spell4_effect_id: u32,
    /// the server's id for this effect instance (effect+0x64). 0x07F5, 0x07F7, 0x0812, 0x087F and 0x0880 refer to it
    /// Wire: 32 bits.
    pub effect_instance_id: u32,
    /// effect+0xb8: time before the effect applies. 0 = apply at once (effect vtable +0x10 runs inside the handler)
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// time until the effect ends, counted from now. 0 = use the effect's own duration (effect vtable +0x48, the table's) plus the delay. The longest effect duration becomes the buff entry's duration
    /// Wire: 32 bits.
    pub duration_ms: u32,
    /// chosen by `body_type` (reader table 0x140c1eb88)
    pub body: SpellEffectBody,
}

impl Wire for SpellEffectInfo {
    const MIN_BITS: usize = 19 + 32 + 32 + 32 + 2 + SpellEffectBody::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spell4_effect_id as u64, 19, "SpellEffectInfo.spell4_effect_id")?;
        w.put(self.effect_instance_id as u64, 32);
        w.put(self.delay_ms as u64, 32);
        w.put(self.duration_ms as u64, 32);
        w.put(self.body.tag() as u64, 2);
        self.body.encode_body(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spell4_effect_id = r.read_bits(19)? as u32;
        let f_effect_instance_id = r.read_bits(32)? as u32;
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_duration_ms = r.read_bits(32)? as u32;
        let t_body_type = r.read_bits(2)?;
        let f_body = SpellEffectBody::decode_body(t_body_type, r, "SpellEffectInfo.body")?;
        Ok(Self { spell4_effect_id: f_spell4_effect_id, effect_instance_id: f_effect_instance_id, delay_ms: f_delay_ms, duration_ms: f_duration_ms, body: f_body })
    }
}

/// Nested structure SpellEffectFlag.
///
/// Client functions: read `FUN_1400853f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellEffectFlag {
    /// one bit read into a byte; no reader found
    pub unknown_0: bool,
}

impl Wire for SpellEffectFlag {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.unknown_0);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bool()?;
        Ok(Self { unknown_0: f_unknown_0 })
    }
}

/// Nested structure DamageDescription.
///
/// Client functions: read `FUN_1400946c0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DamageDescription {
    /// Lua `nRawDamage`: the amount before mitigation. Also the numerator of the display scale (see `raw_scaled_damage`)
    /// Wire: 32 bits.
    pub raw_damage: u32,
    /// when non-zero, and the target has flag 8 at unit+0x24, and the client option at DAT_140c4e050 is off, the three shown amounts are multiplied by `raw_damage / raw_scaled_damage` (FUN_140563ad0). Name inferred from that use
    /// Wire: 32 bits.
    pub raw_scaled_damage: u32,
    /// Lua `nAbsorptionAmount` / `nAbsorption`: part taken by an absorb effect
    /// Wire: 32 bits.
    pub absorbed_amount: u32,
    /// Lua `nShieldDamaged` / `nShield`: part taken by the shield
    /// Wire: 32 bits.
    pub shield_absorbed_amount: u32,
    /// Lua `nDamage`: the number the floater shows (health damage, overkill included; the log's `nDamageAmount` is this minus `overkill_amount`). The gib test compares it with the target's maximum health
    /// Wire: 32 bits.
    pub adjusted_damage: u32,
    /// Lua `nOverKill`
    /// Wire: 32 bits.
    pub overkill_amount: u32,
    /// Lua `nGlanceAmount` (by its position in the log record; not read by the floater)
    /// Wire: 32 bits.
    pub glance_amount: u32,
    /// Lua `bTargetKilled`. On a kill the caster may speak a kill line, and with `combat_result` 1 and enough damage the target gibs
    pub killed_target: bool,
    /// `GameLib.CodeEnumCombatResult`: 0 Avoid, 1 Critical, 2 Hit, 3 NeedsTelegraphEvaluation, 4 OutsideTelegraph, 5 OutsideTelegraphInvalid, 6 InsideTelegraph, 7 NeedsHitResultCalc. **0 shows no floater at all**; 1 makes `bCritical` true
    /// Wire: 4 bits.
    pub combat_result: u8,
    /// `GameLib.CodeEnumDamageType`: 1 Physical, 2 Tech, 3 Magic, 4 Heal, 5 HealShields, 6 Fall, 7 Suffocate. For heal effects (`Spell4Effects` effect types 10 and 0x76) the client passes 4 and 5 to Lua itself
    /// Wire: 3 bits.
    pub damage_type: u8,
    /// further amounts of the same result; consumer not traced
    pub components: Vec<DamageComponent>,
}

impl Wire for DamageDescription {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 32 + 32 + 1 + 4 + 3 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.raw_damage as u64, 32);
        w.put(self.raw_scaled_damage as u64, 32);
        w.put(self.absorbed_amount as u64, 32);
        w.put(self.shield_absorbed_amount as u64, 32);
        w.put(self.adjusted_damage as u64, 32);
        w.put(self.overkill_amount as u64, 32);
        w.put(self.glance_amount as u64, 32);
        w.write_bool(self.killed_target);
        w.write_uint(self.combat_result as u64, 4, "DamageDescription.combat_result")?;
        w.write_uint(self.damage_type as u64, 3, "DamageDescription.damage_type")?;
        let n_component_count = self.components.len();
        w.write_count(n_component_count, 8, "DamageDescription.component_count")?;
        for e in self.components.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_raw_damage = r.read_bits(32)? as u32;
        let f_raw_scaled_damage = r.read_bits(32)? as u32;
        let f_absorbed_amount = r.read_bits(32)? as u32;
        let f_shield_absorbed_amount = r.read_bits(32)? as u32;
        let f_adjusted_damage = r.read_bits(32)? as u32;
        let f_overkill_amount = r.read_bits(32)? as u32;
        let f_glance_amount = r.read_bits(32)? as u32;
        let f_killed_target = r.read_bool()?;
        let f_combat_result = r.read_bits(4)? as u8;
        let f_damage_type = r.read_bits(3)? as u8;
        let n_component_count = r.read_count(8, <DamageComponent as Wire>::MIN_BITS, "DamageDescription.component_count")?;
        let mut f_components = Vec::with_capacity(n_component_count);
        for _ in 0..n_component_count { f_components.push(DamageComponent::decode(r)?); }
        Ok(Self { raw_damage: f_raw_damage, raw_scaled_damage: f_raw_scaled_damage, absorbed_amount: f_absorbed_amount, shield_absorbed_amount: f_shield_absorbed_amount, adjusted_damage: f_adjusted_damage, overkill_amount: f_overkill_amount, glance_amount: f_glance_amount, killed_target: f_killed_target, combat_result: f_combat_result, damage_type: f_damage_type, components: f_components })
    }
}

/// Nested structure DamageComponent.
///
/// Client functions: read `FUN_1400945e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DamageComponent {
    /// Wire: 32 bits.
    pub unknown_0: u32,
    /// Wire: 32 bits.
    pub unknown_4: u32,
    /// Wire: 32 bits.
    pub unknown_8: u32,
    /// Wire: 32 bits.
    pub unknown_c: u32,
    /// Wire: 32 bits.
    pub unknown_10: u32,
    /// Wire: 32 bits.
    pub unknown_14: u32,
    /// Wire: 32 bits.
    pub unknown_18: u32,
    /// candidate: damage type
    /// Wire: 3 bits.
    pub unknown_1c: u8,
}

impl Wire for DamageComponent {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 32 + 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 32);
        w.put(self.unknown_4 as u64, 32);
        w.put(self.unknown_8 as u64, 32);
        w.put(self.unknown_c as u64, 32);
        w.put(self.unknown_10 as u64, 32);
        w.put(self.unknown_14 as u64, 32);
        w.put(self.unknown_18 as u64, 32);
        w.write_uint(self.unknown_1c as u64, 3, "DamageComponent.unknown_1c")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(32)? as u32;
        let f_unknown_4 = r.read_bits(32)? as u32;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_unknown_c = r.read_bits(32)? as u32;
        let f_unknown_10 = r.read_bits(32)? as u32;
        let f_unknown_14 = r.read_bits(32)? as u32;
        let f_unknown_18 = r.read_bits(32)? as u32;
        let f_unknown_1c = r.read_bits(3)? as u8;
        Ok(Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c })
    }
}

/// Nested structure SpellPositionA.
///
/// Client functions: read `FUN_140094970`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellPositionA {
    /// the unit this placement is for
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// bit 2 (value 4): impact visuals are played for this unit when a target is added later
    /// Wire: 8 bits.
    pub flags: u8,
    /// candidate: where the unit was when the spell resolved
    pub position: Vector3,
    /// candidate: its facing
    pub yaw: f32,
    /// passed as the last argument of FUN_140543630 (visual start)
    /// Wire: 32 bits.
    pub unknown_18: u32,
}

impl Wire for SpellPositionA {
    const MIN_BITS: usize = 32 + 8 + <Vector3 as Wire>::MIN_BITS + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.flags as u64, 8);
        self.position.encode(w)?;
        w.write_f32(self.yaw);
        w.put(self.unknown_18 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_flags = r.read_bits(8)? as u8;
        let f_position = Vector3::decode(r)?;
        let f_yaw = r.read_f32()?;
        let f_unknown_18 = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, flags: f_flags, position: f_position, yaw: f_yaw, unknown_18: f_unknown_18 })
    }
}

/// Nested structure SpellPositionB.
///
/// Client functions: read `FUN_140094a00`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellPositionB {
    /// read with the 32-bit-destination primitive, 16 bits
    /// Wire: 16 bits.
    pub key: u16,
    /// candidate: the unit it is attached to (second half of the map key)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Wire: 8 bits.
    pub flags: u8,
    pub position: Vector3,
    pub yaw: f32,
    /// Wire: 32 bits.
    pub unknown_1c: u32,
}

impl Wire for SpellPositionB {
    const MIN_BITS: usize = 16 + 32 + 8 + <Vector3 as Wire>::MIN_BITS + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.key as u64, 16);
        w.put(self.unit_id as u64, 32);
        w.put(self.flags as u64, 8);
        self.position.encode(w)?;
        w.write_f32(self.yaw);
        w.put(self.unknown_1c as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_key = r.read_bits(16)? as u16;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_flags = r.read_bits(8)? as u8;
        let f_position = Vector3::decode(r)?;
        let f_yaw = r.read_f32()?;
        let f_unknown_1c = r.read_bits(32)? as u32;
        Ok(Self { key: f_key, unit_id: f_unit_id, flags: f_flags, position: f_position, yaw: f_yaw, unknown_1c: f_unknown_1c })
    }
}

/// Nested structure SpellMissileInfo.
///
/// Client functions: read `FUN_140095340`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellMissileInfo {
    /// three separate 32-bit reads (x, y, z of a position by shape)
    pub unknown_0: f32,
    pub unknown_4: f32,
    pub unknown_8: f32,
    /// Wire: 32 bits.
    pub unknown_c: u32,
    /// Wire: 32 bits.
    pub unknown_10: u32,
    pub unknown_14: Vector3,
    pub unknown_20: bool,
}

impl Wire for SpellMissileInfo {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + <Vector3 as Wire>::MIN_BITS + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_f32(self.unknown_0);
        w.write_f32(self.unknown_4);
        w.write_f32(self.unknown_8);
        w.put(self.unknown_c as u64, 32);
        w.put(self.unknown_10 as u64, 32);
        self.unknown_14.encode(w)?;
        w.write_bool(self.unknown_20);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_f32()?;
        let f_unknown_4 = r.read_f32()?;
        let f_unknown_8 = r.read_f32()?;
        let f_unknown_c = r.read_bits(32)? as u32;
        let f_unknown_10 = r.read_bits(32)? as u32;
        let f_unknown_14 = Vector3::decode(r)?;
        let f_unknown_20 = r.read_bool()?;
        Ok(Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_20: f_unknown_20 })
    }
}

/// Nested structure SpellTargetResult.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellTargetResult {
    /// the unit
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 0 = show the miss floater on the unit (FUN_140542a30); other values build a text from string 0x302F. Enum not derived (it is not `CodeEnumCombatResult`: there 0 means no floater)
    /// Wire: 4 bits.
    pub result: u8,
    /// not read by the handler
    /// Wire: 32 bits.
    pub unknown_8: u32,
}

impl Wire for SpellTargetResult {
    const MIN_BITS: usize = 32 + 4 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.result as u64, 4, "SpellTargetResult.result")?;
        w.put(self.unknown_8 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_result = r.read_bits(4)? as u8;
        let f_unknown_8 = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, result: f_result, unknown_8: f_unknown_8 })
    }
}

/// Nested structure SpellTargetValue.
///
/// Client functions: read `FUN_140080bf0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellTargetValue {
    /// the cast
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// the cast's target node
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// 0x0810: the new stack count; 0x080F: not read
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for SpellTargetValue {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { casting_id: f_casting_id, target_unit_id: f_target_unit_id, value: f_value })
    }
}

/// Nested structure AbilityBookEntry.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AbilityBookEntry {
    /// the ability (`Spell4Base.tbl` row; key of the ability map at world+0xaa8)
    /// Wire: 18 bits.
    pub spell4_base_id: u32,
    /// tier of the ability in that spec; 0 = not active in that spec (bIsActive false: it cannot be slotted or tiered), so every known ability needs at least 1
    /// Wire: 4 bits.
    pub tier: u8,
    /// which spec (action set) the tier belongs to
    /// Wire: 3 bits.
    pub spec_index: u8,
}

impl Wire for AbilityBookEntry {
    const MIN_BITS: usize = 18 + 4 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spell4_base_id as u64, 18, "AbilityBookEntry.spell4_base_id")?;
        w.write_uint(self.tier as u64, 4, "AbilityBookEntry.tier")?;
        w.write_uint(self.spec_index as u64, 3, "AbilityBookEntry.spec_index")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spell4_base_id = r.read_bits(18)? as u32;
        let f_tier = r.read_bits(4)? as u8;
        let f_spec_index = r.read_bits(3)? as u8;
        Ok(Self { spell4_base_id: f_spell4_base_id, tier: f_tier, spec_index: f_spec_index })
    }
}

/// Nested structure ActionSetEntry.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActionSetEntry {
    /// kind of thing in the slot, passed to FUN_1403c1bf0 (values not derived; ability slots are the common case)
    /// Wire: 4 bits.
    pub shortcut_type: u8,
    /// where the slot is; `location.slot` is the slot index 0..0x2F
    pub location: ItemLocation,
    /// what is in the slot (for an ability, the id the bar resolves to a spell; the 0x07F4 handler compares slot+0x118 with the spell's base id)
    /// Wire: 32 bits.
    pub object_id: u32,
}

impl Wire for ActionSetEntry {
    const MIN_BITS: usize = 4 + <ItemLocation as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.shortcut_type as u64, 4, "ActionSetEntry.shortcut_type")?;
        self.location.encode(w)?;
        w.put(self.object_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_shortcut_type = r.read_bits(4)? as u8;
        let f_location = ItemLocation::decode(r)?;
        let f_object_id = r.read_bits(32)? as u32;
        Ok(Self { shortcut_type: f_shortcut_type, location: f_location, object_id: f_object_id })
    }
}

/// Nested structure ItemLocation.
///
/// Client functions: read `FUN_14008da10`; write `FUN_1400a8c80`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemLocation {
    /// container. **0 = equipped** (derived: `PlayerEquippedItemChanged` fires only for it, 31 slots), **1 = inventory** (derived: `GameLib.SwapBagItems` / `GetBagItem` use it), 2 = candidate bank (the bag window's bank mode), **4 = ability list** (derived: 0x0111 with it adds an ability and fires `AbilityBookChange`), 5 = candidate tradeskill bag (the bag window treats 5 as 1), 8 and 9 = two more containers the move code treats like equipment (not named), 10 = a container whose size depends on entitlements 0x4A / 0x4B (not named), **300 = none** (with slot 0xFFFFFFFF). The client refuses to send anything at or above 300 as a source
    /// Wire: 9 bits.
    pub location: u16,
    /// index inside the container. For location 0 the equipment slot (`GameLib.CodeEnumEquippedItems`, table 0x140c36d50): 0 Chest, 1 Legs, 2 Head, 3 Shoulder, 4 Feet, 5 Hands, 6 WeaponTool, 7 WeaponAttachment, 8 System, 9 Augment, 10 Implant, 11 Gadget, 15 Shields, 16 WeaponPrimary, 17..20 Bag0..Bag3, 21..30 BankBag0..BankBag9 (the client rejects slot 31 and up). For location 1 the 0-based position in the combined bag space
    /// Wire: 32 bits.
    pub slot: u32,
}

impl Wire for ItemLocation {
    const MIN_BITS: usize = 9 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.location as u64, 9, "ItemLocation.location")?;
        w.put(self.slot as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_location = r.read_bits(9)? as u16;
        let f_slot = r.read_bits(32)? as u32;
        Ok(Self { location: f_location, slot: f_slot })
    }
}

/// Nested structure UnitPropertyValue.
///
/// Client functions: read `FUN_1400961d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitPropertyValue {
    /// unit property id (the enum `unit:GetUnitProperty` takes; read with the 32-bit-destination primitive, 8 bits)
    /// Wire: 8 bits.
    pub property: u8,
    /// candidate: the value before modifiers (first float; the split between the two was not traced into FUN_140466a90)
    pub base_value: f32,
    /// candidate: the effective value
    pub value: f32,
}

impl Wire for UnitPropertyValue {
    const MIN_BITS: usize = 8 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.property as u64, 8);
        w.write_f32(self.base_value);
        w.write_f32(self.value);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_property = r.read_bits(8)? as u8;
        let f_base_value = r.read_f32()?;
        let f_value = r.read_f32()?;
        Ok(Self { property: f_property, base_value: f_base_value, value: f_value })
    }
}

/// Nested structure CombatLogSpellHeader.
///
/// Client functions: read `FUN_14009f0a0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogSpellHeader {
    /// Lua `unitCaster`; the client adds `unitCasterOwner` itself when that unit has an owner
    /// Wire: 32 bits.
    pub caster_unit_id: u32,
    /// Lua `unitTarget` (and `unitTargetOwner`)
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// Lua `splCallingSpell`: the spell object for this id (FUN_1403d3470); 18 bits is the width of the spell row ids in the cast messages
    /// Wire: 18 bits.
    pub spell_id: u32,
    /// Lua `eCombatResult` = `GameLib.CodeEnumCombatResult`: 0 Avoid, 1 Critical, 2 Hit, 3 NeedsTelegraphEvaluation, 4 OutsideTelegraph, 5 OutsideTelegraphInvalid, 6 InsideTelegraph, 7 NeedsHitResultCalc (client default when not set: 8)
    /// Wire: 4 bits.
    pub combat_result: u8,
}

impl Wire for CombatLogSpellHeader {
    const MIN_BITS: usize = 32 + 32 + 18 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.caster_unit_id as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        w.write_uint(self.spell_id as u64, 18, "CombatLogSpellHeader.spell_id")?;
        w.write_uint(self.combat_result as u64, 4, "CombatLogSpellHeader.combat_result")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_caster_unit_id = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_spell_id = r.read_bits(18)? as u32;
        let f_combat_result = r.read_bits(4)? as u8;
        Ok(Self { caster_unit_id: f_caster_unit_id, target_unit_id: f_target_unit_id, spell_id: f_spell_id, combat_result: f_combat_result })
    }
}

/// Nested structure CombatLogAmount.
///
/// Client functions: read `FUN_14009f120`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogAmount {
    /// Lua `nAmount`: kind 0 the absorb amount granted, kind 14 the interrupt armor change, kind 35 the healing absorption
    /// Wire: 32 bits.
    pub amount: u32,
    pub header: CombatLogSpellHeader,
}

impl Wire for CombatLogAmount {
    const MIN_BITS: usize = 32 + <CombatLogSpellHeader as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.amount as u64, 32);
        self.header.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_amount = r.read_bits(32)? as u32;
        let f_header = CombatLogSpellHeader::decode(r)?;
        Ok(Self { amount: f_amount, header: f_header })
    }
}

/// Nested structure CombatLogCCState.
///
/// Client functions: read `FUN_14009f170`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogCCState {
    /// Lua `eState` (`Unit.CodeEnumCCState`): crowd-control state id; must be below 28 with a row in the client's state table, whose name becomes `strState`
    /// Wire: 5 bits.
    pub cc_state: u8,
    /// Lua `bRemoved`: 1 = the state ended, 0 = it was applied
    pub removed: bool,
    /// Lua `nInterruptArmorHit`: interrupt armor the spell removed
    /// Wire: 32 bits.
    pub interrupt_armor_hit: u32,
    /// Lua `eResult` (`CombatFloater.CodeEnumCCStateApplyRulesResult`); numeric values not read
    /// Wire: 4 bits.
    pub cc_result: u8,
    /// row of the client table `CCStateDiminishingReturns` (FUN_1401eede0); its text becomes Lua `strTriggerCapCategory`
    /// Wire: 14 bits.
    pub diminishing_returns_id: u16,
    pub header: CombatLogSpellHeader,
}

impl Wire for CombatLogCCState {
    const MIN_BITS: usize = 5 + 1 + 32 + 4 + 14 + <CombatLogSpellHeader as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.cc_state as u64, 5, "CombatLogCCState.cc_state")?;
        w.write_bool(self.removed);
        w.put(self.interrupt_armor_hit as u64, 32);
        w.write_uint(self.cc_result as u64, 4, "CombatLogCCState.cc_result")?;
        w.write_uint(self.diminishing_returns_id as u64, 14, "CombatLogCCState.diminishing_returns_id")?;
        self.header.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_cc_state = r.read_bits(5)? as u8;
        let f_removed = r.read_bool()?;
        let f_interrupt_armor_hit = r.read_bits(32)? as u32;
        let f_cc_result = r.read_bits(4)? as u8;
        let f_diminishing_returns_id = r.read_bits(14)? as u16;
        let f_header = CombatLogSpellHeader::decode(r)?;
        Ok(Self { cc_state: f_cc_state, removed: f_removed, interrupt_armor_hit: f_interrupt_armor_hit, cc_result: f_cc_result, diminishing_returns_id: f_diminishing_returns_id, header: f_header })
    }
}

/// Nested structure CombatLogCCStateBreak.
///
/// Client functions: read `FUN_14009f220`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogCCStateBreak {
    /// Lua `unitCaster`: the unit that broke out
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Lua `eState`; `strState` is that state's name (client default when not set: 0x1C)
    /// Wire: 5 bits.
    pub cc_state: u8,
}

impl Wire for CombatLogCCStateBreak {
    const MIN_BITS: usize = 32 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.cc_state as u64, 5, "CombatLogCCStateBreak.cc_state")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_cc_state = r.read_bits(5)? as u8;
        Ok(Self { unit_id: f_unit_id, cc_state: f_cc_state })
    }
}

/// Nested structure CombatLogDamage.
///
/// Client functions: read `FUN_14009f280`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogDamage {
    /// Lua `nDamageAmount`: damage done to health
    /// Wire: 32 bits.
    pub damage: u32,
    /// Lua `nRawDamage`; no UI Lua reads it, so its exact meaning is not shown by the client (by name: the amount before mitigation)
    /// Wire: 32 bits.
    pub raw_damage: u32,
    /// Lua `nShield`: part taken by the shield
    /// Wire: 32 bits.
    pub shield: u32,
    /// Lua `nAbsorption`: part taken by an absorb effect
    /// Wire: 32 bits.
    pub absorption: u32,
    /// Lua `nOverkill`: damage beyond the target's remaining health
    /// Wire: 32 bits.
    pub overkill: u32,
    /// Lua `nGlanceAmount`: amount lost to a glancing blow (the log adds a "glancing" clause when above 0)
    /// Wire: 32 bits.
    pub glance: u32,
    /// Lua `bTargetVulnerable`
    pub target_vulnerable: bool,
    /// Lua `bTargetKilled`: the log prints an extra "killed" line
    pub target_killed: bool,
    /// Lua `bPeriodic`: damage-over-time tick
    pub periodic: bool,
    /// Lua `eDamageType` = `GameLib.CodeEnumDamageType`: 1 Physical, 2 Tech, 3 Magic, 4 Heal, 5 HealShields, 6 Fall, 7 Suffocate
    /// Wire: 3 bits.
    pub damage_type: u8,
    /// Lua `eEffectType` (`Spell.CodeEnumSpellEffectType`), kinds 3 and 4 only
    /// Wire: 8 bits.
    pub effect_type: u8,
    /// kind 3 has a header quirk, see 0x0247
    pub header: CombatLogSpellHeader,
}

impl Wire for CombatLogDamage {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 32 + 1 + 1 + 1 + 3 + 8 + <CombatLogSpellHeader as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.damage as u64, 32);
        w.put(self.raw_damage as u64, 32);
        w.put(self.shield as u64, 32);
        w.put(self.absorption as u64, 32);
        w.put(self.overkill as u64, 32);
        w.put(self.glance as u64, 32);
        w.write_bool(self.target_vulnerable);
        w.write_bool(self.target_killed);
        w.write_bool(self.periodic);
        w.write_uint(self.damage_type as u64, 3, "CombatLogDamage.damage_type")?;
        w.put(self.effect_type as u64, 8);
        self.header.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_damage = r.read_bits(32)? as u32;
        let f_raw_damage = r.read_bits(32)? as u32;
        let f_shield = r.read_bits(32)? as u32;
        let f_absorption = r.read_bits(32)? as u32;
        let f_overkill = r.read_bits(32)? as u32;
        let f_glance = r.read_bits(32)? as u32;
        let f_target_vulnerable = r.read_bool()?;
        let f_target_killed = r.read_bool()?;
        let f_periodic = r.read_bool()?;
        let f_damage_type = r.read_bits(3)? as u8;
        let f_effect_type = r.read_bits(8)? as u8;
        let f_header = CombatLogSpellHeader::decode(r)?;
        Ok(Self { damage: f_damage, raw_damage: f_raw_damage, shield: f_shield, absorption: f_absorption, overkill: f_overkill, glance: f_glance, target_vulnerable: f_target_vulnerable, target_killed: f_target_killed, periodic: f_periodic, damage_type: f_damage_type, effect_type: f_effect_type, header: f_header })
    }
}

/// Nested structure CombatLogReflect.
///
/// Client functions: read `FUN_14009f3c0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogReflect {
    /// Lua `nDamageAmount`
    /// Wire: 32 bits.
    pub damage: u32,
    /// Lua `nRawDamage`
    /// Wire: 32 bits.
    pub raw_damage: u32,
    /// Lua `nShield`
    /// Wire: 32 bits.
    pub shield: u32,
    /// Lua `nAbsorption`
    /// Wire: 32 bits.
    pub absorption: u32,
    /// Lua `nOverKill`
    /// Wire: 32 bits.
    pub overkill: u32,
    /// Lua `nGlanceAmount`
    /// Wire: 32 bits.
    pub glance: u32,
    /// Lua `bTargetKilled`
    pub target_killed: bool,
    /// never read by the handler; by position the `periodic` flag
    pub unknown_1c: bool,
    /// Lua `eDamageType`
    /// Wire: 3 bits.
    pub damage_type: u8,
    /// Lua `eEffectType`
    /// Wire: 8 bits.
    pub effect_type: u8,
    pub header: CombatLogSpellHeader,
}

impl Wire for CombatLogReflect {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 32 + 1 + 1 + 3 + 8 + <CombatLogSpellHeader as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.damage as u64, 32);
        w.put(self.raw_damage as u64, 32);
        w.put(self.shield as u64, 32);
        w.put(self.absorption as u64, 32);
        w.put(self.overkill as u64, 32);
        w.put(self.glance as u64, 32);
        w.write_bool(self.target_killed);
        w.write_bool(self.unknown_1c);
        w.write_uint(self.damage_type as u64, 3, "CombatLogReflect.damage_type")?;
        w.put(self.effect_type as u64, 8);
        self.header.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_damage = r.read_bits(32)? as u32;
        let f_raw_damage = r.read_bits(32)? as u32;
        let f_shield = r.read_bits(32)? as u32;
        let f_absorption = r.read_bits(32)? as u32;
        let f_overkill = r.read_bits(32)? as u32;
        let f_glance = r.read_bits(32)? as u32;
        let f_target_killed = r.read_bool()?;
        let f_unknown_1c = r.read_bool()?;
        let f_damage_type = r.read_bits(3)? as u8;
        let f_effect_type = r.read_bits(8)? as u8;
        let f_header = CombatLogSpellHeader::decode(r)?;
        Ok(Self { damage: f_damage, raw_damage: f_raw_damage, shield: f_shield, absorption: f_absorption, overkill: f_overkill, glance: f_glance, target_killed: f_target_killed, unknown_1c: f_unknown_1c, damage_type: f_damage_type, effect_type: f_effect_type, header: f_header })
    }
}

/// Nested structure CombatLogFallingDamage.
///
/// Client functions: read `FUN_14007a040`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogFallingDamage {
    /// Lua `unitCaster`: the unit that fell
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Lua `nDamageAmount`
    /// Wire: 32 bits.
    pub damage: u32,
}

impl Wire for CombatLogFallingDamage {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.damage as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_damage = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, damage: f_damage })
    }
}

/// Nested structure CombatLogLifeSteal.
///
/// Client functions: read `FUN_140080bf0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogLifeSteal {
    /// Lua `unitCaster`: the unit that gained the health
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Lua `nHealthStolen`
    /// Wire: 32 bits.
    pub health_stolen: u32,
    /// Lua `nAbsorption`
    /// Wire: 32 bits.
    pub absorption: u32,
}

impl Wire for CombatLogLifeSteal {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.health_stolen as u64, 32);
        w.put(self.absorption as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_health_stolen = r.read_bits(32)? as u32;
        let f_absorption = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, health_stolen: f_health_stolen, absorption: f_absorption })
    }
}

/// Nested structure CombatLogDispel.
///
/// Client functions: read `FUN_14009f500`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogDispel {
    /// Lua `bRemovesSingleInstance`: one stack removed rather than the whole effect
    pub removes_single_instance: bool,
    /// Lua `nInstancesRemoved`
    /// Wire: 32 bits.
    pub instances_removed: u32,
    /// Lua `splRemovedSpell`: the effect that was dispelled
    /// Wire: 18 bits.
    pub removed_spell_id: u32,
    pub header: CombatLogSpellHeader,
}

impl Wire for CombatLogDispel {
    const MIN_BITS: usize = 1 + 32 + 18 + <CombatLogSpellHeader as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.removes_single_instance);
        w.put(self.instances_removed as u64, 32);
        w.write_uint(self.removed_spell_id as u64, 18, "CombatLogDispel.removed_spell_id")?;
        self.header.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_removes_single_instance = r.read_bool()?;
        let f_instances_removed = r.read_bits(32)? as u32;
        let f_removed_spell_id = r.read_bits(18)? as u32;
        let f_header = CombatLogSpellHeader::decode(r)?;
        Ok(Self { removes_single_instance: f_removes_single_instance, instances_removed: f_instances_removed, removed_spell_id: f_removed_spell_id, header: f_header })
    }
}

/// Nested structure CombatLogHeal.
///
/// Client functions: read `FUN_14009f580`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogHeal {
    /// Lua `nHealAmount`: health restored, without overheal
    /// Wire: 32 bits.
    pub heal: u32,
    /// Lua `nOverheal`
    /// Wire: 32 bits.
    pub overheal: u32,
    /// Lua `nAbsorption` for kind 13. The kind 12 handler does not copy it, so `CombatLogHeal` always reports 0
    /// Wire: 32 bits.
    pub absorption: u32,
    /// Lua `eEffectType`
    /// Wire: 8 bits.
    pub effect_type: u8,
    pub header: CombatLogSpellHeader,
}

impl Wire for CombatLogHeal {
    const MIN_BITS: usize = 32 + 32 + 32 + 8 + <CombatLogSpellHeader as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.heal as u64, 32);
        w.put(self.overheal as u64, 32);
        w.put(self.absorption as u64, 32);
        w.put(self.effect_type as u64, 8);
        self.header.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_heal = r.read_bits(32)? as u32;
        let f_overheal = r.read_bits(32)? as u32;
        let f_absorption = r.read_bits(32)? as u32;
        let f_effect_type = r.read_bits(8)? as u8;
        let f_header = CombatLogSpellHeader::decode(r)?;
        Ok(Self { heal: f_heal, overheal: f_overheal, absorption: f_absorption, effect_type: f_effect_type, header: f_header })
    }
}

/// Nested structure CombatLogTransference.
///
/// Client functions: read `FUN_14009f6b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogTransference {
    /// Lua `nDamageAmount`
    /// Wire: 32 bits.
    pub damage: u32,
    /// Lua `eDamageType`
    /// Wire: 3 bits.
    pub damage_type: u8,
    /// Lua `nShield`
    /// Wire: 32 bits.
    pub shield: u32,
    /// Lua `nAbsorption`
    /// Wire: 32 bits.
    pub absorption: u32,
    /// Lua `nOverkill`
    /// Wire: 32 bits.
    pub overkill: u32,
    /// Lua `nGlanceAmount`
    /// Wire: 32 bits.
    pub glance: u32,
    /// Lua `bTargetVulnerable`
    pub target_vulnerable: bool,
    /// Lua `tHealData`, one row each
    pub heals: Vec<CombatLogTransferenceHeal>,
    pub header: CombatLogSpellHeader,
}

impl Wire for CombatLogTransference {
    const MIN_BITS: usize = 32 + 3 + 32 + 32 + 32 + 32 + 1 + 32 + <CombatLogSpellHeader as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.damage as u64, 32);
        w.write_uint(self.damage_type as u64, 3, "CombatLogTransference.damage_type")?;
        w.put(self.shield as u64, 32);
        w.put(self.absorption as u64, 32);
        w.put(self.overkill as u64, 32);
        w.put(self.glance as u64, 32);
        w.write_bool(self.target_vulnerable);
        let n_heal_count = self.heals.len();
        w.write_count(n_heal_count, 32, "CombatLogTransference.heal_count")?;
        for e in self.heals.iter() {
            (*e).encode(w)?;
        }
        self.header.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_damage = r.read_bits(32)? as u32;
        let f_damage_type = r.read_bits(3)? as u8;
        let f_shield = r.read_bits(32)? as u32;
        let f_absorption = r.read_bits(32)? as u32;
        let f_overkill = r.read_bits(32)? as u32;
        let f_glance = r.read_bits(32)? as u32;
        let f_target_vulnerable = r.read_bool()?;
        let n_heal_count = r.read_count(32, <CombatLogTransferenceHeal as Wire>::MIN_BITS, "CombatLogTransference.heal_count")?;
        let mut f_heals = Vec::with_capacity(n_heal_count);
        for _ in 0..n_heal_count { f_heals.push(CombatLogTransferenceHeal::decode(r)?); }
        let f_header = CombatLogSpellHeader::decode(r)?;
        Ok(Self { damage: f_damage, damage_type: f_damage_type, shield: f_shield, absorption: f_absorption, overkill: f_overkill, glance: f_glance, target_vulnerable: f_target_vulnerable, heals: f_heals, header: f_header })
    }
}

/// Nested structure CombatLogTransferenceHeal.
///
/// Client functions: read `FUN_14009f610`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogTransferenceHeal {
    /// Lua `unitHealed`
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Lua `nHealAmount`
    /// Wire: 32 bits.
    pub heal: u32,
    /// Lua `eVitalType` = `GameLib.CodeEnumVital` (1 Health, 3 ShieldCapacity, ...; list under 0x0247)
    /// Wire: 5 bits.
    pub vital: u8,
    /// Lua `nOverheal`
    /// Wire: 32 bits.
    pub overheal: u32,
    /// Lua `nAbsorption`
    /// Wire: 32 bits.
    pub absorption: u32,
}

impl Wire for CombatLogTransferenceHeal {
    const MIN_BITS: usize = 32 + 32 + 5 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.heal as u64, 32);
        w.write_uint(self.vital as u64, 5, "CombatLogTransferenceHeal.vital")?;
        w.put(self.overheal as u64, 32);
        w.put(self.absorption as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_heal = r.read_bits(32)? as u32;
        let f_vital = r.read_bits(5)? as u8;
        let f_overheal = r.read_bits(32)? as u32;
        let f_absorption = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, heal: f_heal, vital: f_vital, overheal: f_overheal, absorption: f_absorption })
    }
}

/// Nested structure CombatLogVitalModifier.
///
/// Client functions: read `FUN_14009f820`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogVitalModifier {
    /// Lua `nAmount` after truncation to an integer (CVTTSS2SI in FUN_14060f170)
    pub amount: f32,
    /// Lua `eVitalType` = `GameLib.CodeEnumVital` (client default when not set: 0x1F)
    /// Wire: 5 bits.
    pub vital: u8,
    /// Lua `bShowCombatLog`: CombatLog.lua prints the line only when set
    pub show_combat_log: bool,
    pub header: CombatLogSpellHeader,
}

impl Wire for CombatLogVitalModifier {
    const MIN_BITS: usize = 32 + 5 + 1 + <CombatLogSpellHeader as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_f32(self.amount);
        w.write_uint(self.vital as u64, 5, "CombatLogVitalModifier.vital")?;
        w.write_bool(self.show_combat_log);
        self.header.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_amount = r.read_f32()?;
        let f_vital = r.read_bits(5)? as u8;
        let f_show_combat_log = r.read_bool()?;
        let f_header = CombatLogSpellHeader::decode(r)?;
        Ok(Self { amount: f_amount, vital: f_vital, show_combat_log: f_show_combat_log, header: f_header })
    }
}

/// Nested structure CombatLogFlag.
///
/// Client functions: read `FUN_14009f8a0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogFlag {
    /// kind 17: Lua `bMultiHit` (CombatLog.lua picks its multi-hit deflect wording); kind 25: Lua `bDismounted` (1 = dismounted, 0 = mounted)
    pub flag: bool,
    pub header: CombatLogSpellHeader,
}

impl Wire for CombatLogFlag {
    const MIN_BITS: usize = 1 + <CombatLogSpellHeader as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.flag);
        self.header.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_flag = r.read_bool()?;
        let f_header = CombatLogSpellHeader::decode(r)?;
        Ok(Self { flag: f_flag, header: f_header })
    }
}

/// Nested structure CombatLogInterrupted.
///
/// Client functions: read `FUN_14009f8f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogInterrupted {
    /// Lua `splInterruptingSpell`
    /// Wire: 18 bits.
    pub interrupting_spell_id: u32,
    /// Lua `eCastResult`: a `Spell4CastResult` row id (client default when not set: 0x14C); `strCastResult` is built from it by FUN_1405648a0
    /// Wire: 9 bits.
    pub cast_result: u16,
    pub header: CombatLogSpellHeader,
}

impl Wire for CombatLogInterrupted {
    const MIN_BITS: usize = 18 + 9 + <CombatLogSpellHeader as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.interrupting_spell_id as u64, 18, "CombatLogInterrupted.interrupting_spell_id")?;
        w.write_uint(self.cast_result as u64, 9, "CombatLogInterrupted.cast_result")?;
        self.header.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_interrupting_spell_id = r.read_bits(18)? as u32;
        let f_cast_result = r.read_bits(9)? as u16;
        let f_header = CombatLogSpellHeader::decode(r)?;
        Ok(Self { interrupting_spell_id: f_interrupting_spell_id, cast_result: f_cast_result, header: f_header })
    }
}

/// Nested structure CombatLogKillStreak.
///
/// Client functions: read `FUN_140097620`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogKillStreak {
    /// Lua `unitCaster`
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Lua `eStatType` (`CombatFloater.CodeEnumCombatMomentum`; values not read; client default when not set: 0x1F)
    /// Wire: 5 bits.
    pub stat_type: u8,
    /// Lua `nStreakAmount`
    /// Wire: 32 bits.
    pub streak: u32,
}

impl Wire for CombatLogKillStreak {
    const MIN_BITS: usize = 32 + 5 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.stat_type as u64, 5, "CombatLogKillStreak.stat_type")?;
        w.put(self.streak as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_stat_type = r.read_bits(5)? as u8;
        let f_streak = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, stat_type: f_stat_type, streak: f_streak })
    }
}

/// Nested structure CombatLogUnit.
///
/// Client functions: read `FUN_14007ab50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogUnit {
    /// Lua `unitCaster`: the unit that died / was resurrected / changed its action set
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for CombatLogUnit {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id })
    }
}

/// Nested structure CombatLogStealth.
///
/// Client functions: read `FUN_14007c340`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogStealth {
    /// Lua `unitCaster`
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Lua `bExiting`: 1 = left stealth, 0 = entered
    pub exiting: bool,
}

impl Wire for CombatLogStealth {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.exiting);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_exiting = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, exiting: f_exiting })
    }
}

/// Nested structure CombatLogPet.
///
/// Client functions: read `FUN_14009f960`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogPet {
    /// Lua `bDismissed`
    pub dismissed: bool,
    /// Lua `bKilled`; CombatLog.lua prints its "summoned" line when both are 0
    pub killed: bool,
    pub header: CombatLogSpellHeader,
}

impl Wire for CombatLogPet {
    const MIN_BITS: usize = 1 + 1 + <CombatLogSpellHeader as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.dismissed);
        w.write_bool(self.killed);
        self.header.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_dismissed = r.read_bool()?;
        let f_killed = r.read_bool()?;
        let f_header = CombatLogSpellHeader::decode(r)?;
        Ok(Self { dismissed: f_dismissed, killed: f_killed, header: f_header })
    }
}

/// Nested structure CombatLogExperience.
///
/// Client functions: read `FUN_1400819b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogExperience {
    /// Lua `unitCaster`
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Lua `nXP`
    /// Wire: 32 bits.
    pub xp: u32,
    /// Lua `nRestXP`: the part from rested bonus
    /// Wire: 32 bits.
    pub rest_xp: u32,
    /// Lua `nElderPoints`
    /// Wire: 32 bits.
    pub elder_points: u32,
    /// Lua `nRestEP`
    /// Wire: 32 bits.
    pub rest_elder_points: u32,
}

impl Wire for CombatLogExperience {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.xp as u64, 32);
        w.put(self.rest_xp as u64, 32);
        w.put(self.elder_points as u64, 32);
        w.put(self.rest_elder_points as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_xp = r.read_bits(32)? as u32;
        let f_rest_xp = r.read_bits(32)? as u32;
        let f_elder_points = r.read_bits(32)? as u32;
        let f_rest_elder_points = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, xp: f_xp, rest_xp: f_rest_xp, elder_points: f_elder_points, rest_elder_points: f_rest_elder_points })
    }
}

/// Nested structure CombatLogModifying.
///
/// Client functions: read `FUN_14009f9d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogModifying {
    /// Lua `unitCaster`
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Lua `itemHost`
    /// Wire: 18 bits.
    pub host_item_id: u32,
    /// Lua `itemAdded`
    /// Wire: 32 bits.
    pub added_item_id: u32,
    /// Lua `itemRemoved`
    /// Wire: 32 bits.
    pub removed_item_id: u32,
}

impl Wire for CombatLogModifying {
    const MIN_BITS: usize = 32 + 18 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.host_item_id as u64, 18, "CombatLogModifying.host_item_id")?;
        w.put(self.added_item_id as u64, 32);
        w.put(self.removed_item_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_host_item_id = r.read_bits(18)? as u32;
        let f_added_item_id = r.read_bits(32)? as u32;
        let f_removed_item_id = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, host_item_id: f_host_item_id, added_item_id: f_added_item_id, removed_item_id: f_removed_item_id })
    }
}

/// Nested structure CombatLogDurabilityLoss.
///
/// Client functions: read `FUN_14009c990`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogDurabilityLoss {
    /// Lua `unitCaster`
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Lua `nAmount` (pushed as a float)
    pub amount: f32,
}

impl Wire for CombatLogDurabilityLoss {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_f32(self.amount);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_amount = r.read_f32()?;
        Ok(Self { unit_id: f_unit_id, amount: f_amount })
    }
}

/// Nested structure CombatLogItem.
///
/// Client functions: read `FUN_140080e80`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogItem {
    /// must be the local player; not passed to Lua
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// item table id (FUN_1400b5df0); Lua `itemDestroyed`, count 1
    /// Wire: 18 bits.
    pub item_id: u32,
}

impl Wire for CombatLogItem {
    const MIN_BITS: usize = 32 + 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.item_id as u64, 18, "CombatLogItem.item_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_item_id = r.read_bits(18)? as u32;
        Ok(Self { unit_id: f_unit_id, item_id: f_item_id })
    }
}

/// Nested structure CombatLogBuildSwitch.
///
/// Client functions: read `FUN_140098160`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogBuildSwitch {
    /// Lua `unitCaster`
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Lua `nNewSpecIndex`: the action set switched to
    /// Wire: 3 bits.
    pub spec_index: u8,
}

impl Wire for CombatLogBuildSwitch {
    const MIN_BITS: usize = 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.spec_index as u64, 3, "CombatLogBuildSwitch.spec_index")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_spec_index = r.read_bits(3)? as u8;
        Ok(Self { unit_id: f_unit_id, spec_index: f_spec_index })
    }
}

/// Nested structure CombatLogDatacube.
///
/// Client functions: read `FUN_14009fa50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLogDatacube {
    /// Lua `unitCaster`
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Lua `eDatacubeType` (the `DatacubeLib.DatacubeType_*` values; not read)
    /// Wire: 3 bits.
    pub datacube_type: u8,
    /// Lua `bHasPieces`
    pub has_pieces: bool,
}

impl Wire for CombatLogDatacube {
    const MIN_BITS: usize = 32 + 3 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.datacube_type as u64, 3, "CombatLogDatacube.datacube_type")?;
        w.write_bool(self.has_pieces);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_datacube_type = r.read_bits(3)? as u8;
        let f_has_pieces = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, datacube_type: f_datacube_type, has_pieces: f_has_pieces })
    }
}

/// Nested structure QuestInitCompleted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestInitCompleted {
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40)
    /// Wire: 15 bits.
    pub quest_id: u16,
    /// only matters for repeatable quests (`questRepeatPeriodEnum` != 0): 1 runs the full state setter, which also books the completion in the periodic tracker (FUN_14048a1f0); 0 only records that the quest has been completed before. Candidate meaning: completed in the current daily / weekly period
    pub counts_for_period: bool,
}

impl Wire for QuestInitCompleted {
    const MIN_BITS: usize = 15 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestInitCompleted.quest_id")?;
        w.write_bool(self.counts_for_period);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        let f_counts_for_period = r.read_bool()?;
        Ok(Self { quest_id: f_quest_id, counts_for_period: f_counts_for_period })
    }
}

/// Nested structure QuestInitInactive.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestInitInactive {
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40)
    /// Wire: 15 bits.
    pub quest_id: u16,
    /// `Quest.QuestState_*`; meant for 4 Botched, 5 Mentioned, 6 Abandoned, 7 Ignored (the setter is called with no objective id)
    /// Wire: 4 bits.
    pub state: u8,
}

impl Wire for QuestInitInactive {
    const MIN_BITS: usize = 15 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestInitInactive.quest_id")?;
        w.write_uint(self.state as u64, 4, "QuestInitInactive.state")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        let f_state = r.read_bits(4)? as u8;
        Ok(Self { quest_id: f_quest_id, state: f_state })
    }
}

/// Nested structure QuestInitActive.
///
/// Client functions: read `FUN_14008f170`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestInitActive {
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40)
    /// Wire: 15 bits.
    pub quest_id: u16,
    /// `Quest.QuestState_*`: 1 Accepted or 2 Achieved
    /// Wire: 4 bits.
    pub state: u8,
    /// as in 0x035C: 0, or the `QuestObjective.tbl` row for the quest's variable objective slot
    /// Wire: 32 bits.
    pub dynamic_objective_id: u32,
    /// the entry's flag word (entry+0x44): bit 1 (value 2) = tracked (`Quest:IsTracked`); bits 2..7 = objective 0..5 complete (the client recomputes these from the counters when a 0x0361 arrives, but not here: send them); bit 0 unknown
    /// Wire: 32 bits.
    pub flags: u32,
    /// current counter of each objective, by objective index
    pub objective_counts: Vec<u32>,
    /// for a timed quest (`Quest2.maxTimeAllowedMS` != 0): milliseconds left; 0 = no timer state
    /// Wire: 32 bits.
    pub time_remaining_ms: u32,
    /// per objective with `QuestObjective.maxTimeAllowedMS`: milliseconds left; 0 = none
    pub objective_time_remaining_ms: Vec<u32>,
}

impl Wire for QuestInitActive {
    const MIN_BITS: usize = 15 + 4 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestInitActive.quest_id")?;
        w.write_uint(self.state as u64, 4, "QuestInitActive.state")?;
        w.put(self.dynamic_objective_id as u64, 32);
        w.put(self.flags as u64, 32);
        let n_objective_count = self.objective_counts.len();
        if self.objective_time_remaining_ms.len() != n_objective_count { return Err(EncodeError::CountMismatch { field: "QuestInitActive.objective_count", a: n_objective_count, b: self.objective_time_remaining_ms.len() }); }
        w.write_count(n_objective_count, 32, "QuestInitActive.objective_count")?;
        for e in self.objective_counts.iter() {
            w.put(*e as u64, 32);
        }
        w.put(self.time_remaining_ms as u64, 32);
        for e in self.objective_time_remaining_ms.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        let f_state = r.read_bits(4)? as u8;
        let f_dynamic_objective_id = r.read_bits(32)? as u32;
        let f_flags = r.read_bits(32)? as u32;
        let n_objective_count = r.read_count(32, (32) + (32), "QuestInitActive.objective_count")?;
        let mut f_objective_counts = Vec::with_capacity(n_objective_count);
        for _ in 0..n_objective_count { f_objective_counts.push(r.read_bits(32)? as u32); }
        let f_time_remaining_ms = r.read_bits(32)? as u32;
        let mut f_objective_time_remaining_ms = Vec::with_capacity(n_objective_count);
        for _ in 0..n_objective_count { f_objective_time_remaining_ms.push(r.read_bits(32)? as u32); }
        Ok(Self { quest_id: f_quest_id, state: f_state, dynamic_objective_id: f_dynamic_objective_id, flags: f_flags, objective_counts: f_objective_counts, time_remaining_ms: f_time_remaining_ms, objective_time_remaining_ms: f_objective_time_remaining_ms })
    }
}

/// Nested structure LuaEventParam.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LuaEventParam {
    /// chosen by `type` (reader table 0x140c1eb98)
    pub value: LuaEventValue,
}

impl Wire for LuaEventParam {
    const MIN_BITS: usize = 32 + LuaEventValue::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value.tag() as u64, 32);
        self.value.encode_body(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let t_type = r.read_bits(32)?;
        let f_value = LuaEventValue::decode_body(t_type, r, "LuaEventParam.value")?;
        Ok(Self { value: f_value })
    }
}

/// Nested structure LuaEventInt.
///
/// Client functions: read `FUN_14007ab50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LuaEventInt {
    /// passed as an integer
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for LuaEventInt {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { value: f_value })
    }
}

/// Nested structure LuaEventString.
///
/// Client functions: read `FUN_14008f520`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LuaEventString {
    /// passed as a string
    pub value: WString,
}

impl Wire for LuaEventString {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.value, "LuaEventString.value")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value = r.read_wstring("LuaEventString.value")?;
        Ok(Self { value: f_value })
    }
}

/// Nested structure LuaEventUnit.
///
/// Client functions: read `FUN_14007ab50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LuaEventUnit {
    /// passed as a Unit object
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for LuaEventUnit {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id })
    }
}

/// Nested structure LuaEventBool.
///
/// Client functions: read `FUN_1400807f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LuaEventBool {
    /// passed as a boolean
    pub value: bool,
}

impl Wire for LuaEventBool {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.value);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value = r.read_bool()?;
        Ok(Self { value: f_value })
    }
}

/// Nested structure LuaEventObject.
///
/// Client functions: read `FUN_140080d30`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LuaEventObject {
    /// resolved through FUN_1400b5df0(DAT_140c658f0, id); which object kind that manager holds was not traced
    /// Wire: 18 bits.
    pub object_id: u32,
}

impl Wire for LuaEventObject {
    const MIN_BITS: usize = 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.object_id as u64, 18, "LuaEventObject.object_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_object_id = r.read_bits(18)? as u32;
        Ok(Self { object_id: f_object_id })
    }
}

/// Nested structure LuaEventQuest.
///
/// Client functions: read `FUN_14007c3a0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LuaEventQuest {
    /// passed as a Quest object
    /// Wire: 15 bits.
    pub quest_id: u16,
}

impl Wire for LuaEventQuest {
    const MIN_BITS: usize = 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "LuaEventQuest.quest_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        Ok(Self { quest_id: f_quest_id })
    }
}

/// Nested structure VendorCategory.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VendorCategory {
    /// Lua `idGroup`; items refer to it with their own `group_id`
    /// Wire: 32 bits.
    pub group_id: u32,
    /// localized text id; Lua `strName` is its text (FUN_14034bdd0)
    /// Wire: 32 bits.
    pub name_text_id: u32,
}

impl Wire for VendorCategory {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 32);
        w.put(self.name_text_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(32)? as u32;
        let f_name_text_id = r.read_bits(32)? as u32;
        Ok(Self { group_id: f_group_id, name_text_id: f_name_text_id })
    }
}

/// Nested structure VendorItem.
///
/// Client functions: read `FUN_140097ae0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VendorItem {
    /// Lua `idUnique`: the entry's id within this vendor. C2S 0x00BE sends it back; a single-item update matches on it
    /// Wire: 32 bits.
    pub index: u32,
    /// Lua `eType` (`Item.CodeEnumLootItemType`). The client handles three values: 0 = an item (`item_id` is an `Item2` id; Lua `itemData`), 4 = a spell (`Spell4` id; Lua `splData`), 5 = a currency (`CurrencyType.tbl` id). Any other value drops the entry
    /// Wire: 4 bits.
    pub item_type: u8,
    /// Lua `idItem`; meaning by `item_type`
    /// Wire: 32 bits.
    pub item_id: u32,
    /// `item_type` 5 only: the currency type of the price. Not read for the other types
    /// Wire: 32 bits.
    pub currency_price_type: u32,
    /// Lua `nStockCount`: 0 = unlimited; otherwise the addon shows the count and caps the amount spinner. In a single-item update, 0 on an `item_type` 0 entry removes it
    /// Wire: 32 bits.
    pub stock_count: u32,
    /// Lua `idPrereq` (`Prerequisite.tbl`); the client evaluates it itself for `bMeetsPreq` and disables Buy when it fails
    /// Wire: 17 bits.
    pub prerequisite_id: u32,
    /// `item_type` 5 only: the price amount. Not read for the other types
    /// Wire: 32 bits.
    pub currency_price_amount: u32,
    /// Lua `idGroup`: the VendorCategory this entry is listed under
    /// Wire: 32 bits.
    pub group_id: u32,
    /// bit 0 = leave the entry out of the list when the prerequisite is not met; bit 1 = Lua `bIsSpecial`; bit 2 = Lua `bFutureStock` (shown but not buyable)
    /// Wire: 32 bits.
    pub flags: u32,
    /// item instance data for the tooltip item (client entry +0x30): the same 64-bit packed value as VendorBuybackItem `unknown_10`. 0 for a plain item
    /// Wire: 64 bits.
    pub unknown_28: u64,
    /// item instance data (client entry +0x38): the same packed 32-bit value as VendorBuybackItem `unknown_18`. 0 for a plain item
    /// Wire: 32 bits.
    pub unknown_30: u32,
    /// price override 1 and 2 (Lua `tPriceInfo` fields with suffix 1 and 2)
    pub costs: [VendorItemCost; 2],
}

impl Wire for VendorItem {
    const MIN_BITS: usize = 32 + 4 + 32 + 32 + 32 + 17 + 32 + 32 + 32 + 64 + 32 + 2 * (<VendorItemCost as Wire>::MIN_BITS);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.index as u64, 32);
        w.write_uint(self.item_type as u64, 4, "VendorItem.item_type")?;
        w.put(self.item_id as u64, 32);
        w.put(self.currency_price_type as u64, 32);
        w.put(self.stock_count as u64, 32);
        w.write_uint(self.prerequisite_id as u64, 17, "VendorItem.prerequisite_id")?;
        w.put(self.currency_price_amount as u64, 32);
        w.put(self.group_id as u64, 32);
        w.put(self.flags as u64, 32);
        w.put(self.unknown_28 as u64, 64);
        w.put(self.unknown_30 as u64, 32);
        for e in self.costs.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_index = r.read_bits(32)? as u32;
        let f_item_type = r.read_bits(4)? as u8;
        let f_item_id = r.read_bits(32)? as u32;
        let f_currency_price_type = r.read_bits(32)? as u32;
        let f_stock_count = r.read_bits(32)? as u32;
        let f_prerequisite_id = r.read_bits(17)? as u32;
        let f_currency_price_amount = r.read_bits(32)? as u32;
        let f_group_id = r.read_bits(32)? as u32;
        let f_flags = r.read_bits(32)? as u32;
        let f_unknown_28 = r.read_bits(64)? as u64;
        let f_unknown_30 = r.read_bits(32)? as u32;
        let f_costs = [VendorItemCost::decode(r)?, VendorItemCost::decode(r)?];
        Ok(Self { index: f_index, item_type: f_item_type, item_id: f_item_id, currency_price_type: f_currency_price_type, stock_count: f_stock_count, prerequisite_id: f_prerequisite_id, currency_price_amount: f_currency_price_amount, group_id: f_group_id, flags: f_flags, unknown_28: f_unknown_28, unknown_30: f_unknown_30, costs: f_costs })
    }
}

/// Nested structure VendorItemCost.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VendorItemCost {
    /// 0 = no override: use the item's own price; 1 = paid with items (`id` is the `Item2` id, Lua `itemExchange`); 2 = paid in a currency (`id` is the currency type, Lua `eCurrencyType`); 3 = paid in an account currency (`id`, Lua `eAccountCurrencyType`)
    /// Wire: 3 bits.
    pub kind: u8,
    /// Lua `nAmount`
    /// Wire: 32 bits.
    pub amount: u32,
    /// meaning by `kind`. For kinds 1 and 3 the client sets the currency type field to 0xF
    /// Wire: 32 bits.
    pub id: u32,
}

impl Wire for VendorItemCost {
    const MIN_BITS: usize = 3 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.kind as u64, 3, "VendorItemCost.kind")?;
        w.put(self.amount as u64, 32);
        w.put(self.id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_kind = r.read_bits(3)? as u8;
        let f_amount = r.read_bits(32)? as u32;
        let f_id = r.read_bits(32)? as u32;
        Ok(Self { kind: f_kind, amount: f_amount, id: f_id })
    }
}

/// Nested structure VendorBuybackItem.
///
/// Client functions: read `FUN_14008e3e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VendorBuybackItem {
    /// Lua `idUnique`; C2S 0x00BB and S2C 0x00BD name it
    /// Wire: 32 bits.
    pub buyback_id: u32,
    /// `Item2` id (Lua `idItem`); an unknown id fails the entry
    /// Wire: 18 bits.
    pub item_id: u32,
    /// Lua `nStackSize`: how many were sold
    /// Wire: 32 bits.
    pub quantity: u32,
    /// item instance data (client entry +0x30): unpacked as 7 bytes plus a top byte; 0 = none
    /// Wire: 64 bits.
    pub unknown_10: u64,
    /// item instance data (client entry +0x38): unpacked as 3 bits, 3 bits, 1 bit, then eight 3-bit values (candidate: rune slot layout)
    /// Wire: 32 bits.
    pub unknown_18: u32,
    /// item instance data (client entry +0x40): unpacked as 4 bits and three 10-bit values
    /// Wire: 64 bits.
    pub unknown_20: u64,
    /// client entry +0x28; passed to the character-name cache FUN_1403f82f0 (which asks the server with C2S 0x0597 for unknown ids): candidate crafter character id
    /// Wire: 64 bits.
    pub unknown_28: u64,
    /// item instance data (client entry +0x48)
    /// Wire: 18 bits.
    pub unknown_30: u32,
    /// item instance data (client entry +0x4C); read as 20 raw bytes
    pub unknown_34: [u32; 5],
    /// item instance data (client entry +0x64); read as 32 raw bytes. The client counts the leading used entries: 1 + index of the last non-zero (candidate: rune per slot)
    pub unknown_48: [u32; 8],
    /// buyback price 1 (Lua `tPriceInfo.nAmount1`)
    /// Wire: 64 bits.
    pub price1_amount: u64,
    /// buyback price 2 (Lua `tPriceInfo.nAmount2`)
    /// Wire: 64 bits.
    pub price2_amount: u64,
    /// currency type of price 1 (Lua `eCurrencyType1`); 1 is the type the vendor multiplier applies to, i.e. the ordinary money
    /// Wire: 4 bits.
    pub price1_currency_type: u8,
    /// currency type of price 2
    /// Wire: 4 bits.
    pub price2_currency_type: u8,
    /// client entry +0xF8; passed to FUN_140445320 while building the tooltip item
    /// Wire: 32 bits.
    pub unknown_80: u32,
}

impl Wire for VendorBuybackItem {
    const MIN_BITS: usize = 32 + 18 + 32 + 64 + 32 + 64 + 64 + 18 + 5 * (32) + 8 * (32) + 64 + 64 + 4 + 4 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.buyback_id as u64, 32);
        w.write_uint(self.item_id as u64, 18, "VendorBuybackItem.item_id")?;
        w.put(self.quantity as u64, 32);
        w.put(self.unknown_10 as u64, 64);
        w.put(self.unknown_18 as u64, 32);
        w.put(self.unknown_20 as u64, 64);
        w.put(self.unknown_28 as u64, 64);
        w.write_uint(self.unknown_30 as u64, 18, "VendorBuybackItem.unknown_30")?;
        for e in self.unknown_34.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.unknown_48.iter() {
            w.put(*e as u64, 32);
        }
        w.put(self.price1_amount as u64, 64);
        w.put(self.price2_amount as u64, 64);
        w.write_uint(self.price1_currency_type as u64, 4, "VendorBuybackItem.price1_currency_type")?;
        w.write_uint(self.price2_currency_type as u64, 4, "VendorBuybackItem.price2_currency_type")?;
        w.put(self.unknown_80 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_buyback_id = r.read_bits(32)? as u32;
        let f_item_id = r.read_bits(18)? as u32;
        let f_quantity = r.read_bits(32)? as u32;
        let f_unknown_10 = r.read_bits(64)? as u64;
        let f_unknown_18 = r.read_bits(32)? as u32;
        let f_unknown_20 = r.read_bits(64)? as u64;
        let f_unknown_28 = r.read_bits(64)? as u64;
        let f_unknown_30 = r.read_bits(18)? as u32;
        let f_unknown_34 = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_unknown_48 = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_price1_amount = r.read_bits(64)? as u64;
        let f_price2_amount = r.read_bits(64)? as u64;
        let f_price1_currency_type = r.read_bits(4)? as u8;
        let f_price2_currency_type = r.read_bits(4)? as u8;
        let f_unknown_80 = r.read_bits(32)? as u32;
        Ok(Self { buyback_id: f_buyback_id, item_id: f_item_id, quantity: f_quantity, unknown_10: f_unknown_10, unknown_18: f_unknown_18, unknown_20: f_unknown_20, unknown_28: f_unknown_28, unknown_30: f_unknown_30, unknown_34: f_unknown_34, unknown_48: f_unknown_48, price1_amount: f_price1_amount, price2_amount: f_price2_amount, price1_currency_type: f_price1_currency_type, price2_currency_type: f_price2_currency_type, unknown_80: f_unknown_80 })
    }
}

/// Nested structure ItemRecord.
///
/// Client functions: read `FUN_14008c0d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemRecord {
    /// the instance id (item+0x18). Every other item message names the item by it (lookup FUN_1403acbb0)
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// item+0x70; also rewritten by 0x056C. Not traced to a getter
    /// Wire: 64 bits.
    pub unknown_8: u64,
    /// `Item2.tbl` row (FUN_1400b5df0); an unknown id drops the record. For location 4 it is the ability's id instead (FUN_1403ba550)
    /// Wire: 18 bits.
    pub item_id: u32,
    /// where the item is. The reader rejects location 300 and above, slot 0xFFFFFFFF, and location 0 with slot above 30
    pub location: ItemLocation,
    /// item+0x78, `Item:GetStackCount()`; 0 is shown as 1
    /// Wire: 32 bits.
    pub stack_count: u32,
    /// item+0x7C, `Item:GetCharges()`
    /// Wire: 32 bits.
    pub charges: u32,
    /// item+0xB0; also set by 0x056B and 0x056C. Non-zero makes the client build per-instance item data (FUN_14056a430)
    /// Wire: 64 bits.
    pub unknown_28: u64,
    /// item+0xDC; also set by 0x056B and 0x056D
    /// Wire: 32 bits.
    pub unknown_30: u32,
    /// item+0xE0; also set by 0x056B
    /// Wire: 64 bits.
    pub unknown_38: u64,
    /// item+0x84, a fraction of the maximum: the object's default is 1.0 and `Item:GetDurability()` multiplies it with the item's maximum (FUN_1403b5360). 0x01A7 updates it
    pub durability: f32,
    /// item+0x88
    /// Wire: 32 bits.
    pub unknown_44: u32,
    /// item+0x80. Bit 0 = soulbound (`Item:IsSoulbound()` for bind-on-equip items); bit 3 = no return window (`GetReturnTimeRemaining` gives 0). 0x0567 rewrites the byte
    /// Wire: 8 bits.
    pub flags: u8,
    /// when non-zero: the two `return_costs` apply and item+0xEC = now + this (`Item:GetReturnTimeRemaining()`, the vendor refund window)
    /// Wire: 32 bits.
    pub return_time_ms: u32,
    /// when non-zero: item+0x120 = now + this (`Item:GetDurationRemaining()`, items that expire)
    /// Wire: 32 bits.
    pub duration_ms: u32,
    /// item+0x138 = now + this, the time left for `traders` (only used when that list is not empty)
    /// Wire: 32 bits.
    pub trade_window_ms: u32,
    /// exactly two records: what the item cost, as two Money values at item+0xF0 and item+0x108
    pub return_costs: [ItemCost; 2],
    /// item+0x90; with `multipliers` it is passed to FUN_14056aa20 (per-instance stat data). Also sent by 0x056C. Candidate: the schematic a crafted item was made from
    /// Wire: 18 bits.
    pub unknown_70: u32,
    /// item+0x98..: up to five floats; missing ones default to 1.0. Meaning candidate: crafted stat multipliers
    pub multipliers: Vec<f32>,
    /// item+0xBC..: up to eight 32-bit values (FUN_14056aba0). Also sent by 0x056D. Candidate: rune / socket contents
    pub unknown_88: Vec<u32>,
    /// item+0x128: the characters the bound item may still be traded to (`Item:IsTradeableTo(unit)` compares the unit's identity pair). Also sent by 0x007E
    pub traders: Vec<ItemCharacterIdentity>,
    /// item+0xE8; non-zero makes the client build per-instance item data
    /// Wire: 32 bits.
    pub unknown_a0: u32,
}

impl Wire for ItemRecord {
    const MIN_BITS: usize = 64 + 64 + 18 + <ItemLocation as Wire>::MIN_BITS + 32 + 32 + 64 + 32 + 64 + 32 + 32 + 8 + 32 + 32 + 32 + 2 * (<ItemCost as Wire>::MIN_BITS) + 18 + 3 + 4 + 6 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.put(self.unknown_8 as u64, 64);
        w.write_uint(self.item_id as u64, 18, "ItemRecord.item_id")?;
        self.location.encode(w)?;
        w.put(self.stack_count as u64, 32);
        w.put(self.charges as u64, 32);
        w.put(self.unknown_28 as u64, 64);
        w.put(self.unknown_30 as u64, 32);
        w.put(self.unknown_38 as u64, 64);
        w.write_f32(self.durability);
        w.put(self.unknown_44 as u64, 32);
        w.put(self.flags as u64, 8);
        w.put(self.return_time_ms as u64, 32);
        w.put(self.duration_ms as u64, 32);
        w.put(self.trade_window_ms as u64, 32);
        for e in self.return_costs.iter() {
            (*e).encode(w)?;
        }
        w.write_uint(self.unknown_70 as u64, 18, "ItemRecord.unknown_70")?;
        let n_multiplier_count = self.multipliers.len();
        w.write_count(n_multiplier_count, 3, "ItemRecord.multiplier_count")?;
        for e in self.multipliers.iter() {
            w.write_f32(*e);
        }
        let n_unknown_80_count = self.unknown_88.len();
        w.write_count(n_unknown_80_count, 4, "ItemRecord.unknown_80_count")?;
        for e in self.unknown_88.iter() {
            w.put(*e as u64, 32);
        }
        let n_trader_count = self.traders.len();
        w.write_count(n_trader_count, 6, "ItemRecord.trader_count")?;
        for e in self.traders.iter() {
            (*e).encode(w)?;
        }
        w.put(self.unknown_a0 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(64)? as u64;
        let f_item_id = r.read_bits(18)? as u32;
        let f_location = ItemLocation::decode(r)?;
        let f_stack_count = r.read_bits(32)? as u32;
        let f_charges = r.read_bits(32)? as u32;
        let f_unknown_28 = r.read_bits(64)? as u64;
        let f_unknown_30 = r.read_bits(32)? as u32;
        let f_unknown_38 = r.read_bits(64)? as u64;
        let f_durability = r.read_f32()?;
        let f_unknown_44 = r.read_bits(32)? as u32;
        let f_flags = r.read_bits(8)? as u8;
        let f_return_time_ms = r.read_bits(32)? as u32;
        let f_duration_ms = r.read_bits(32)? as u32;
        let f_trade_window_ms = r.read_bits(32)? as u32;
        let f_return_costs = [ItemCost::decode(r)?, ItemCost::decode(r)?];
        let f_unknown_70 = r.read_bits(18)? as u32;
        let n_multiplier_count = r.read_count(3, 32, "ItemRecord.multiplier_count")?;
        let mut f_multipliers = Vec::with_capacity(n_multiplier_count);
        for _ in 0..n_multiplier_count { f_multipliers.push(r.read_f32()?); }
        let n_unknown_80_count = r.read_count(4, 32, "ItemRecord.unknown_80_count")?;
        let mut f_unknown_88 = Vec::with_capacity(n_unknown_80_count);
        for _ in 0..n_unknown_80_count { f_unknown_88.push(r.read_bits(32)? as u32); }
        let n_trader_count = r.read_count(6, <ItemCharacterIdentity as Wire>::MIN_BITS, "ItemRecord.trader_count")?;
        let mut f_traders = Vec::with_capacity(n_trader_count);
        for _ in 0..n_trader_count { f_traders.push(ItemCharacterIdentity::decode(r)?); }
        let f_unknown_a0 = r.read_bits(32)? as u32;
        Ok(Self { item_guid: f_item_guid, unknown_8: f_unknown_8, item_id: f_item_id, location: f_location, stack_count: f_stack_count, charges: f_charges, unknown_28: f_unknown_28, unknown_30: f_unknown_30, unknown_38: f_unknown_38, durability: f_durability, unknown_44: f_unknown_44, flags: f_flags, return_time_ms: f_return_time_ms, duration_ms: f_duration_ms, trade_window_ms: f_trade_window_ms, return_costs: f_return_costs, unknown_70: f_unknown_70, multipliers: f_multipliers, unknown_88: f_unknown_88, traders: f_traders, unknown_a0: f_unknown_a0 })
    }
}

/// Nested structure ItemCost.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemCost {
    /// 0 = none; 1: `id` goes to the Money's exchange-item field; 2: `id` is the currency type (`Money.CodeEnumCurrencyType`, 1 = Credits); 3: `id` goes to the Money's account-currency field
    /// Wire: 3 bits.
    pub kind: u8,
    /// the Money amount
    /// Wire: 32 bits.
    pub amount: u32,
    /// see `kind`
    /// Wire: 32 bits.
    pub id: u32,
}

impl Wire for ItemCost {
    const MIN_BITS: usize = 3 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.kind as u64, 3, "ItemCost.kind")?;
        w.put(self.amount as u64, 32);
        w.put(self.id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_kind = r.read_bits(3)? as u8;
        let f_amount = r.read_bits(32)? as u32;
        let f_id = r.read_bits(32)? as u32;
        Ok(Self { kind: f_kind, amount: f_amount, id: f_id })
    }
}

/// Nested structure ItemCharacterIdentity.
///
/// Client functions: read `FUN_1400852f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemCharacterIdentity {
    /// the character's realm (unit+0x1A0)
    /// Wire: 14 bits.
    pub realm_id: u16,
    /// the character id (unit+0x1A8)
    /// Wire: 64 bits.
    pub character_id: u64,
}

impl Wire for ItemCharacterIdentity {
    const MIN_BITS: usize = 14 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.realm_id as u64, 14, "ItemCharacterIdentity.realm_id")?;
        w.put(self.character_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_realm_id = r.read_bits(14)? as u16;
        let f_character_id = r.read_bits(64)? as u64;
        Ok(Self { realm_id: f_realm_id, character_id: f_character_id })
    }
}

/// Nested structure ItemPlacement.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemPlacement {
    /// the item
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// a location packed as the Lua 'inventory id': (location << 8) + slot, each 8 bits (FUN_14041a1d0 `GetInventoryId` builds the same number); the handler splits it with >> 8 and & 0xFF
    /// Wire: 64 bits.
    pub inventory_id: u64,
}

impl Wire for ItemPlacement {
    const MIN_BITS: usize = 64 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.put(self.inventory_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_inventory_id = r.read_bits(64)? as u64;
        Ok(Self { item_guid: f_item_guid, inventory_id: f_inventory_id })
    }
}

/// Nested structure LootItem.
///
/// Client functions: read `FUN_1400a4920`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootItem {
    /// the drop's id. **It is also the unit id of the loot unit the client creates for it** (unit type 18, FUN_14047f770), so it must come from the server's unit id space. 0 = ignored
    /// Wire: 32 bits.
    pub loot_id: u32,
    /// `Item.CodeEnumLootItemType`: 0 StaticItem, 1 AltTable, 2 Cash, 4 Spell, 5 CurrencyExchange, 6 VirtualItem, 7 AdventureSpell, 8 AccountItem, 9 AccountCurrency. Lua `eLootItemType`
    /// Wire: 32 bits.
    pub r#type: u32,
    /// by `type`: 0 `Item2` row; 2 the currency type (`Money.CodeEnumCurrencyType`, 1 = Credits); 6 `VirtualItem` row; 7 `LootSpell` row; 8 `AccountItem` row. Picks the drop's model too (FUN_1403da850; default creature 0x4468)
    /// Wire: 32 bits.
    pub static_id: u32,
    /// stack size, or the money amount for Cash. Lua `nCount` / the `monCurrency` amount. 0 makes the drop not clickable
    /// Wire: 32 bits.
    pub count: u32,
    /// Lua `bCanLoot`. The vacuum prompt needs it set
    pub can_loot: bool,
    /// not read by the loot manager
    pub unknown_14: bool,
    /// entry+0x50
    pub unknown_18: bool,
    /// entry+0x48: when set the drop never raises the vacuum prompt (FUN_1403a64f0). Name from that use; candidate: needs a roll or a master-loot decision
    pub explicit_only: bool,
    /// entry+0x54 = now + this. Lua `nTimeLeft`
    /// Wire: 32 bits.
    pub time_left_ms: u32,
    /// entry+0x18
    /// Wire: 64 bits.
    pub unknown_28: u64,
    /// entry+0x20
    /// Wire: 32 bits.
    pub unknown_30: u32,
    /// entry+0x24; in 0x08A5 the last argument of the fly-to-looter effect FUN_1403dab40
    /// Wire: 32 bits.
    pub unknown_34: u32,
    /// characters attached to the drop. Consumer not read; candidate: who may receive it (master loot)
    pub eligible: Vec<ItemCharacterIdentity>,
}

impl Wire for LootItem {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 1 + 1 + 1 + 1 + 32 + 64 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.loot_id as u64, 32);
        w.put(self.r#type as u64, 32);
        w.put(self.static_id as u64, 32);
        w.put(self.count as u64, 32);
        w.write_bool(self.can_loot);
        w.write_bool(self.unknown_14);
        w.write_bool(self.unknown_18);
        w.write_bool(self.explicit_only);
        w.put(self.time_left_ms as u64, 32);
        w.put(self.unknown_28 as u64, 64);
        w.put(self.unknown_30 as u64, 32);
        w.put(self.unknown_34 as u64, 32);
        let n_eligible_count = self.eligible.len();
        w.write_count(n_eligible_count, 32, "LootItem.eligible_count")?;
        for e in self.eligible.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_loot_id = r.read_bits(32)? as u32;
        let f_type = r.read_bits(32)? as u32;
        let f_static_id = r.read_bits(32)? as u32;
        let f_count = r.read_bits(32)? as u32;
        let f_can_loot = r.read_bool()?;
        let f_unknown_14 = r.read_bool()?;
        let f_unknown_18 = r.read_bool()?;
        let f_explicit_only = r.read_bool()?;
        let f_time_left_ms = r.read_bits(32)? as u32;
        let f_unknown_28 = r.read_bits(64)? as u64;
        let f_unknown_30 = r.read_bits(32)? as u32;
        let f_unknown_34 = r.read_bits(32)? as u32;
        let n_eligible_count = r.read_count(32, <ItemCharacterIdentity as Wire>::MIN_BITS, "LootItem.eligible_count")?;
        let mut f_eligible = Vec::with_capacity(n_eligible_count);
        for _ in 0..n_eligible_count { f_eligible.push(ItemCharacterIdentity::decode(r)?); }
        Ok(Self { loot_id: f_loot_id, r#type: f_type, static_id: f_static_id, count: f_count, can_loot: f_can_loot, unknown_14: f_unknown_14, unknown_18: f_unknown_18, explicit_only: f_explicit_only, time_left_ms: f_time_left_ms, unknown_28: f_unknown_28, unknown_30: f_unknown_30, unknown_34: f_unknown_34, eligible: f_eligible })
    }
}

/// Nested structure ChatChannelId.
///
/// Client functions: read `FUN_1400852f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelId {
    /// `ChatChannel.tbl` id: 2 System, 4 Say, 5 Yell, 6 Whisper, 7 Party, 8 Emote, 9 Zone, 15 Guild, 18 Custom, 34 AccountWhisper, ...
    /// Wire: 14 bits.
    pub r#type: u16,
    /// instance of the channel: 0 for the static channels; the server's id for joined channels (zone, custom) and for guild-type channels
    /// Wire: 64 bits.
    pub id: u64,
}

impl Wire for ChatChannelId {
    const MIN_BITS: usize = 14 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.r#type as u64, 14, "ChatChannelId.type")?;
        w.put(self.id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_type = r.read_bits(14)? as u16;
        let f_id = r.read_bits(64)? as u64;
        Ok(Self { r#type: f_type, id: f_id })
    }
}

/// Nested structure ChatCharacterIdentity.
///
/// Client functions: read `FUN_1400852f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatCharacterIdentity {
    /// candidate: realm id of the character
    /// Wire: 14 bits.
    pub realm_id: u16,
    /// candidate: character id
    /// Wire: 64 bits.
    pub character_id: u64,
}

impl Wire for ChatCharacterIdentity {
    const MIN_BITS: usize = 14 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.realm_id as u64, 14, "ChatCharacterIdentity.realm_id")?;
        w.put(self.character_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_realm_id = r.read_bits(14)? as u16;
        let f_character_id = r.read_bits(64)? as u64;
        Ok(Self { realm_id: f_realm_id, character_id: f_character_id })
    }
}

/// Nested structure ChatText.
///
/// Client functions: read `FUN_140086410`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatText {
    /// the line
    pub text: WString,
    /// links and style ranges over the text
    pub formats: Vec<ChatFormat>,
    /// Lua `bCrossFaction`: ChatLog marks the line as coming from the other faction
    pub cross_faction: bool,
    /// not read by the 0x01C8 handler (the field the sender's ChatTextOut carries)
    /// Wire: 16 bits.
    pub message_id: u16,
}

impl Wire for ChatText {
    const MIN_BITS: usize = 8 + 5 + 1 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.text, "ChatText.text")?;
        let n_format_count = self.formats.len();
        w.write_count(n_format_count, 5, "ChatText.format_count")?;
        for e in self.formats.iter() {
            (*e).encode(w)?;
        }
        w.write_bool(self.cross_faction);
        w.put(self.message_id as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_text = r.read_wstring("ChatText.text")?;
        let n_format_count = r.read_count(5, <ChatFormat as Wire>::MIN_BITS, "ChatText.format_count")?;
        let mut f_formats = Vec::with_capacity(n_format_count);
        for _ in 0..n_format_count { f_formats.push(ChatFormat::decode(r)?); }
        let f_cross_faction = r.read_bool()?;
        let f_message_id = r.read_bits(16)? as u16;
        Ok(Self { text: f_text, formats: f_formats, cross_faction: f_cross_faction, message_id: f_message_id })
    }
}

/// Nested structure ChatTextOut.
///
/// Client functions: write `FUN_140085e30`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatTextOut {
    /// the line
    pub text: WString,
    /// links and style ranges over the text
    pub formats: Vec<ChatFormat>,
    /// the client's handle for this outgoing line: its slot in the pending table (mgr+0xf8), 1 or higher. 0x01C2, 0x01D3 and 0x01D9 name it; the slot is reused after the reply or after 30 s
    /// Wire: 16 bits.
    pub message_id: u16,
}

impl Wire for ChatTextOut {
    const MIN_BITS: usize = 8 + 5 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.text, "ChatTextOut.text")?;
        let n_format_count = self.formats.len();
        w.write_count(n_format_count, 5, "ChatTextOut.format_count")?;
        for e in self.formats.iter() {
            (*e).encode(w)?;
        }
        w.put(self.message_id as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_text = r.read_wstring("ChatTextOut.text")?;
        let n_format_count = r.read_count(5, <ChatFormat as Wire>::MIN_BITS, "ChatTextOut.format_count")?;
        let mut f_formats = Vec::with_capacity(n_format_count);
        for _ in 0..n_format_count { f_formats.push(ChatFormat::decode(r)?); }
        let f_message_id = r.read_bits(16)? as u16;
        Ok(Self { text: f_text, formats: f_formats, message_id: f_message_id })
    }
}

/// Nested structure ChatFormat.
///
/// Client functions: read `FUN_140085ca0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatFormat {
    /// index of the first character
    /// Wire: 16 bits.
    pub start: u16,
    /// index after the last character (the profanity pass writes start + length)
    /// Wire: 16 bits.
    pub end: u16,
    /// chosen by `type`
    pub body: ChatFormatBody,
}

impl Wire for ChatFormat {
    const MIN_BITS: usize = 4 + 16 + 16 + ChatFormatBody::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.body.tag() as u64, 4);
        w.put(self.start as u64, 16);
        w.put(self.end as u64, 16);
        self.body.encode_body(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let t_type = r.read_bits(4)?;
        let f_start = r.read_bits(16)? as u16;
        let f_end = r.read_bits(16)? as u16;
        let f_body = ChatFormatBody::decode_body(t_type, r, "ChatFormat.body")?;
        Ok(Self { start: f_start, end: f_end, body: f_body })
    }
}

/// Nested structure ChatFormatFlag.
///
/// Client functions: read `FUN_1400853f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatFormatFlag {
    /// one bit; consumer not traced (the range itself is what marks role-play text)
    pub value: bool,
}

impl Wire for ChatFormatFlag {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.value);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value = r.read_bool()?;
        Ok(Self { value: f_value })
    }
}

/// Nested structure ChatFormatU32.
///
/// Client functions: read `FUN_14007ab50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatFormatU32 {
    /// type 1: not interpreted by the segment builder; type 7: written by the client itself; type 11: key of the item store
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for ChatFormatU32 {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { value: f_value })
    }
}

/// Nested structure ChatFormatItemId.
///
/// Client functions: read `FUN_140080d30`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatFormatItemId {
    /// item row id (FUN_1400b5df0); Lua `uItem` is the generic item of that id
    /// Wire: 18 bits.
    pub item_id: u32,
}

impl Wire for ChatFormatItemId {
    const MIN_BITS: usize = 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.item_id as u64, 18, "ChatFormatItemId.item_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_id = r.read_bits(18)? as u32;
        Ok(Self { item_id: f_item_id })
    }
}

/// Nested structure ChatFormatQuestId.
///
/// Client functions: read `FUN_14007c3a0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatFormatQuestId {
    /// quest id (FUN_1405a8a40); Lua `uQuest`
    /// Wire: 15 bits.
    pub quest_id: u16,
}

impl Wire for ChatFormatQuestId {
    const MIN_BITS: usize = 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "ChatFormatQuestId.quest_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        Ok(Self { quest_id: f_quest_id })
    }
}

/// Nested structure ChatFormatArticleId.
///
/// Client functions: read `FUN_14007a530`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatFormatArticleId {
    /// galactic archive article id; Lua `uArchiveArticle` (FUN_14040b420)
    /// Wire: 14 bits.
    pub article_id: u16,
}

impl Wire for ChatFormatArticleId {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.article_id as u64, 14, "ChatFormatArticleId.article_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_article_id = r.read_bits(14)? as u16;
        Ok(Self { article_id: f_article_id })
    }
}

/// Nested structure ChatFormatItemGuid.
///
/// Client functions: read `FUN_1400806f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatFormatItemGuid {
    /// guid of an item the client holds (looked up in world+0xa0 by FUN_1403acbb0)
    /// Wire: 64 bits.
    pub item_guid: u64,
}

impl Wire for ChatFormatItemGuid {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        Ok(Self { item_guid: f_item_guid })
    }
}

/// Nested structure ChatFormatNavPoint.
///
/// Client functions: read `FUN_140085a60`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatFormatNavPoint {
    /// Lua `nMapZoneId`; the zone name is looked up with FUN_140448420
    /// Wire: 14 bits.
    pub map_zone_id: u16,
    /// first component of `tPosition`
    pub x: f32,
    /// second component of `tPosition` (the builder leaves the third 0)
    pub z: f32,
}

impl Wire for ChatFormatNavPoint {
    const MIN_BITS: usize = 14 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.map_zone_id as u64, 14, "ChatFormatNavPoint.map_zone_id")?;
        w.write_f32(self.x);
        w.write_f32(self.z);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_map_zone_id = r.read_bits(14)? as u16;
        let f_x = r.read_f32()?;
        let f_z = r.read_f32()?;
        Ok(Self { map_zone_id: f_map_zone_id, x: f_x, z: f_z })
    }
}

/// Nested structure ChatFormatItem.
///
/// Client functions: read `FUN_140085790`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatFormatItem {
    /// the item's guid; 0x01C2 matches it against type 9 records
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// item row id (FUN_1400b5df0 on DAT_140c658f0)
    /// Wire: 18 bits.
    pub item_id: u32,
    /// Wire: 64 bits.
    pub unknown_10: u64,
    /// low 56 bits and a top byte are used separately
    /// Wire: 64 bits.
    pub unknown_18: u64,
    /// packed 3-bit groups
    /// Wire: 32 bits.
    pub unknown_20: u32,
    /// packed 10-bit groups
    /// Wire: 64 bits.
    pub unknown_28: u64,
    /// Wire: 32 bits.
    pub unknown_30: u32,
    /// passed to FUN_140445320
    /// Wire: 32 bits.
    pub unknown_34: u32,
    /// Wire: 8 bits.
    pub unknown_38: u8,
    /// Wire: 18 bits.
    pub unknown_3c: u32,
    pub values_48: Vec<u32>,
    pub values_58: Vec<u32>,
}

impl Wire for ChatFormatItem {
    const MIN_BITS: usize = 64 + 18 + 64 + 64 + 32 + 64 + 32 + 32 + 8 + 18 + 3 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.write_uint(self.item_id as u64, 18, "ChatFormatItem.item_id")?;
        w.put(self.unknown_10 as u64, 64);
        w.put(self.unknown_18 as u64, 64);
        w.put(self.unknown_20 as u64, 32);
        w.put(self.unknown_28 as u64, 64);
        w.put(self.unknown_30 as u64, 32);
        w.put(self.unknown_34 as u64, 32);
        w.put(self.unknown_38 as u64, 8);
        w.write_uint(self.unknown_3c as u64, 18, "ChatFormatItem.unknown_3c")?;
        let n_count_40 = self.values_48.len();
        w.write_count(n_count_40, 3, "ChatFormatItem.count_40")?;
        for e in self.values_48.iter() {
            w.put(*e as u64, 32);
        }
        let n_count_50 = self.values_58.len();
        w.write_count(n_count_50, 4, "ChatFormatItem.count_50")?;
        for e in self.values_58.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_item_id = r.read_bits(18)? as u32;
        let f_unknown_10 = r.read_bits(64)? as u64;
        let f_unknown_18 = r.read_bits(64)? as u64;
        let f_unknown_20 = r.read_bits(32)? as u32;
        let f_unknown_28 = r.read_bits(64)? as u64;
        let f_unknown_30 = r.read_bits(32)? as u32;
        let f_unknown_34 = r.read_bits(32)? as u32;
        let f_unknown_38 = r.read_bits(8)? as u8;
        let f_unknown_3c = r.read_bits(18)? as u32;
        let n_count_40 = r.read_count(3, 32, "ChatFormatItem.count_40")?;
        let mut f_values_48 = Vec::with_capacity(n_count_40);
        for _ in 0..n_count_40 { f_values_48.push(r.read_bits(32)? as u32); }
        let n_count_50 = r.read_count(4, 32, "ChatFormatItem.count_50")?;
        let mut f_values_58 = Vec::with_capacity(n_count_50);
        for _ in 0..n_count_50 { f_values_58.push(r.read_bits(32)? as u32); }
        Ok(Self { item_guid: f_item_guid, item_id: f_item_id, unknown_10: f_unknown_10, unknown_18: f_unknown_18, unknown_20: f_unknown_20, unknown_28: f_unknown_28, unknown_30: f_unknown_30, unknown_34: f_unknown_34, unknown_38: f_unknown_38, unknown_3c: f_unknown_3c, values_48: f_values_48, values_58: f_values_58 })
    }
}

/// Nested structure LocalizedMessage.
///
/// Client functions: read `FUN_140080f80`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocalizedMessage {
    /// `LocalizedText` id of the string (0x075A puts a `StoryPanel.tbl` id here instead). With 0 and at least two arguments the text is chosen by FUN_140612e30 for the second argument's creature or unit (its arguments were not recovered)
    /// Wire: 32 bits.
    pub text_id: u32,
    /// `RandomTextLine.tbl` id (row = text id + `randomTextLineSetId`): used by 0x0753 / 0x075C to pick the voice-over variant for the player's race and gender when `text_id` has no sound; 0 for none
    /// Wire: 32 bits.
    pub text_line_id: u32,
    /// the arguments
    pub args: Vec<LocalizedArg>,
}

impl Wire for LocalizedMessage {
    const MIN_BITS: usize = 32 + 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.text_id as u64, 32);
        w.put(self.text_line_id as u64, 32);
        let n_arg_count = self.args.len();
        w.write_count(n_arg_count, 8, "LocalizedMessage.arg_count")?;
        for e in self.args.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_text_id = r.read_bits(32)? as u32;
        let f_text_line_id = r.read_bits(32)? as u32;
        let n_arg_count = r.read_count(8, <LocalizedArg as Wire>::MIN_BITS, "LocalizedMessage.arg_count")?;
        let mut f_args = Vec::with_capacity(n_arg_count);
        for _ in 0..n_arg_count { f_args.push(LocalizedArg::decode(r)?); }
        Ok(Self { text_id: f_text_id, text_line_id: f_text_line_id, args: f_args })
    }
}

/// Nested structure LocalizedArg.
///
/// Client functions: read `FUN_140080ee0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocalizedArg {
    /// chosen by `type`
    pub body: LocalizedArgBody,
    /// passed to the argument object's vtable slot +0x68; meaning not traced (candidate: a count for plural forms)
    /// Wire: 32 bits.
    pub unknown_38: u32,
    /// the placeholder name this argument fills; may be empty
    pub name: AsciiString,
}

impl Wire for LocalizedArg {
    const MIN_BITS: usize = 3 + LocalizedArgBody::MIN_BITS + 32 + <AsciiString as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.body.tag() as u64, 3);
        self.body.encode_body(w)?;
        w.put(self.unknown_38 as u64, 32);
        self.name.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let t_type = r.read_bits(3)?;
        let f_body = LocalizedArgBody::decode_body(t_type, r, "LocalizedArg.body")?;
        let f_unknown_38 = r.read_bits(32)? as u32;
        let f_name = AsciiString::decode(r)?;
        Ok(Self { body: f_body, unknown_38: f_unknown_38, name: f_name })
    }
}

/// Nested structure LocalizedArgCreature.
///
/// Client functions: read `FUN_140080d30`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocalizedArgCreature {
    /// creature row id; gives name and gender forms
    /// Wire: 18 bits.
    pub creature_id: u32,
}

impl Wire for LocalizedArgCreature {
    const MIN_BITS: usize = 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.creature_id as u64, 18, "LocalizedArgCreature.creature_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_creature_id = r.read_bits(18)? as u32;
        Ok(Self { creature_id: f_creature_id })
    }
}

/// Nested structure LocalizedArgString.
///
/// Client functions: read `FUN_140080d20`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocalizedArgString {
    /// inserted as it is
    pub text: WString,
}

impl Wire for LocalizedArgString {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.text, "LocalizedArgString.text")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_text = r.read_wstring("LocalizedArgString.text")?;
        Ok(Self { text: f_text })
    }
}

/// Nested structure LocalizedArgTextId.
///
/// Client functions: read `FUN_140080d50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocalizedArgTextId {
    /// `LocalizedText` id, set as the argument's `name`
    /// Wire: 21 bits.
    pub text_id: u32,
}

impl Wire for LocalizedArgTextId {
    const MIN_BITS: usize = 21;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.text_id as u64, 21, "LocalizedArgTextId.text_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_text_id = r.read_bits(21)? as u32;
        Ok(Self { text_id: f_text_id })
    }
}

/// Nested structure LocalizedArgCharacter.
///
/// Client functions: read `FUN_140080d70`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocalizedArgCharacter {
    /// the character's unit id; equal to the local player's sets the `player` flag, and a known unit supplies `fulltitle`
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// `name`
    pub name: WString,
    /// `level`
    /// Wire: 32 bits.
    pub level: u32,
    /// passed to the gender setter FUN_1400b6a10
    /// Wire: 2 bits.
    pub gender: u8,
    /// race id (`race`, FUN_14022d500)
    /// Wire: 5 bits.
    pub race: u8,
    /// class id (`class`, FUN_1401f31e0)
    /// Wire: 5 bits.
    pub class: u8,
    /// faction id (`faction`; 166 and 167 select `domHuman` / `exiHuman`)
    /// Wire: 14 bits.
    pub faction: u16,
    /// `path` (`nopath` when out of range)
    /// Wire: 3 bits.
    pub path: u8,
    /// character title id (`title`, FUN_1403ca5f0)
    /// Wire: 14 bits.
    pub title_id: u16,
}

impl Wire for LocalizedArgCharacter {
    const MIN_BITS: usize = 32 + 8 + 32 + 2 + 5 + 5 + 14 + 3 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_wstring(&self.name, "LocalizedArgCharacter.name")?;
        w.put(self.level as u64, 32);
        w.write_uint(self.gender as u64, 2, "LocalizedArgCharacter.gender")?;
        w.write_uint(self.race as u64, 5, "LocalizedArgCharacter.race")?;
        w.write_uint(self.class as u64, 5, "LocalizedArgCharacter.class")?;
        w.write_uint(self.faction as u64, 14, "LocalizedArgCharacter.faction")?;
        w.write_uint(self.path as u64, 3, "LocalizedArgCharacter.path")?;
        w.write_uint(self.title_id as u64, 14, "LocalizedArgCharacter.title_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_name = r.read_wstring("LocalizedArgCharacter.name")?;
        let f_level = r.read_bits(32)? as u32;
        let f_gender = r.read_bits(2)? as u8;
        let f_race = r.read_bits(5)? as u8;
        let f_class = r.read_bits(5)? as u8;
        let f_faction = r.read_bits(14)? as u16;
        let f_path = r.read_bits(3)? as u8;
        let f_title_id = r.read_bits(14)? as u16;
        Ok(Self { unit_id: f_unit_id, name: f_name, level: f_level, gender: f_gender, race: f_race, class: f_class, faction: f_faction, path: f_path, title_id: f_title_id })
    }
}

/// Nested structure LocalizedArgUnit.
///
/// Client functions: read `FUN_140080e80`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocalizedArgUnit {
    /// the unit; known to the client: the argument is that unit (FUN_1404db7e0)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// used as a type 0 argument when the unit is not known
    /// Wire: 18 bits.
    pub creature_id: u32,
}

impl Wire for LocalizedArgUnit {
    const MIN_BITS: usize = 32 + 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.creature_id as u64, 18, "LocalizedArgUnit.creature_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_creature_id = r.read_bits(18)? as u32;
        Ok(Self { unit_id: f_unit_id, creature_id: f_creature_id })
    }
}

/// Nested structure LocalizedArgPlayer.
///
/// Client functions: read `FUN_14007ab50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocalizedArgPlayer {
    /// read and ignored: the argument is always the local player (world+0x78)
    /// Wire: 32 bits.
    pub unused: u32,
}

impl Wire for LocalizedArgPlayer {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unused as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unused = r.read_bits(32)? as u32;
        Ok(Self { unused: f_unused })
    }
}

/// Nested structure AsciiString.
///
/// Client functions: read `FUN_140336980`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AsciiString {
    /// length and bytes
    pub body: AsciiStringBody,
}

impl Wire for AsciiString {
    const MIN_BITS: usize = 1 + AsciiStringBody::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.body.tag() as u64, 1);
        self.body.encode_body(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let t_long_form = r.read_bits(1)?;
        let f_body = AsciiStringBody::decode_body(t_long_form, r, "AsciiString.body")?;
        Ok(Self { body: f_body })
    }
}

/// Nested structure AsciiStringShort.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AsciiStringShort {
    /// the characters
    pub chars: Vec<u8>,
}

impl Wire for AsciiStringShort {
    const MIN_BITS: usize = 7;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_length = self.chars.len();
        w.write_count(n_length, 7, "AsciiStringShort.length")?;
        w.write_bytes(&self.chars);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_length = r.read_count(7, 8, "AsciiStringShort.length")?;
        let f_chars = r.read_bytes(n_length)?;
        Ok(Self { chars: f_chars })
    }
}

/// Nested structure AsciiStringLong.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AsciiStringLong {
    /// the characters
    pub chars: Vec<u8>,
}

impl Wire for AsciiStringLong {
    const MIN_BITS: usize = 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_length = self.chars.len();
        w.write_count(n_length, 15, "AsciiStringLong.length")?;
        w.write_bytes(&self.chars);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_length = r.read_count(15, 8, "AsciiStringLong.length")?;
        let f_chars = r.read_bytes(n_length)?;
        Ok(Self { chars: f_chars })
    }
}

/// Nested structure RegisterUnitKind20.
///
/// 0x0262 kind 20 body: Player candidate (reader FUN_1400962d0).
///
/// Client functions: read `FUN_1400962d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitKind20 {
    /// Wire: 64 bits.
    pub character_key_08: u64,
    /// Wire: 14 bits.
    pub unknown_10: u16,
    pub name_18: WString,
    /// Wire: 5 bits.
    pub race: u8,
    /// Wire: 5 bits.
    pub class: u8,
    /// Wire: 2 bits.
    pub sex: u8,
    /// Wire: 64 bits.
    pub unknown_30: u64,
    pub words_40: Vec<u32>,
    pub string_48: WString,
    /// Wire: 4 bits.
    pub unknown_50: u8,
    pub words_58: Vec<u64>,
    pub words_68: Vec<u32>,
    /// Wire: 3 bits.
    pub unknown_70: u8,
    /// Wire: 8 bits.
    pub unknown_74: u8,
    /// Wire: 14 bits.
    pub unknown_78: u16,
}

impl Wire for RegisterUnitKind20 {
    const MIN_BITS: usize = 64 + 14 + 8 + 5 + 5 + 2 + 64 + 8 + 8 + 4 + 5 + 6 + 3 + 8 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.character_key_08 as u64, 64);
        w.write_uint(self.unknown_10 as u64, 14, "RegisterUnitKind20.unknown_10")?;
        w.write_wstring(&self.name_18, "RegisterUnitKind20.name_18")?;
        w.write_uint(self.race as u64, 5, "RegisterUnitKind20.race")?;
        w.write_uint(self.class as u64, 5, "RegisterUnitKind20.class")?;
        w.write_uint(self.sex as u64, 2, "RegisterUnitKind20.sex")?;
        w.put(self.unknown_30 as u64, 64);
        let n_count_38 = self.words_40.len();
        w.write_count(n_count_38, 8, "RegisterUnitKind20.count_38")?;
        for e in self.words_40.iter() {
            w.put(*e as u64, 32);
        }
        w.write_wstring(&self.string_48, "RegisterUnitKind20.string_48")?;
        w.write_uint(self.unknown_50 as u64, 4, "RegisterUnitKind20.unknown_50")?;
        let n_count_54 = self.words_58.len();
        w.write_count(n_count_54, 5, "RegisterUnitKind20.count_54")?;
        for e in self.words_58.iter() {
            w.put(*e as u64, 64);
        }
        let n_count_60 = self.words_68.len();
        w.write_count(n_count_60, 6, "RegisterUnitKind20.count_60")?;
        for e in self.words_68.iter() {
            w.put(*e as u64, 32);
        }
        w.write_uint(self.unknown_70 as u64, 3, "RegisterUnitKind20.unknown_70")?;
        w.put(self.unknown_74 as u64, 8);
        w.write_uint(self.unknown_78 as u64, 14, "RegisterUnitKind20.unknown_78")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_key_08 = r.read_bits(64)? as u64;
        let f_unknown_10 = r.read_bits(14)? as u16;
        let f_name_18 = r.read_wstring("RegisterUnitKind20.name_18")?;
        let f_race = r.read_bits(5)? as u8;
        let f_class = r.read_bits(5)? as u8;
        let f_sex = r.read_bits(2)? as u8;
        let f_unknown_30 = r.read_bits(64)? as u64;
        let n_count_38 = r.read_count(8, 32, "RegisterUnitKind20.count_38")?;
        let mut f_words_40 = Vec::with_capacity(n_count_38);
        for _ in 0..n_count_38 { f_words_40.push(r.read_bits(32)? as u32); }
        let f_string_48 = r.read_wstring("RegisterUnitKind20.string_48")?;
        let f_unknown_50 = r.read_bits(4)? as u8;
        let n_count_54 = r.read_count(5, 64, "RegisterUnitKind20.count_54")?;
        let mut f_words_58 = Vec::with_capacity(n_count_54);
        for _ in 0..n_count_54 { f_words_58.push(r.read_bits(64)? as u64); }
        let n_count_60 = r.read_count(6, 32, "RegisterUnitKind20.count_60")?;
        let mut f_words_68 = Vec::with_capacity(n_count_60);
        for _ in 0..n_count_60 { f_words_68.push(r.read_bits(32)? as u32); }
        let f_unknown_70 = r.read_bits(3)? as u8;
        let f_unknown_74 = r.read_bits(8)? as u8;
        let f_unknown_78 = r.read_bits(14)? as u16;
        Ok(Self { character_key_08: f_character_key_08, unknown_10: f_unknown_10, name_18: f_name_18, race: f_race, class: f_class, sex: f_sex, unknown_30: f_unknown_30, words_40: f_words_40, string_48: f_string_48, unknown_50: f_unknown_50, words_58: f_words_58, words_68: f_words_68, unknown_70: f_unknown_70, unknown_74: f_unknown_74, unknown_78: f_unknown_78 })
    }
}

/// Nested structure RegisterUnitCreature.
///
/// 0x0262 body of kinds 0 NonPlayer, 8 Collectible, 10 Simple, 11 Platform, 13 Turret, 32 SimpleCollidable (reader FUN_140095fb0; kind names from Lua Unit:GetType FUN_140649e20). Read from the client's reader, read-only Ghidra 2026-11-16.
///
/// Client functions: read `FUN_140095fb0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitCreature {
    /// Creature2 id: setup (FUN_140456960) looks it up in the creature cache (FUN_1404835c0) built from the Creature2 row getter FUN_1401f6d60; unresolvable nonzero ids fail setup for every kind but 10
    /// Wire: 18 bits.
    pub creature_record_id: u32,
    /// signed byte (FUN_14006bec0), sign-extended into unit+0x35f8; -1 = no indexed quest objective
    /// Wire: 8 bits (signed).
    pub quest_objective_index: i8,
}

impl Wire for RegisterUnitCreature {
    const MIN_BITS: usize = 18 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.creature_record_id as u64, 18, "RegisterUnitCreature.creature_record_id")?;
        w.write_int(self.quest_objective_index as i64, 8, "RegisterUnitCreature.quest_objective_index")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_creature_record_id = r.read_bits(18)? as u32;
        let f_quest_objective_index = r.read_int(8)? as i8;
        Ok(Self { creature_record_id: f_creature_record_id, quest_objective_index: f_quest_objective_index })
    }
}

/// Nested structure RegisterUnitPinataLoot.
///
/// 0x0262 kind 18 (FUN_140096540), spec RegisterWorldUnit.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitPinataLoot {
    /// Wire: 18 bits.
    pub creature_record_id: u32,
    /// Wire: 32 bits.
    pub static_id: u32,
    /// Wire: 32 bits.
    pub count: u32,
    /// Wire: 4 bits.
    pub loot_item_type: u8,
}

impl Wire for RegisterUnitPinataLoot {
    const MIN_BITS: usize = 18 + 32 + 32 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.creature_record_id as u64, 18, "RegisterUnitPinataLoot.creature_record_id")?;
        w.put(self.static_id as u64, 32);
        w.put(self.count as u64, 32);
        w.write_uint(self.loot_item_type as u64, 4, "RegisterUnitPinataLoot.loot_item_type")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_creature_record_id = r.read_bits(18)? as u32;
        let f_static_id = r.read_bits(32)? as u32;
        let f_count = r.read_bits(32)? as u32;
        let f_loot_item_type = r.read_bits(4)? as u8;
        Ok(Self { creature_record_id: f_creature_record_id, static_id: f_static_id, count: f_count, loot_item_type: f_loot_item_type })
    }
}

/// Nested structure RegisterUnitRecordOnly.
///
/// 0x0262 body of kinds 1 Chest, 2 Destructible, 4, 5 Harvest, 6 Corpse, 12 Mailbox, 16 Residence, 19 BindPoint, 30 DestructibleDoor, 33 HousingMannequin (reader FUN_140080d30: 18 bits; 4 is 'Door'). Read from the client's reader, read-only Ghidra 2026-11-16 (not in the spec's field tables).
///
/// Client functions: read `FUN_140080d30`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitRecordOnly {
    /// Creature2 id (as RegisterUnitCreature)
    /// Wire: 18 bits.
    pub creature_record_id: u32,
}

impl Wire for RegisterUnitRecordOnly {
    const MIN_BITS: usize = 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.creature_record_id as u64, 18, "RegisterUnitRecordOnly.creature_record_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_creature_record_id = r.read_bits(18)? as u32;
        Ok(Self { creature_record_id: f_creature_record_id })
    }
}

/// Nested structure VehiclePassenger.
///
/// One seat of a vehicle or mount: the 12-byte entry of the vector at unit+0x190 (reader FUN_1400966e0; the kind-7 body of 0x0262 and 0x086F carry it). Read from the client's reader, read-only Ghidra 2026-11-16; not in the spec.
///
/// Client functions: read `FUN_1400966e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VehiclePassenger {
    /// 0 pilot, 1 passenger, 2 gunner (3 = not seated, written by the client itself). A mount's rider is {0, 0}: only that gives the attach point 0x42 (FUN_14047bc60)
    /// Wire: 2 bits.
    pub seat_type: u8,
    /// Wire: 3 bits.
    pub seat_index: u8,
    /// the rider
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for VehiclePassenger {
    const MIN_BITS: usize = 2 + 3 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.seat_type as u64, 2, "VehiclePassenger.seat_type")?;
        w.write_uint(self.seat_index as u64, 3, "VehiclePassenger.seat_index")?;
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_seat_type = r.read_bits(2)? as u8;
        let f_seat_index = r.read_bits(3)? as u8;
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { seat_type: f_seat_type, seat_index: f_seat_index, unit_id: f_unit_id })
    }
}

/// Nested structure RegisterUnitVehicle.
///
/// 0x0262 body of kinds 3 Vehicle and 9 Taxi (reader FUN_140096750, setup branches 0x14045725a / 0x140457414). not in the spec's field tables.
///
/// Client functions: read `FUN_140096750`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitVehicle {
    /// Creature2 id (CreationTypeEnum 9 for a taxi, 3 for a vehicle)
    /// Wire: 18 bits.
    pub creature_record_id: u32,
    /// UnitVehicle row -> vehicle+0xb8 (seats, takeoff / landing sounds)
    /// Wire: 14 bits.
    pub unit_vehicle_id: u16,
    /// appended to the seat list; a rider already known gets its link (unit+0xc0/c4/c8) and FUN_14039e4d0 (a taxi's takeoff sound), without a Lua event
    pub passengers: Vec<VehiclePassenger>,
}

impl Wire for RegisterUnitVehicle {
    const MIN_BITS: usize = 18 + 14 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.creature_record_id as u64, 18, "RegisterUnitVehicle.creature_record_id")?;
        w.write_uint(self.unit_vehicle_id as u64, 14, "RegisterUnitVehicle.unit_vehicle_id")?;
        let n_passenger_count = self.passengers.len();
        w.write_count(n_passenger_count, 3, "RegisterUnitVehicle.passenger_count")?;
        for e in self.passengers.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_creature_record_id = r.read_bits(18)? as u32;
        let f_unit_vehicle_id = r.read_bits(14)? as u16;
        let n_passenger_count = r.read_count(3, <VehiclePassenger as Wire>::MIN_BITS, "RegisterUnitVehicle.passenger_count")?;
        let mut f_passengers = Vec::with_capacity(n_passenger_count);
        for _ in 0..n_passenger_count { f_passengers.push(VehiclePassenger::decode(r)?); }
        Ok(Self { creature_record_id: f_creature_record_id, unit_vehicle_id: f_unit_vehicle_id, passengers: f_passengers })
    }
}

/// Nested structure RegisterUnitMount.
///
/// 0x0262 body of kind 7 Mount (reader FUN_140096850, setup branch 0x14045732d). Read from the client's reader, read-only Ghidra 2026-11-16; not in the spec's field tables.
///
/// Client functions: read `FUN_140096850`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitMount {
    /// Creature2 id; must resolve (setup fails otherwise) and its CreationTypeEnum must be 7 for the mount speed path (FUN_1405b45e0)
    /// Wire: 18 bits.
    pub creature_record_id: u32,
    /// UnitVehicle row (FUN_140248240) -> unit+0xb8: the summon's SummonMount dataBits01
    /// Wire: 14 bits.
    pub unit_vehicle_id: u16,
    /// -> unit+0x2b0: the rider (disposition and nameplate resolve the owning player through it)
    /// Wire: 32 bits.
    pub owner_unit_id: u32,
    /// appended to unit+0x190; a rider already known gets its link (unit+0xc0/c4/c8) set, without a Lua event
    pub passengers: Vec<VehiclePassenger>,
}

impl Wire for RegisterUnitMount {
    const MIN_BITS: usize = 18 + 14 + 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.creature_record_id as u64, 18, "RegisterUnitMount.creature_record_id")?;
        w.write_uint(self.unit_vehicle_id as u64, 14, "RegisterUnitMount.unit_vehicle_id")?;
        w.put(self.owner_unit_id as u64, 32);
        let n_passenger_count = self.passengers.len();
        w.write_count(n_passenger_count, 3, "RegisterUnitMount.passenger_count")?;
        for e in self.passengers.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_creature_record_id = r.read_bits(18)? as u32;
        let f_unit_vehicle_id = r.read_bits(14)? as u16;
        let f_owner_unit_id = r.read_bits(32)? as u32;
        let n_passenger_count = r.read_count(3, <VehiclePassenger as Wire>::MIN_BITS, "RegisterUnitMount.passenger_count")?;
        let mut f_passengers = Vec::with_capacity(n_passenger_count);
        for _ in 0..n_passenger_count { f_passengers.push(VehiclePassenger::decode(r)?); }
        Ok(Self { creature_record_id: f_creature_record_id, unit_vehicle_id: f_unit_vehicle_id, owner_unit_id: f_owner_unit_id, passengers: f_passengers })
    }
}

/// Nested structure RegisterUnitScanBot.
///
/// 0x0262 body of kind 24 ScanBot, a Scientist's scanbot (reader FUN_140096b50: 18, 32, 15, then the FUN_140336a40 wide string; setup branch 0x140456b2e). Derived read-only Ghidra 2026-12-05 (#241): setup stores the owner at unit+0x2b0 and adds this unit's id to the owner's owned-unit list (FUN_14047c1a0 -> owner+0x2b8); the name is the record's localized text (FUN_1404835c0 on the display manager DAT_140c65918, then FUN_14034bdd0), else the string. ScientistGetScanBotUnit (FUN_1406ef540) resolves the path manager's +0xc0, which 0x0669 sets, to this unit.
///
/// Client functions: read `FUN_140096b50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitScanBot {
    /// Creature2 id of the bot (PathScientistScanBotProfile.creature2Id: 12664 Scanbot, 21220 Ranged, 21221 Stationary) -> packet+0x08
    /// Wire: 18 bits.
    pub creature_record_id: u32,
    /// the Scientist -> unit+0x2b0; the owner's owned-unit list gains this unit (FUN_14047c1a0)
    /// Wire: 32 bits.
    pub owner_unit_id: u32,
    /// PathScientistScanBotProfile id -> packet+0x10 (BEST GUESS of its meaning: the 0x0180 profile; 15 bits as read)
    /// Wire: 15 bits.
    pub profile_id: u16,
    /// the bot's custom name (0x068C ScanBotName); used when the record gives no localized name
    pub name: WString,
}

impl Wire for RegisterUnitScanBot {
    const MIN_BITS: usize = 18 + 32 + 15 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.creature_record_id as u64, 18, "RegisterUnitScanBot.creature_record_id")?;
        w.put(self.owner_unit_id as u64, 32);
        w.write_uint(self.profile_id as u64, 15, "RegisterUnitScanBot.profile_id")?;
        w.write_wstring(&self.name, "RegisterUnitScanBot.name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_creature_record_id = r.read_bits(18)? as u32;
        let f_owner_unit_id = r.read_bits(32)? as u32;
        let f_profile_id = r.read_bits(15)? as u16;
        let f_name = r.read_wstring("RegisterUnitScanBot.name")?;
        Ok(Self { creature_record_id: f_creature_record_id, owner_unit_id: f_owner_unit_id, profile_id: f_profile_id, name: f_name })
    }
}

/// Nested structure RegisterUnitPortal.
///
/// 0x0262 body of kinds 14 InstancePortal and 29 (reader FUN_140095ed0: 18, 32). Read from the client's reader (not in the spec's field tables).
///
/// Client functions: read `FUN_140095ed0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitPortal {
    /// Wire: 18 bits.
    pub creature_record_id: u32,
    /// kind 14: nonzero -> unit+0x1b4 = value + the client clock (DAT_140c636a8); 0 -> unit+0x1b4 = 0. Meaning not derived
    /// Wire: 32 bits.
    pub unknown_4: u32,
}

impl Wire for RegisterUnitPortal {
    const MIN_BITS: usize = 18 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.creature_record_id as u64, 18, "RegisterUnitPortal.creature_record_id")?;
        w.put(self.unknown_4 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_creature_record_id = r.read_bits(18)? as u32;
        let f_unknown_4 = r.read_bits(32)? as u32;
        Ok(Self { creature_record_id: f_creature_record_id, unknown_4: f_unknown_4 })
    }
}

/// Nested structure RegisterUnitEntries88Tag0.
///
/// 0x0262 entries_88 tag 0: read by FUN_14007ab50.
///
/// Client functions: read `FUN_14007ab50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitEntries88Tag0 {
    /// Wire: 32 bits.
    pub value_0: u32,
}

impl Wire for RegisterUnitEntries88Tag0 {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value_0 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value_0 = r.read_bits(32)? as u32;
        Ok(Self { value_0: f_value_0 })
    }
}

/// Nested structure RegisterUnitEntries88Tag1.
///
/// 0x0262 entries_88 tag 1: read by FUN_140080c60 (FUN_14006c1c0, 32 bits): stored raw for stats 1-9, 19, 23-25 by FUN_140458140 (float or integer not derived).
///
/// Client functions: read `FUN_140080c60`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitEntries88Tag1 {
    /// Wire: 32 bits.
    pub value_0: u32,
}

impl Wire for RegisterUnitEntries88Tag1 {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value_0 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value_0 = r.read_bits(32)? as u32;
        Ok(Self { value_0: f_value_0 })
    }
}

/// Nested structure RegisterUnitEntries88Tag2.
///
/// 0x0262 entries_88 tag 2: read by FUN_14007a040.
///
/// Client functions: read `FUN_14007a040`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitEntries88Tag2 {
    /// Wire: 32 bits.
    pub value_0: u32,
    /// Wire: 32 bits.
    pub value_1: u32,
}

impl Wire for RegisterUnitEntries88Tag2 {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value_0 as u64, 32);
        w.put(self.value_1 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value_0 = r.read_bits(32)? as u32;
        let f_value_1 = r.read_bits(32)? as u32;
        Ok(Self { value_0: f_value_0, value_1: f_value_1 })
    }
}

/// Nested structure RegisterUnitEntries88.
///
/// One 0x0262 entries_88 entry.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitEntries88 {
    /// FUN_140458140: 0 health (unit+0x40), 10 level (+0x38), 11 second level (+0x3c), others not named
    /// Wire: 5 bits.
    pub stat: u8,
    pub body: RegisterUnitEntries88Body,
}

impl Wire for RegisterUnitEntries88 {
    const MIN_BITS: usize = 5 + 2 + RegisterUnitEntries88Body::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.stat as u64, 5, "RegisterUnitEntries88.stat")?;
        w.put(self.body.tag() as u64, 2);
        self.body.encode_body(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_stat = r.read_bits(5)? as u8;
        let t_tag = r.read_bits(2)?;
        let f_body = RegisterUnitEntries88Body::decode_body(t_tag, r, "RegisterUnitEntries88.body")?;
        Ok(Self { stat: f_stat, body: f_body })
    }
}

/// Nested structure RegisterUnitEntriesA8.
///
/// One 0x0262 entries_a8 entry (FUN_1400961d0): a unit property override, applied by FUN_140466a90 after the Creature2-derived defaults (FUN_1404584b0).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitEntriesA8 {
    /// UnitProperty2 id; the client rejects ids above 196
    /// Wire: 8 bits.
    pub property: u8,
    /// stored at unit+0x5c0+8*property
    pub base: f32,
    /// stored at unit+0x5c4+8*property
    pub value: f32,
}

impl Wire for RegisterUnitEntriesA8 {
    const MIN_BITS: usize = 8 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.property as u64, 8);
        w.write_f32(self.base);
        w.write_f32(self.value);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_property = r.read_bits(8)? as u8;
        let f_base = r.read_f32()?;
        let f_value = r.read_f32()?;
        Ok(Self { property: f_property, base: f_base, value: f_value })
    }
}

/// Nested structure RegisterUnitEntriesB8.
///
/// One 0x0262 entries_b8 entry.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitEntriesB8 {
    /// Wire: 7 bits.
    pub value_0: u8,
    /// Wire: 15 bits.
    pub value_1: u16,
    /// Wire: 14 bits.
    pub value_2: u16,
    /// Wire: 32 bits.
    pub value_3: u32,
}

impl Wire for RegisterUnitEntriesB8 {
    const MIN_BITS: usize = 7 + 15 + 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.value_0 as u64, 7, "RegisterUnitEntriesB8.value_0")?;
        w.write_uint(self.value_1 as u64, 15, "RegisterUnitEntriesB8.value_1")?;
        w.write_uint(self.value_2 as u64, 14, "RegisterUnitEntriesB8.value_2")?;
        w.put(self.value_3 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value_0 = r.read_bits(7)? as u8;
        let f_value_1 = r.read_bits(15)? as u16;
        let f_value_2 = r.read_bits(14)? as u16;
        let f_value_3 = r.read_bits(32)? as u32;
        Ok(Self { value_0: f_value_0, value_1: f_value_1, value_2: f_value_2, value_3: f_value_3 })
    }
}

/// Nested structure RegisterUnitBit.
///
/// One bit: the body of a 0x0262 variant tag 0 ('Tag 0 reads 1 bit').
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitBit {
    /// Wire: 1 bits.
    pub value: u8,
}

impl Wire for RegisterUnitBit {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.value as u64, 1, "RegisterUnitBit.value")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value = r.read_bits(1)? as u8;
        Ok(Self { value: f_value })
    }
}

/// Nested structure RegisterUnitRecord94890.
///
/// 0x0262 nested record read by FUN_140094890.
///
/// Client functions: read `FUN_140094890`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitRecord94890 {
    /// Wire: 19 bits.
    pub value_0: u32,
    /// Wire: 32 bits.
    pub value_1: u32,
    /// Wire: 32 bits.
    pub value_2: u32,
    /// Wire: 32 bits.
    pub value_3: u32,
    /// tag 0: one bit; tag 1 calls FUN_1400946c0 (not traced: a decode error here); other tags are rejected by the client
    pub body_4: RegisterUnitRecord94890Body,
}

impl Wire for RegisterUnitRecord94890 {
    const MIN_BITS: usize = 19 + 32 + 32 + 32 + 2 + RegisterUnitRecord94890Body::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.value_0 as u64, 19, "RegisterUnitRecord94890.value_0")?;
        w.put(self.value_1 as u64, 32);
        w.put(self.value_2 as u64, 32);
        w.put(self.value_3 as u64, 32);
        w.put(self.body_4.tag() as u64, 2);
        self.body_4.encode_body(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value_0 = r.read_bits(19)? as u32;
        let f_value_1 = r.read_bits(32)? as u32;
        let f_value_2 = r.read_bits(32)? as u32;
        let f_value_3 = r.read_bits(32)? as u32;
        let t_tag_4 = r.read_bits(2)?;
        let f_body_4 = RegisterUnitRecord94890Body::decode_body(t_tag_4, r, "RegisterUnitRecord94890.body_4")?;
        Ok(Self { value_0: f_value_0, value_1: f_value_1, value_2: f_value_2, value_3: f_value_3, body_4: f_body_4 })
    }
}

/// Nested structure RegisterUnitRecord94aa0.
///
/// 0x0262 nested record read by FUN_140094aa0.
///
/// Client functions: read `FUN_140094aa0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitRecord94aa0 {
    /// Wire: 32 bits.
    pub value_0: u32,
    /// Wire: 8 bits.
    pub value_1: u8,
    /// Wire: 8 bits.
    pub value_2: u8,
    /// Wire: 16 bits.
    pub value_3: u16,
    /// Wire: 4 bits.
    pub value_4: u8,
    pub records_5: Vec<RegisterUnitRecord94890>,
}

impl Wire for RegisterUnitRecord94aa0 {
    const MIN_BITS: usize = 32 + 8 + 8 + 16 + 4 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value_0 as u64, 32);
        w.put(self.value_1 as u64, 8);
        w.put(self.value_2 as u64, 8);
        w.put(self.value_3 as u64, 16);
        w.write_uint(self.value_4 as u64, 4, "RegisterUnitRecord94aa0.value_4")?;
        let n_count_5 = self.records_5.len();
        w.write_count(n_count_5, 8, "RegisterUnitRecord94aa0.count_5")?;
        for e in self.records_5.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value_0 = r.read_bits(32)? as u32;
        let f_value_1 = r.read_bits(8)? as u8;
        let f_value_2 = r.read_bits(8)? as u8;
        let f_value_3 = r.read_bits(16)? as u16;
        let f_value_4 = r.read_bits(4)? as u8;
        let n_count_5 = r.read_count(8, <RegisterUnitRecord94890 as Wire>::MIN_BITS, "RegisterUnitRecord94aa0.count_5")?;
        let mut f_records_5 = Vec::with_capacity(n_count_5);
        for _ in 0..n_count_5 { f_records_5.push(RegisterUnitRecord94890::decode(r)?); }
        Ok(Self { value_0: f_value_0, value_1: f_value_1, value_2: f_value_2, value_3: f_value_3, value_4: f_value_4, records_5: f_records_5 })
    }
}

/// Nested structure RegisterUnitRecord94970.
///
/// 0x0262 nested record read by FUN_140094970.
///
/// Client functions: read `FUN_140094970`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitRecord94970 {
    /// Wire: 32 bits.
    pub value_0: u32,
    /// Wire: 8 bits.
    pub value_1: u8,
    /// a vector of three 32-bit values (FUN_1400a8a30)
    pub value_2: [u32; 3],
    /// Wire: 32 bits.
    pub value_3: u32,
    /// Wire: 32 bits.
    pub value_4: u32,
}

impl Wire for RegisterUnitRecord94970 {
    const MIN_BITS: usize = 32 + 8 + 3 * (32) + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value_0 as u64, 32);
        w.put(self.value_1 as u64, 8);
        for e in self.value_2.iter() {
            w.put(*e as u64, 32);
        }
        w.put(self.value_3 as u64, 32);
        w.put(self.value_4 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value_0 = r.read_bits(32)? as u32;
        let f_value_1 = r.read_bits(8)? as u8;
        let f_value_2 = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_value_3 = r.read_bits(32)? as u32;
        let f_value_4 = r.read_bits(32)? as u32;
        Ok(Self { value_0: f_value_0, value_1: f_value_1, value_2: f_value_2, value_3: f_value_3, value_4: f_value_4 })
    }
}

/// Nested structure RegisterUnitRecord94a00.
///
/// 0x0262 nested record read by FUN_140094a00.
///
/// Client functions: read `FUN_140094a00`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitRecord94a00 {
    /// Wire: 16 bits.
    pub value_0: u16,
    /// Wire: 32 bits.
    pub value_1: u32,
    /// Wire: 8 bits.
    pub value_2: u8,
    /// a vector of three 32-bit values (FUN_1400a8a30)
    pub value_3: [u32; 3],
    /// Wire: 32 bits.
    pub value_4: u32,
    /// Wire: 32 bits.
    pub value_5: u32,
}

impl Wire for RegisterUnitRecord94a00 {
    const MIN_BITS: usize = 16 + 32 + 8 + 3 * (32) + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value_0 as u64, 16);
        w.put(self.value_1 as u64, 32);
        w.put(self.value_2 as u64, 8);
        for e in self.value_3.iter() {
            w.put(*e as u64, 32);
        }
        w.put(self.value_4 as u64, 32);
        w.put(self.value_5 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value_0 = r.read_bits(16)? as u16;
        let f_value_1 = r.read_bits(32)? as u32;
        let f_value_2 = r.read_bits(8)? as u8;
        let f_value_3 = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_value_4 = r.read_bits(32)? as u32;
        let f_value_5 = r.read_bits(32)? as u32;
        Ok(Self { value_0: f_value_0, value_1: f_value_1, value_2: f_value_2, value_3: f_value_3, value_4: f_value_4, value_5: f_value_5 })
    }
}

/// Nested structure RegisterUnitEntriesC8.
///
/// One 0x0262 entries_c8 entry.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitEntriesC8 {
    /// Wire: 32 bits.
    pub value_0: u32,
    /// Wire: 32 bits.
    pub value_1: u32,
    /// Wire: 32 bits.
    pub value_2: u32,
    /// Wire: 18 bits.
    pub value_3: u32,
    /// Wire: 1 bits.
    pub value_4: u8,
    pub records_5: Vec<RegisterUnitRecord94aa0>,
    pub records_7: Vec<RegisterUnitRecord94970>,
    pub records_9: Vec<RegisterUnitRecord94a00>,
}

impl Wire for RegisterUnitEntriesC8 {
    const MIN_BITS: usize = 32 + 32 + 32 + 18 + 1 + 32 + 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value_0 as u64, 32);
        w.put(self.value_1 as u64, 32);
        w.put(self.value_2 as u64, 32);
        w.write_uint(self.value_3 as u64, 18, "RegisterUnitEntriesC8.value_3")?;
        w.write_uint(self.value_4 as u64, 1, "RegisterUnitEntriesC8.value_4")?;
        let n_count_5 = self.records_5.len();
        w.write_count(n_count_5, 32, "RegisterUnitEntriesC8.count_5")?;
        for e in self.records_5.iter() {
            (*e).encode(w)?;
        }
        let n_count_7 = self.records_7.len();
        w.write_count(n_count_7, 8, "RegisterUnitEntriesC8.count_7")?;
        for e in self.records_7.iter() {
            (*e).encode(w)?;
        }
        let n_count_9 = self.records_9.len();
        w.write_count(n_count_9, 8, "RegisterUnitEntriesC8.count_9")?;
        for e in self.records_9.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value_0 = r.read_bits(32)? as u32;
        let f_value_1 = r.read_bits(32)? as u32;
        let f_value_2 = r.read_bits(32)? as u32;
        let f_value_3 = r.read_bits(18)? as u32;
        let f_value_4 = r.read_bits(1)? as u8;
        let n_count_5 = r.read_count(32, <RegisterUnitRecord94aa0 as Wire>::MIN_BITS, "RegisterUnitEntriesC8.count_5")?;
        let mut f_records_5 = Vec::with_capacity(n_count_5);
        for _ in 0..n_count_5 { f_records_5.push(RegisterUnitRecord94aa0::decode(r)?); }
        let n_count_7 = r.read_count(8, <RegisterUnitRecord94970 as Wire>::MIN_BITS, "RegisterUnitEntriesC8.count_7")?;
        let mut f_records_7 = Vec::with_capacity(n_count_7);
        for _ in 0..n_count_7 { f_records_7.push(RegisterUnitRecord94970::decode(r)?); }
        let n_count_9 = r.read_count(8, <RegisterUnitRecord94a00 as Wire>::MIN_BITS, "RegisterUnitEntriesC8.count_9")?;
        let mut f_records_9 = Vec::with_capacity(n_count_9);
        for _ in 0..n_count_9 { f_records_9.push(RegisterUnitRecord94a00::decode(r)?); }
        Ok(Self { value_0: f_value_0, value_1: f_value_1, value_2: f_value_2, value_3: f_value_3, value_4: f_value_4, records_5: f_records_5, records_7: f_records_7, records_9: f_records_9 })
    }
}

/// Nested structure RegisterUnitVariantE8Tag1.
///
/// 0x0262 variant_e8 tag 1.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitVariantE8Tag1 {
    /// the vendor prerequisite
    /// Wire: 17 bits.
    pub vendor_prerequisite: u32,
}

impl Wire for RegisterUnitVariantE8Tag1 {
    const MIN_BITS: usize = 17;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.vendor_prerequisite as u64, 17, "RegisterUnitVariantE8Tag1.vendor_prerequisite")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_vendor_prerequisite = r.read_bits(17)? as u32;
        Ok(Self { vendor_prerequisite: f_vendor_prerequisite })
    }
}

/// Nested structure RegisterUnitVariantF0Tag1.
///
/// 0x0262 variant_f0 tag 1.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitVariantF0Tag1 {
    /// Wire: 64 bits.
    pub value_0: u64,
    /// Wire: 14 bits.
    pub value_1: u16,
}

impl Wire for RegisterUnitVariantF0Tag1 {
    const MIN_BITS: usize = 64 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value_0 as u64, 64);
        w.write_uint(self.value_1 as u64, 14, "RegisterUnitVariantF0Tag1.value_1")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value_0 = r.read_bits(64)? as u64;
        let f_value_1 = r.read_bits(14)? as u16;
        Ok(Self { value_0: f_value_0, value_1: f_value_1 })
    }
}

/// Nested structure RegisterUnitVariant108Tag1.
///
/// 0x0262 variant_108 tag 1.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterUnitVariant108Tag1 {
    /// Wire: 32 bits.
    pub value_0: u32,
    /// Wire: 18 bits.
    pub value_1: u32,
}

impl Wire for RegisterUnitVariant108Tag1 {
    const MIN_BITS: usize = 32 + 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.value_0 as u64, 32);
        w.write_uint(self.value_1 as u64, 18, "RegisterUnitVariant108Tag1.value_1")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value_0 = r.read_bits(32)? as u32;
        let f_value_1 = r.read_bits(18)? as u32;
        Ok(Self { value_0: f_value_0, value_1: f_value_1 })
    }
}

/// Nested structure RealmTransferDestination.
///
/// One 0x0862 destination: a RealmEntry followed by 1 bit is_free (0x60-byte client struct). Synthesised from the 0x0862 field table; the spec names no reader for the pair.
///
/// Client functions: read `FUN_1400acc80`; write `FUN_1400acb90`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmTransferDestination {
    pub realm: RealmEntry,
    /// Lua key bIsFree (FUN_1400226c0)
    pub is_free: bool,
}

impl Wire for RealmTransferDestination {
    const MIN_BITS: usize = <RealmEntry as Wire>::MIN_BITS + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.realm.encode(w)?;
        w.write_bool(self.is_free);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_realm = RealmEntry::decode(r)?;
        let f_is_free = r.read_bool()?;
        Ok(Self { realm: f_realm, is_free: f_is_free })
    }
}

/// Nested structure CharacterFriendEntry.
///
/// Client functions: read `FUN_14009bd70`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterFriendEntry {
    /// 64-bit social entry ID (`+0x00`, Lua `nId`; values `< 0x0001000000000000` set Lua `bTemporary = true`, e.g. session-only ignore/rival)
    /// Wire: 64 bits.
    pub friendship_uuid: u64,
    /// target `(realm_id, character_id)` (`+0x08..+0x17`, resolved via character name cache `0x0597`/`0x0599`)
    pub character: ItemCharacterIdentity,
    /// player's note for this friend/ignore/rival (`+0x18`, Lua `strNote`)
    pub note: WString,
    /// relationship bitmask/enum (`+0x20`: `0` = Friend (`bFriend`), `1` = Ignore (`bIgnore`), `3` = Rival (`bRival`), `4` = Friend + Rival (`bFriend` & `bRival`))
    /// Wire: 4 bits.
    pub friendship_type: u8,
}

impl Wire for CharacterFriendEntry {
    const MIN_BITS: usize = 64 + <ItemCharacterIdentity as Wire>::MIN_BITS + 8 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.friendship_uuid as u64, 64);
        self.character.encode(w)?;
        w.write_wstring(&self.note, "CharacterFriendEntry.note")?;
        w.write_uint(self.friendship_type as u64, 4, "CharacterFriendEntry.friendship_type")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_friendship_uuid = r.read_bits(64)? as u64;
        let f_character = ItemCharacterIdentity::decode(r)?;
        let f_note = r.read_wstring("CharacterFriendEntry.note")?;
        let f_friendship_type = r.read_bits(4)? as u8;
        Ok(Self { friendship_uuid: f_friendship_uuid, character: f_character, note: f_note, friendship_type: f_friendship_type })
    }
}

/// Nested structure CharacterFriendInvite.
///
/// Client functions: read `FUN_14009bfd0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterFriendInvite {
    /// 64-bit character friend invite ID (`+0x00`, Lua `nId`)
    /// Wire: 64 bits.
    pub invite_uuid: u64,
    /// inviter `(realm_id, character_id)` (`+0x08..+0x17`, resolves `strRealmName`)
    pub inviter: ItemCharacterIdentity,
    /// `0` = unseen (`bIsNew = true`), non-zero (`2` set locally by `FUN_1405de890`) = seen (`+0x18`)
    /// Wire: 3 bits.
    pub seen_state: u8,
    /// days remaining until invite expires (`+0x1c`, `FUN_14006c1c0`, Lua `fDaysUntilExpired`)
    pub days_until_expired: f32,
    /// invite note (`+0x20`, Lua `strNote`)
    pub note: WString,
    /// inviter character name (`+0x28`, Lua `strCharacterName`)
    pub character_name: WString,
    /// `Class.tbl` row ID (`+0x30`, Lua `nClassId`)
    /// Wire: 14 bits.
    pub class_id: u16,
    /// `PlayerPathLib.PlayerPathType` (`+0x34`, `0..3`, Lua `nPathId`)
    /// Wire: 3 bits.
    pub path_id: u8,
    /// inviter character level (`+0x38`, `FUN_14006be30`, Lua `nLevel`)
    /// Wire: 8 bits.
    pub level: u8,
}

impl Wire for CharacterFriendInvite {
    const MIN_BITS: usize = 64 + <ItemCharacterIdentity as Wire>::MIN_BITS + 3 + 32 + 8 + 8 + 14 + 3 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.invite_uuid as u64, 64);
        self.inviter.encode(w)?;
        w.write_uint(self.seen_state as u64, 3, "CharacterFriendInvite.seen_state")?;
        w.write_f32(self.days_until_expired);
        w.write_wstring(&self.note, "CharacterFriendInvite.note")?;
        w.write_wstring(&self.character_name, "CharacterFriendInvite.character_name")?;
        w.write_uint(self.class_id as u64, 14, "CharacterFriendInvite.class_id")?;
        w.write_uint(self.path_id as u64, 3, "CharacterFriendInvite.path_id")?;
        w.put(self.level as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_invite_uuid = r.read_bits(64)? as u64;
        let f_inviter = ItemCharacterIdentity::decode(r)?;
        let f_seen_state = r.read_bits(3)? as u8;
        let f_days_until_expired = r.read_f32()?;
        let f_note = r.read_wstring("CharacterFriendInvite.note")?;
        let f_character_name = r.read_wstring("CharacterFriendInvite.character_name")?;
        let f_class_id = r.read_bits(14)? as u16;
        let f_path_id = r.read_bits(3)? as u8;
        let f_level = r.read_bits(8)? as u8;
        Ok(Self { invite_uuid: f_invite_uuid, inviter: f_inviter, seen_state: f_seen_state, days_until_expired: f_days_until_expired, note: f_note, character_name: f_character_name, class_id: f_class_id, path_id: f_path_id, level: f_level })
    }
}
