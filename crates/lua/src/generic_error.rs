//! `GenericError(eError, strMessage)`: the server's refusals (0x0106, 0x0110, 0x056A) and the client's own, with the
//! texts the client gives them (`spec/protocol/0x0106-GenericError.md`). Two functions raise the event:
//!
//! - `FUN_1403cc530(world, code)` ([`Units::generic_error`]): 0x0106, 0x0110 for the player's own unit, and most of the
//!   client's own refusals.
//! - `FUN_1403a6770(code)` ([`Units::item_error`]): a refused item move (`FUN_1403c17d0`) and 0x056A. It has texts of
//!   its own.

use crate::ui_event::EventArg;
use crate::unit::Units;

/// `FUN_1403cc530`'s switch: `GameLib.CodeEnumGenericError` and its `LocalizedText` id, 0 for an empty text.
pub const GENERIC_ERROR_TEXTS: &[(u32, u32)] = &[
    (1, 73727), (2, 73730), (3, 73732), (4, 73735), (5, 73736), (6, 73737), (11, 73739), (13, 73744), (14, 0),
    (15, 73746), (16, 73747), (17, 73748), (18, 73749), (19, 73750), (20, 73752), (21, 73753), (22, 73754),
    (23, 73755), (24, 73756), (25, 73800), (26, 73757), (27, 73760), (28, 73761), (29, 73763), (30, 73767),
    (31, 73769), (32, 73801), (33, 73770), (34, 73771), (35, 73772), (36, 73773), (37, 73774), (38, 73775),
    (39, 73778), (40, 73779), (41, 73780), (42, 73781), (43, 73804), (44, 73805), (45, 73806), (46, 73807),
    (47, 73808), (48, 73809), (49, 73810), (50, 73811), (51, 73916), (52, 73922), (53, 87983), (54, 87984),
    (57, 520696), (63, 128963), (64, 178071), (65, 178067), (66, 178070), (67, 178065), (68, 178074), (69, 178069),
    (70, 178073), (71, 178072), (72, 188102), (76, 196206), (77, 408250), (78, 708880), (79, 256617), (80, 708885),
    (82, 238300), (84, 622329), (85, 276783), (87, 307716), (88, 341308), (91, 362049), (92, 362054), (93, 362055),
    (103, 437058), (110, 455876), (111, 708880), (112, 708883), (114, 708881), (115, 501654), (116, 501879),
    (117, 510893), (118, 522087), (121, 543521), (122, 568247), (127, 584735), (128, 584737), (129, 584738),
    (130, 584740), (131, 584950), (132, 588745), (133, 78723), (135, 657175), (136, 657176), (137, 657177),
    (138, 657179), (139, 656690), (140, 659175), (141, 659183), (142, 663181), (143, 659184), (144, 676466),
    (145, 682757), (148, 73737), (149, 73737), (150, 73748), (151, 73737), (152, 73737), (153, 73737),
    (154, 708884), (156, 731743), (157, 733070), (158, 0), (159, 741974), (174, 770463),
];

/// `FUN_1403a6770`'s switch, and what it gives any other code.
pub const ITEM_ERROR_TEXTS: &[(u32, u32)] = &[
    (27, 525407), (31, 4005), (35, 580431), (39, 4001), (40, 4002), (42, 4003), (63, 128963), (72, 188102),
    (132, 588746), (156, 731743),
];
pub const ITEM_ERROR_DEFAULT_TEXT: u32 = 4000;

/// Every text id of the two, for the loader to resolve into `Units::ui_texts`.
pub fn error_text_ids() -> impl Iterator<Item = u32> {
    let listed = GENERIC_ERROR_TEXTS.iter().chain(ITEM_ERROR_TEXTS).map(|&(_, text)| text);
    listed.chain([ITEM_ERROR_DEFAULT_TEXT]).filter(|&id| id != 0)
}

fn text_of(table: &[(u32, u32)], code: u32) -> Option<u32> {
    table.iter().find(|&&(c, _)| c == code).map(|&(_, text)| text)
}

impl Units {
    /// `FUN_1403cc530`: fires `GenericError` with `code`'s text, or with the client's own words for a code it has none
    /// for.
    pub(crate) fn generic_error(&self, code: u32) {
        let text = match text_of(GENERIC_ERROR_TEXTS, code) {
            Some(id) => self.ui_texts.get(&id).cloned().unwrap_or_default(),
            None => format!("(Unlocalized) Unhandled EGenericError Code ({})", code as i32),
        };
        self.fire("GenericError", vec![EventArg::Int(code.into()), EventArg::Str(text)]);
    }

    /// `FUN_1403a6770`: fires `GenericError` for a refused item operation.
    pub(crate) fn item_error(&self, code: u32) {
        let id = text_of(ITEM_ERROR_TEXTS, code).unwrap_or(ITEM_ERROR_DEFAULT_TEXT);
        let text = self.ui_texts.get(&id).cloned().unwrap_or_default();
        self.fire("GenericError", vec![EventArg::Int(code.into()), EventArg::Str(text)]);
    }
}
