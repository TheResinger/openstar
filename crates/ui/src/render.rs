//! Turning the window tree into a [`DrawList`].
//!
//! Per window, back to front (1 and 2 are FUN_1400cf460; the rest is
//! **PROVISIONAL**, from how the forms combine their attributes rather than
//! from the client's draw code):
//! 1. the template's border, with `Border="1"`, and its adornments
//!    ([`draw_template`]);
//! 2. the window sprite (`Sprite`, when `Picture="1"`) over the client rect,
//!    tinted by `BGColor`, then its scroll bars ([`crate::scroll`]);
//! 3. a button's `Base` AutoButton skin in its current state, or an
//!    ActionBarButton's shortcut icon ([`draw_shortcut_icon`]) and its key ([`draw_shortcut_hotkey`]);
//! 4. a progress bar with its text ([`crate::progress`]) or a buff's icon ([`crate::buff`]), then pixies, in order,
//!    then a slider's parts, a grid's header and rows, a bag's cells ([`crate::bag`]) or a CashWindow's
//!    amounts ([`draw_cash`]);
//! 5. the text (`Text`/`TextId`, an edit box's text and caret, MLWindow AML);
//! 6. children.
//!
//! Everything a window draws, its children included, is clipped to its rect
//! and its ancestors' clip; a `NoClip="1"` window only to its own rect
//! (FUN_1400d0a00). Its text, grid and slider, and the children with
//! `RelativeToClient`, are clipped to its client rect too, which leaves the
//! scroll bars free (FUN_1400cf460).
//!
//! What covers what is by depth, not by that order alone
//! (`spec/rules/window-drawing.md`): a window raises the depth by twice its
//! `NewControlDepth`, for itself and the siblings after it. It raises it further
//! as it draws, and undoes only that when it is done. So what is inside a window
//! lies over a later sibling that starts no higher. A top-level or
//! `NewWindowDepth` window starts a layer of its own over everything before it.
//!
//! `Opacity` multiplies down the tree; `BGOpacity` applies to 2–4 and
//! `NCOpacity` to the border and the scroll bars.

use crate::aml::{Align, Run};
use crate::buff::draw_buff;
use crate::color::Color;
use crate::draw::{DrawList, PadKey, Pass, Quad, TexRef, Transform};
use crate::font::{FontDef, Layout, TextStyle};
use crate::geom::Rect;
use crate::grid::{fit_image, sort_arrow, GridData, SORT_ARROWS};
use crate::progress::draw_progress;
use crate::resources::UiResources;
use crate::slider::{sprite_size, SliderPart};
use crate::sprite::{pieces, ButtonState, STATE_NAMES};
use crate::tree::{anchor_rect, ButtonData, CashData, TextFlags, Window, WindowId, WindowTree};

/// Caret blink half-period in seconds.
const CARET_BLINK: f64 = 0.5;

impl WindowTree {
    /// Lay out and draw every shown window, bottom stratum first.
    pub fn draw(&mut self, res: &mut UiResources, out: &mut DrawList) {
        self.layout_followers(res);
        self.measure_shown_text(res);
        let screen = self.screen;
        let strata: Vec<Vec<WindowId>> = self.strata_roots().cloned().collect();
        for roots in strata.iter().rev() {
            for &r in roots.iter().filter(|r| self.get(**r).is_some_and(|w| !w.tooltip_form)) {
                self.draw_window(r, res, out, screen, 1.0);
                draw_pad_keys(res, out);
            }
        }
        let depth = out.depth();
        out.new_layer();
        self.draw_tooltip(res, out);
        draw_pad_keys(res, out);
        out.new_layer();
        self.draw_drag(res, out);
        out.set_depth(depth);
        out.sort();
    }

    pub(crate) fn draw_window(
        &self,
        id: WindowId,
        res: &mut UiResources,
        out: &mut DrawList,
        clip: Rect,
        parent_opacity: f32,
    ) {
        let Some(w) = self.get(id) else { return };
        if !w.shown {
            return;
        }
        let opacity = parent_opacity * w.opacity;
        if opacity <= 0.0 {
            return;
        }
        let rect = w.rect;
        // FUN_1400d0a00: a window and its children are clipped to its rect,
        // within what its ancestors allow; a NoClip window (flag bit 16) only
        // to its own rect, whatever its ancestors' (renderer +0x60 against
        // +0x68's intersection).
        let own_clip = if w.no_clip { rect } else { clip.intersect(&rect) };
        if own_clip.is_empty() {
            return;
        }
        let bg_alpha = opacity * w.bg_opacity;
        let t = (self.time - w.sprite_start) as f32;
        // FUN_1400d0a00 raises the depth before it saves it, so the raise stays for the siblings that follow.
        // FUN_1400cf460 starts the layer.
        out.raise(w.control_depth.saturating_mul(2));
        let outer_depth = out.depth();
        if w.parent().is_none() || w.new_window_depth {
            out.new_layer();
        }

        // 1. Template.
        draw_template(w, res, opacity, t, &own_clip, out);
        if w.tabs.is_some() {
            self.draw_tabs(id, w, res, opacity, t, &own_clip, out);
        }
        // 2. Window sprite.
        if w.draw_sprite && w.template_bg {
            out.raise(1);
        }
        if w.draw_sprite && !w.sprite.is_empty() {
            draw_sprite(res, &w.sprite, w.client, w.bg_color, bg_alpha, t, None, &own_clip, out);
        }
        // The scroll bars are at the depth of what the window's class draws next.
        let depth = out.depth();
        out.raise(1);
        self.draw_scroll_bars(id, w, res, opacity * w.nc_opacity, &own_clip, out);
        out.set_depth(depth);
        out.raise(1);
        let client_clip = own_clip.intersect(&w.client);
        // 3. Button skin. An ActionBarButton's own paint (`FUN_1406c7400`) draws no `Base` art and leaves its text to
        // the window's colour; only with `UseBaseButtonArt` is it the plain button's (`FUN_140130420`).
        // Nor does an IconButton's (`crate::icon_button`).
        let own_paint = w.icon_button.is_some() || (w.class == "ActionBarButton" && !uses_base_button_art(w));
        let button = w.button.as_ref().filter(|_| !own_paint);
        let state = button.and_then(|_| self.button_state(id, w));
        let mut text_rect = w.client;
        if let Some(b) = button {
            if !b.base.is_empty() {
                let skin_rect = if b.draw_as_checkbox {
                    let cell = res.sprites.cell_size(&b.base).unwrap_or((rect.height(), rect.height()));
                    let (skin, beside) = checkbox_rects(b, rect, w.client, cell);
                    text_rect = beside;
                    skin
                } else {
                    rect
                };
                draw_sprite(res, &b.base, skin_rect, w.bg_color, bg_alpha, t, state, &own_clip, out);
            }
            text_rect = text_rect.inset(b.text_margin.0, b.text_margin.1, b.text_margin.0, b.text_margin.1);
        }
        if let Some(p) = &w.color_picker {
            crate::color_picker::draw_color_picker(w, p, res, opacity, t, &client_clip, out);
        }
        if let Some(b) = &w.icon_button {
            let state = self.button_state(id, w).unwrap_or(ButtonState::Normal);
            crate::icon_button::draw_icon_button(w, b, state, res, opacity, t, &own_clip, out);
        }
        if w.class == "ActionBarButton" && !w.shortcut_icon.is_empty() {
            let held = self.hover == Some(id) && self.shortcut_pressed.iter().any(|p| p.id == id);
            let hovered = self.hover == Some(id);
            draw_shortcut_icon(w, res, opacity, t, (held, hovered), self.time, &own_clip, out);
            draw_shortcut_count(w, res, opacity, t, self.time, &own_clip, out);
            draw_shortcut_cooldown(w, res, opacity, t, self.time, &own_clip, out);
        }
        if w.class == "ActionBarButton" {
            draw_shortcut_hotkey(w, res, opacity, t, &own_clip, out);
        }
        // FUN_1406da3b0: an AbilityItemWindow's icon over its client rect.
        if w.class == "AbilityItemWindow" && !w.shortcut_icon.is_empty() {
            draw_sprite(res, &w.shortcut_icon, w.client, Color::WHITE, opacity, t, None, &own_clip, out);
        }
        if let Some(c) = &w.costume {
            self.draw_costume(id, w, c, res, opacity, &own_clip, out);
        }
        if let Some(m) = &w.movie {
            crate::movie::draw_movie(self.id(), id, w, m, opacity, &own_clip, out);
        }
        if let Some(p) = &w.progress {
            draw_progress(w, p, self.hover == Some(id), res, opacity, t, &client_clip, out);
        }
        if let Some(b) = &w.buff {
            draw_buff(w, b, self.time, res, opacity, t, &client_clip, out);
        }
        // 4. Pixies.
        for p in &w.pixies {
            out.raise(1);
            let pr = anchor_rect(rect, p.points, p.offsets);
            if let Some(width) = p.line {
                // From a corner to the other, whichever way they lie.
                let (dx, dy) = (pr.right - pr.left, pr.bottom - pr.top);
                let line = Rect::new(pr.left, pr.top - width * 0.5, pr.left + dx.hypot(dy), pr.top + width * 0.5);
                let outer = out.push_transform(Transform::about((pr.left, pr.top), dy.atan2(dx)));
                out.fill(line, p.bg_color.with_alpha(p.bg_color.a * bg_alpha).to_array(), &own_clip);
                out.set_transform(outer);
            } else if !p.sprite.is_empty() && p.rotation != 0.0 {
                let centre = ((pr.left + pr.right) * 0.5, (pr.top + pr.bottom) * 0.5);
                draw_turned(res, &p.sprite, pr, p.bg_color, bg_alpha, t, centre, p.rotation, &own_clip, out);
            } else if !p.sprite.is_empty() {
                draw_sprite(res, &p.sprite, pr, p.bg_color, bg_alpha, t, None, &own_clip, out);
            }
            if !p.text.is_empty() {
                let style = TextStyle {
                    font: res.fonts.table.resolve(&p.font),
                    color: p.text_color,
                };
                draw_text(res, &[(&p.text, &style)], pr, p.flags, opacity, &own_clip, out);
            }
        }
        if let Some(s) = &w.slider {
            self.draw_slider(id, w, s, res, bg_alpha, t, &client_clip, out);
        }
        if let Some(s) = &w.spinner {
            let arrows = s.arrow_rects(res, w.client);
            s.arrows.set(Some(arrows));
            let enabled = self.enabled_in_tree(id);
            for (rect, (sprite, up)) in arrows.into_iter().zip([(&s.up, true), (&s.down, false)]) {
                let over = self.hover == Some(id) && rect.contains(self.mouse.0, self.mouse.1);
                let state = match (enabled, s.held == Some(up), over) {
                    (false, ..) => ButtonState::Disabled,
                    (true, true, true) => ButtonState::PressedFlyby,
                    (true, true, false) => ButtonState::Pressed,
                    (true, false, true) => ButtonState::Flyby,
                    (true, false, false) => ButtonState::Normal,
                };
                draw_sprite(res, sprite, rect, Color::WHITE, bg_alpha, t, Some(state), &client_clip, out);
            }
            text_rect.right -= arrows[0].width();
        }
        if let Some(g) = &w.grid {
            draw_grid(w, g, res, opacity, t, &client_clip, out);
        }
        if let Some(b) = &w.bag {
            self.draw_bag(id, w, b, res, opacity, t, &own_clip, out);
        }
        if let Some(s) = &w.item_slot {
            self.draw_item_slot(id, w, s, res, opacity, t, &client_clip, out);
        }
        if let Some(m) = &w.zone_map {
            m.draw(w, self.mouse, res, opacity, self.time as f32, &client_clip, out);
        }
        if let Some(m) = &w.mini_map {
            m.draw(w, res, opacity, self.time as f32, &client_clip, out);
        }
        if let Some(m) = &w.matrix {
            self.draw_matrix(id, w, m, res, opacity, t, &client_clip, out);
        }
        if let Some(c) = &w.cash {
            draw_cash(w, c, res, opacity, t, &client_clip, out);
        }

        // 5. Text.
        let text_color = default_text_color(w, state);
        // A scrolled text (`FUN_1401107e0`, `FUN_140116a00`) starts at the top once it overflows.
        let mut text_flags = w.flags;
        if w.vbar.range > 0 && w.vscroll_enabled {
            (text_flags.vcenter, text_flags.bottom) = (false, false);
        }
        let scrolled = text_rect.translate(-w.scroll_offset().0, -w.scroll_offset().1);
        let number = w.spinner.as_ref().map(|s| s.text());
        let text = number.as_ref().unwrap_or(&w.text);
        if let Some(e) = &w.edit {
            self.draw_edit(id, w, e, res, scrolled, text_color, text_flags, opacity, &client_clip, out);
        } else if let Some(doc) = &w.ml {
            let rect = whole(scrolled);
            let mut layouts = layout_aml(res, doc, &w.font, text_color, rect.width());
            if let Some(d) = &w.doogie {
                typed_so_far(&mut layouts, (self.time - d.start) as f32 * d.rate);
            }
            draw_lines(res, &layouts, rect, opacity, t, &client_clip, out);
        } else if !text.is_empty()
            && w.tabs.is_none()
            && w.zone_map.is_none()
            && w.mini_map.is_none()
            && w.cash.is_none()
            && w.progress.is_none()
        {
            // A tab window's text is its tab's label, a ProgressBar's paint has drawn its own, and FUN_14052bd40,
            // FUN_1406bd600 and FUN_140506b20 draw none.
            let style = TextStyle {
                font: res.fonts.table.resolve(&w.font),
                color: text_color,
            };
            if button.is_none() {
                let (x, y) = w.text_margin;
                text_rect = text_rect.inset(x, y, x, y);
            }
            match res.fonts.symbol_sprites(text) {
                Some(sprites) => {
                    // A button whose art is for one letter has it there by its margin: the picture's middle goes where
                    // the letter's would.
                    if let Some(b) = button.filter(|_| !w.flags.center && !w.flags.right) {
                        text_rect.left -= b.text_margin.0.clamp(0.0, 13.0);
                    }
                    let rects = pad_text_rects(text_rect, w.flags, sprites.len());
                    let clip = self.pad_clip(id);
                    let pictures = sprites.into_iter().zip(rects).collect();
                    // A text that does not show, as a disabled button's may, has no picture either.
                    let color = Color { a: text_color.a, ..Color::WHITE };
                    out.pad_keys.push(PadKey { pictures, color, opacity, clip });
                }
                None => {
                    draw_text(res, &[(text, &style)], text_rect, w.flags, opacity, &client_clip, out);
                }
            }
        }

        // 6. Children.
        for &c in w.children() {
            let relative = self.get(c).is_some_and(|cw| cw.relative_to_client);
            self.draw_window(c, res, out, if relative { client_clip } else { own_clip }, opacity);
        }
        out.set_depth(outer_depth);
    }

    /// What the button pictures in place of window `id`'s text are clipped to: the lists around it that scroll, as the box of
    /// the key is too small for them.
    fn pad_clip(&self, id: WindowId) -> Rect {
        let mut clip = self.screen;
        let mut at = Some(id);
        while let Some(w) = at.and_then(|id| self.get(id)) {
            if w.vbar.range > 0 || w.hbar.range > 0 {
                clip = clip.intersect(&w.rect);
            }
            at = w.parent();
        }
        clip
    }

    /// A costume window's model (`FUN_1404f6590`): its texture, as big as the client rect, white at the window's
    /// opacity (`FUN_1404ff5b0`). **PROVISIONAL**: `Mask` is a sprite or a texture whose alpha multiplies the
    /// picture's; `Overlay` is not drawn.
    #[allow(clippy::too_many_arguments)]
    fn draw_costume(
        &self,
        id: WindowId,
        w: &Window,
        c: &crate::costume::CostumeData,
        res: &UiResources,
        opacity: f32,
        clip: &Rect,
        out: &mut DrawList,
    ) {
        let (width, height) = (w.client.width().round(), w.client.height().round());
        if c.look.source == crate::costume::CostumeSource::None || width < 1.0 || height < 1.0 {
            return;
        }
        let mask = res.sprites.get(&c.mask).filter(|_| !c.mask.is_empty());
        let mask = mask.as_ref().and_then(|s| s.frames.first()).map(|f| crate::draw::PreviewMask {
            texture: f.texture.clone(),
            src: Rect::new(f.x[0], f.y[0], f.x[5], f.y[5]),
        });
        if log::log_enabled!(target: "ui::preview", log::Level::Trace) {
            let mut path = vec![w.name.clone()];
            let mut up = w.parent;
            while let Some(p) = up.and_then(|p| self.get(p)) {
                path.push(p.name.clone());
                up = p.parent;
            }
            path.reverse();
            log::trace!(target: "ui::preview", "{} at {:?} opacity {opacity:.2} source {:?}", path.join("/"), w.client, c.look.source);
        }
        let id = crate::costume::PreviewId { tree: self.id(), window: id };
        out.push_clipped(
            Quad {
                dst: w.client,
                src: Rect::new(0.0, 0.0, width, height),
                tile: None,
                tex: TexRef::Preview { id, mask: mask.map(Box::new) },
                color: [1.0, 1.0, 1.0, opacity],
            },
            clip,
        );
        out.previews.push(crate::costume::PreviewDraw {
            id,
            width: width as u32,
            height: height as u32,
            costume: c.clone(),
        });
    }

    /// The AutoButton state to draw a button in (`None` for non-buttons).
    pub(crate) fn button_state(&self, id: WindowId, w: &Window) -> Option<ButtonState> {
        w.button.as_ref()?;
        if !self.enabled_in_tree(id) {
            return Some(ButtonState::Disabled);
        }
        let hover = self.hover == Some(id);
        let pressed = self.pressed.is_some_and(|(p, _)| p == id) && hover;
        Some(match (pressed || self.is_checked(id), hover) {
            (true, true) => ButtonState::PressedFlyby,
            (true, false) => ButtonState::Pressed,
            (false, true) => ButtonState::Flyby,
            (false, false) => ButtonState::Normal,
        })
    }

    /// A SliderBar's caps or buttons, middle, ticks and thumb (FUN_1401752f0,
    /// see [`crate::slider`]). Keeps where the parts went for input.
    #[allow(clippy::too_many_arguments)]
    fn draw_slider(
        &self,
        id: WindowId,
        w: &Window,
        s: &crate::slider::SliderData,
        res: &mut UiResources,
        alpha: f32,
        t: f32,
        clip: &Rect,
        out: &mut DrawList,
    ) {
        let client = w.client;
        if client.width() < 1.0 {
            s.geometry.set(None);
            return;
        }
        let g = s.geometry(res, client);
        s.geometry.set(Some(g));
        let enabled = self.enabled_in_tree(id);
        let over = |r: &Rect| self.hover == Some(id) && r.contains(self.mouse.0, self.mouse.1);
        let state = |part: SliderPart, r: &Rect| {
            let held = s.held == Some(part);
            Some(match (enabled, held, over(r)) {
                (false, _, _) => ButtonState::Disabled,
                (true, true, true) => ButtonState::PressedFlyby,
                (true, true, false) => ButtonState::Pressed,
                (true, false, true) => ButtonState::Flyby,
                (true, false, false) => ButtonState::Normal,
            })
        };
        let white = Color::WHITE;
        if let (Some(dec), Some(inc)) = (g.dec, g.inc) {
            draw_sprite(res, &s.dec_button, dec, white, alpha, t, state(SliderPart::Dec, &dec), clip, out);
            draw_sprite(res, &s.inc_button, inc, white, alpha, t, state(SliderPart::Inc, &inc), clip, out);
        } else {
            let lw = sprite_size(res, &s.left_cap).0;
            let rw = sprite_size(res, &s.right_cap).0;
            let l = Rect::new(client.left, client.top, client.left + lw, client.bottom);
            let r = Rect::new(client.right - rw, client.top, client.right, client.bottom);
            draw_sprite(res, &s.left_cap, l, white, alpha, t, None, clip, out);
            draw_sprite(res, &s.right_cap, r, white, alpha, t, None, clip, out);
        }
        draw_sprite(res, &s.middle, g.track, white, alpha, t, None, clip, out);
        let Some(thumb) = s.thumb_rect(&g) else { return };
        if s.draw_ticks {
            for r in s.tick_rects(&g) {
                draw_sprite(res, &s.tick_sprite, r, s.tick_color, alpha, t, None, clip, out);
            }
        }
        let st = if s.grab.is_some() { Some(ButtonState::Pressed) } else { state(SliderPart::Thumb, &thumb) };
        draw_sprite(res, &s.thumb, thumb, white, alpha, t, st, clip, out);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_edit(
        &self,
        id: WindowId,
        w: &Window,
        e: &crate::tree::EditData,
        res: &mut UiResources,
        rect: Rect,
        color: Color,
        mut flags: TextFlags,
        opacity: f32,
        clip: &Rect,
        out: &mut DrawList,
    ) {
        let focused = self.focus == Some(id);
        let shown: String = if e.password {
            // FUN_1402bb1f0's password flag.
            "\u{2022}".repeat(w.text.chars().count())
        } else {
            w.text.clone()
        };
        if !e.multi_line {
            flags.wordbreak = false;
            // An unflagged single-line box centres vertically (PROVISIONAL).
            flags.vcenter = true;
        }
        if shown.is_empty() && !focused && !e.prompt.is_empty() {
            let font = if e.prompt_font.is_empty() { &w.font } else { &e.prompt_font };
            let style = TextStyle {
                font: res.fonts.table.resolve(font),
                color: e.prompt_color,
            };
            draw_text(res, &[(&e.prompt, &style)], rect, flags, opacity, clip, out);
            return;
        }
        let style = TextStyle {
            font: res.fonts.table.resolve(&w.font),
            color,
        };
        let origin = draw_text(res, &[(&shown, &style)], rect, flags, opacity, clip, out);
        if focused && ((self.time / CARET_BLINK) as u64).is_multiple_of(2) {
            let before: String = shown.chars().take(e.cursor).collect();
            let (_, _, line_h) = res.fonts.line_metrics(&style.font);
            let (x, mut y) = origin.unwrap_or((rect.left, rect.top + (rect.height() - line_h) / 2.0));
            let wrap = (flags.wordbreak && !flags.singleline).then_some(rect.width().max(1.0));
            let (line, cx) = res.fonts.caret(&before, &style, wrap);
            y += line as f32 * line_h;
            let caret = Rect::new(x + cx, y, x + cx + 1.0, y + line_h);
            out.fill(caret, color.with_alpha(color.a * opacity).to_array(), clip);
        }
    }

    /// A tab window's tabs ([`crate::tab`], `FUN_140178e80`): each one's sprite, then each one's label, the
    /// group member's text.
    #[allow(clippy::too_many_arguments)]
    fn draw_tabs(
        &self,
        id: WindowId,
        w: &Window,
        res: &mut UiResources,
        opacity: f32,
        t: f32,
        clip: &Rect,
        out: &mut DrawList,
    ) {
        let Some((_, rects)) = self.tab_rects(id) else { return };
        let group = self.tab_group(id).unwrap_or_default();
        let alpha = opacity * w.nc_opacity;
        for (&m, r) in group.iter().zip(&rects) {
            let sprite = if m == id { crate::tab::SELECTED_SPRITE } else { crate::tab::UNSELECTED_SPRITE };
            draw_sprite(res, sprite, *r, Color::WHITE, alpha, t, None, clip, out);
        }
        let margins = w.tabs.as_ref().map_or([0.0; 4], |d| d.text_margins);
        let font = res.fonts.table.resolve(&w.font);
        for (&m, r) in group.iter().zip(&rects) {
            let Some(text) = self.get(m).map(|mw| mw.text.as_str()).filter(|s| !s.is_empty()) else { continue };
            let color = if m == id { w.text_color } else { crate::tab::UNSELECTED_TEXT };
            let style = TextStyle { font: font.clone(), color };
            let tr = r.inset(margins[0], margins[1], margins[2], margins[3]);
            draw_text(res, &[(text, &style)], tr, w.flags, alpha, clip, out);
        }
    }

    pub(crate) fn strata_roots(&self) -> impl Iterator<Item = &Vec<WindowId>> {
        self.strata_slice().iter().map(|s| &s.roots)
    }
}

/// A window's template (FUN_1400cf460). With `Border`:
/// - the `SingleBorderFrame` over the window's rect. It is drawn whole only as the window's background, with
///   `UseTemplateBG` and no `ClientFrame`; otherwise only its outer ring;
/// - without one, the eight border pieces (FUN_14010d430);
/// - with `UseTemplateBG`, the `ClientFrame` over the client rect.
///
/// Then, with or without `Border`, the adornments whose flags the window has (FUN_14010bca0). **PROVISIONAL**: one
/// with a `ResizeHandle` belongs above the window sprite, and is drawn below it like the others.
pub(crate) fn draw_template(w: &Window, res: &UiResources, opacity: f32, t: f32, clip: &Rect, out: &mut DrawList) {
    let Some(template) = res.templates.get(&w.template) else { return };
    let (rect, white) = (w.rect, Color::WHITE);
    if w.border {
        let alpha = opacity * w.nc_opacity;
        if let Some(frame) = &template.single_border_frame {
            let hollow = !w.template_bg || template.client_frame.is_some();
            draw_sprite_at(res, frame, rect, white, alpha, t, None, hollow, clip, out, 0);
        } else {
            let [left, top, right, bottom] = res.border_size(template);
            let x = [rect.left, rect.left + left, rect.right - right, rect.right];
            let y = [rect.top, rect.top + top, rect.bottom - bottom, rect.bottom];
            // Column and row of each piece, clockwise from the top left.
            let cells = [(0, 0), (1, 0), (2, 0), (2, 1), (2, 2), (1, 2), (0, 2), (0, 1)];
            for (piece, (c, r)) in template.border_pieces.iter().zip(cells) {
                if let Some(piece) = piece {
                    let dst = Rect::new(x[c], y[r], x[c + 1], y[r + 1]);
                    draw_sprite(res, piece, dst, white, alpha, t, None, clip, out);
                }
            }
        }
        if let Some(frame) = template.client_frame.as_ref().filter(|_| w.template_bg) {
            draw_sprite(res, frame, w.client, white, alpha, t, None, clip, out);
        }
    }
    for a in &template.adornments {
        out.raise(1);
        if !a.sprite.is_empty() && a.flags.iter().all(|f| w.has_flag(f)) {
            draw_sprite(res, &a.sprite, anchor_rect(rect, a.points, a.offsets), white, opacity, t, None, clip, out);
        }
    }
}

/// Draw `name` into `dst`, tinted. `state` selects an AutoButton cell.
#[allow(clippy::too_many_arguments)]
pub fn draw_sprite(
    res: &UiResources,
    name: &str,
    dst: Rect,
    tint: Color,
    alpha: f32,
    t: f32,
    state: Option<ButtonState>,
    clip: &Rect,
    out: &mut DrawList,
) {
    draw_sprite_at(res, name, dst, tint, alpha, t, state, false, clip, out, 0);
}

/// Draw `name` into `dst` as [`draw_sprite`] does, turned clockwise by `angle` (radians) about `pivot`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_turned(
    res: &UiResources,
    name: &str,
    dst: Rect,
    tint: Color,
    alpha: f32,
    t: f32,
    pivot: (f32, f32),
    angle: f32,
    clip: &Rect,
    out: &mut DrawList,
) {
    let outer = out.push_transform(Transform::about(pivot, angle));
    draw_sprite(res, name, dst, tint, alpha, t, None, clip, out);
    out.set_transform(outer);
}

#[allow(clippy::too_many_arguments)]
fn draw_sprite_at(
    res: &UiResources,
    name: &str,
    dst: Rect,
    tint: Color,
    alpha: f32,
    t: f32,
    state: Option<ButtonState>,
    hollow: bool,
    clip: &Rect,
    out: &mut DrawList,
    depth: usize,
) {
    let Some(sprite) = res.sprites.get(name) else {
        return;
    };
    // FUN_1401039e0: a sprite without frames (a Composite) draws each of its layers, in order, into the same
    // rect at the same time.
    if sprite.frames.is_empty() {
        if depth < crate::sprite::MAX_LAYER_DEPTH {
            let skin = state
                .filter(|_| sprite.icon_button)
                .and_then(|s| res.sprites.get(&format!("{name}{}", STATE_NAMES[s as usize])));
            for (i, layer) in skin.as_ref().unwrap_or(&sprite).layers.iter().enumerate() {
                out.raise((i > 0) as i32);
                draw_sprite_at(res, layer, dst, tint, alpha, t, state, hollow, clip, out, depth + 1);
            }
        }
        return;
    }
    let (f, x, y, frame_color) = match state.filter(|_| sprite.button.is_some()) {
        Some(s) => {
            let Some((x, y)) = sprite.button_cell(s) else { return };
            let f = &sprite.frames[0];
            (f, x, y, f.start_color)
        }
        None => {
            let Some((f, progress)) = sprite.frame_progress(t) else { return };
            (f, f.x, f.y, f.color_at(progress))
        }
    };
    let c = tint.tint(frame_color);
    let color = [c.r, c.g, c.b, c.a * alpha];
    for (d, src, tile) in pieces(&x, &y, dst, hollow, f.stretchy, f.mirrored()) {
        out.push_clipped(
            Quad {
                dst: d,
                src,
                tile,
                tex: TexRef::Texture(f.texture.clone()),
                color,
            },
            clip,
        );
    }
}

/// Whether an ActionBarButton paints as a plain button only (`UseBaseButtonArt`, class flag bit 11): its paint
/// (`FUN_1406c7400`) then draws no icon, key or count.
fn uses_base_button_art(w: &Window) -> bool {
    w.attrs.get("UseBaseButtonArt").is_some_and(|v| v.trim() == "1")
}

/// The art an ActionBarButton draws over its icon, loaded by name in `FUN_1406c3de0`: pressed (`+0x798`), its spell being
/// cast (`+0x768`), the global cooldown over (`+0x7c8`), its cast cut short (`+0x7f8`) and its own cooldowns over
/// (`+0x858`).
const PRESSED_OVERLAY: &str = "sprAS_ButtonPress";
const CASTING_OVERLAY: &str = "sprAS_ChannelCast";
const READY_FLASH: &str = "sprAS_ReadyFlash";
const INTERRUPT_FLASH: &str = "sprAS_Interrupt";
const OFF_COOLDOWN_FLASH: &str = "sprAS_OffCooldownFlash";
/// How long each flash shows, in seconds: its value starts here and falls by 1 a second (`FUN_1406c7e60`).
const READY_FLASH_S: f64 = 0.25;
const INTERRUPT_FLASH_S: f64 = 0.5;
const OFF_COOLDOWN_FLASH_S: f64 = 0.5;

/// The colour an ActionBarButton's icon and what lies over it are multiplied by (`FUN_1406c7400`): 0.4 grey on a disabled
/// button (`+0x1c` bit 3, `IsEnabled`); else 1.4 with the mouse over it (bit 7) times 0.4 for a shortcut whose display is
/// darkened.
fn shortcut_tint(enabled: bool, hovered: bool, darkened: bool) -> Color {
    const DARK: f32 = 0.4;
    let (over, dark) = (if hovered { 1.4 } else { 1.0 }, if darkened { DARK } else { 1.0 });
    let v = if enabled { over * dark } else { DARK };
    Color::rgba(v, v, v, 1.0)
}

/// An ActionBarButton's shortcut icon and the art of its state, as its paint (`FUN_1406c7400`) draws them when the
/// button has a shortcut and no `UseBaseButtonArt`: over the content rect (`FUN_1406c5d70`), all in one tint
/// ([`shortcut_tint`]) and saturation, each a step higher than the one before (`spec/rules/action-bar-button.md` §7).
/// `held` is the button held down with the mouse inside, and `now` the tree's clock.
///
/// The rect's scale (the `+0x620` animation) stays 1: nothing in the client moves it from there.
/// **PROVISIONAL**: the soft glow `+0x6a0` of one failure (112, `Target_CannotBe_Moving`) is not drawn.
#[allow(clippy::too_many_arguments)]
fn draw_shortcut_icon(
    w: &Window,
    res: &mut UiResources,
    opacity: f32,
    t: f32,
    (held, hovered): (bool, bool),
    now: f64,
    clip: &Rect,
    out: &mut DrawList,
) {
    if uses_base_button_art(w) {
        return;
    }
    let rect = shaken_rect(w, res, now);
    let state = &w.shortcut_state;
    let tint = shortcut_tint(w.enabled, hovered, state.darkened);
    out.set_saturation(state.saturation);
    draw_sprite(res, &w.shortcut_icon, rect, tint, opacity, t, None, clip, out);
    let mut over = |sprite: &str, tint: Color, t: f32| {
        out.raise(1);
        draw_sprite(res, sprite, rect, tint, opacity, t, None, clip, out);
    };
    if w.enabled && (held || state.pressed) {
        over(PRESSED_OVERLAY, tint, t);
    }
    let flash = |at: Option<f64>, lasts: f64| at.map(|at| now - at).filter(|age| (0.0..lasts).contains(age));
    if state.casting {
        over(CASTING_OVERLAY, tint, t);
    } else if let Some(age) = flash(state.ready_at, READY_FLASH_S) {
        over(READY_FLASH, tint, age as f32);
    }
    if let Some((sprite, colour, rate)) = &state.prompt {
        over(sprite, tint.tint(*colour), t * rate);
    }
    if let Some(age) = flash(state.interrupted_at, INTERRUPT_FLASH_S) {
        over(INTERRUPT_FLASH, tint, age as f32);
    }
    if let Some(age) = flash(state.off_cooldown_at, OFF_COOLDOWN_FLASH_S) {
        over(OFF_COOLDOWN_FLASH, tint, age as f32);
    }
    out.set_saturation(1.0);
}

/// The charges of an ActionBarButton's shortcut and the recharge of the next (`FUN_1406c6db0`): the count in white at the
/// top right (text flags 2) of the content rect less `RightMargin` and `BottomMargin`, in the `CountFontAttribute` font;
/// and while one recharges, over the rect the `RechargeBar` anchors give in the content rect, the empty art and then the
/// full one, cut to the part that is done from the bottom up.
fn draw_shortcut_count(
    w: &Window, res: &mut UiResources, opacity: f32, t: f32, now: f64, clip: &Rect, out: &mut DrawList,
) {
    let state = &w.shortcut_state;
    if state.count.is_empty() || uses_base_button_art(w) {
        return;
    }
    let attr = |k: &str| w.attrs.get(k).map_or("", |v| v.trim());
    let number = |k: &str| attr(k).parse::<f32>().unwrap_or(0.0);
    let content = shaken_rect(w, res, now);
    out.raise(1);
    // The constructor's font for a form that names none.
    let font = Some(attr("CountFontAttribute")).filter(|f| !f.is_empty()).unwrap_or("Thick");
    let style = TextStyle { font: res.fonts.table.resolve(font), color: Color::WHITE };
    let rect =
        Rect { right: content.right - number("RightMargin"), bottom: content.bottom - number("BottomMargin"), ..content };
    let flags = TextFlags { right: true, singleline: true, ..Default::default() };
    draw_text(res, &[(state.count.as_str(), &style)], rect, flags, opacity, clip, out);
    if state.recharge <= 0.0 {
        return;
    }
    let sides = ["L", "T", "R", "B"];
    let points = sides.map(|s| number(&format!("RechargeBar{s}AnchorPoint")));
    let offsets = sides.map(|s| number(&format!("RechargeBar{s}AnchorOffset")));
    let whole =
        Rect::new(content.left.trunc(), content.top.trunc(), content.right.trunc(), content.bottom.trunc());
    let bar = crate::tree::anchor_rect(whole, points, offsets);
    let art = |sprite: &str, colour: &str, default: &str| {
        let sprite = Some(attr(sprite)).filter(|s| !s.is_empty()).unwrap_or("WhiteFill").to_owned();
        let colour = Some(attr(colour)).filter(|c| !c.is_empty()).unwrap_or(default);
        (sprite, res.colors.resolve(colour).unwrap_or(Color::WHITE))
    };
    let (empty, behind) = art("RechargeBarEmptyAttribute", "RechargeBarEmptyColorAttribute", "black");
    let (full, colour) = art("RechargeBarFullAttribute", "RechargeBarFullColorAttribute", "blue");
    out.raise(1);
    draw_sprite(res, &empty, bar, behind, opacity, t, None, clip, out);
    let done = Rect { top: bar.bottom - (1.0 - state.recharge) * bar.height(), ..bar };
    out.raise(1);
    draw_sprite(res, &full, bar, colour, opacity, t, None, &clip.intersect(&done), out);
}

/// The art over an ActionBarButton while the global cooldown runs (`+0x828`, loaded by name in `FUN_1406c3de0`).
const GLOBAL_COOLDOWN_OVERLAY: &str = "sprAS_GCD_OverlayFill";

/// The part of a button's `content` rect the global cooldown's art covers with `gone` (0 to 1) of it over: the rect with
/// its bottom raised by that part of its height, so it shrinks upwards (`FUN_1406c5a40`).
pub(crate) fn global_cooldown_rect(content: Rect, gone: f32) -> Rect {
    Rect { bottom: content.bottom - content.height() * gone, ..content }
}

/// The cooldown of an ActionBarButton's shortcut (`FUN_1406c5d00`, `FUN_1406c5a40`; `spec/rules/action-bar-button.md`
/// §4a), over the content rect while some of it, but not all, is gone (`FUN_1400ce4e0`):
/// - the global one: [`GLOBAL_COOLDOWN_OVERLAY`] in white, stretched over the [part left](global_cooldown_rect);
/// - any other: the icon again in (0.15, 0.15, 0.15, 0.75), unless the button has `UseBaseButtonArt` (class flag bit
///   11), and the time left in white in the font at `+0xc08`, centred both ways (text flags 5).
///
/// There is no radial sweep: the constructor turns the window's off for this class (`+0x1d` bit 4).
///
/// The font at `+0xc08` is `CooldownFontAttribute` (`FUN_1406c98e0`), `CRB_HeaderMedium` without it.
/// **PROVISIONAL**: class flag bit 14, which leaves it out, has no known attribute.
fn draw_shortcut_cooldown(
    w: &Window, res: &mut UiResources, opacity: f32, t: f32, now: f64, clip: &Rect, out: &mut DrawList,
) {
    const TINT: Color = Color::rgba(0.15, 0.15, 0.15, 0.75);
    let cooldown = &w.shortcut_cooldown;
    if !(cooldown.gone > 0.0 && cooldown.gone < 1.0) {
        return;
    }
    let rect = shaken_rect(w, res, now);
    if cooldown.global {
        let rect = global_cooldown_rect(rect, cooldown.gone);
        draw_sprite(res, GLOBAL_COOLDOWN_OVERLAY, rect, Color::WHITE, opacity, t, None, clip, out);
        return;
    }
    if !uses_base_button_art(w) {
        draw_sprite(res, &w.shortcut_icon, rect, TINT, opacity, t, None, clip, out);
    }
    let font = w.attrs.get("CooldownFontAttribute").map(|v| v.trim()).filter(|f| !f.is_empty()).unwrap_or("CRB_HeaderMedium");
    let style = TextStyle { font: res.fonts.table.resolve(font), color: Color::WHITE };
    let flags = TextFlags { center: true, vcenter: true, ..Default::default() };
    draw_text(res, &[(cooldown.text.as_str(), &style)], rect, flags, opacity, clip, out);
}

/// How far the content rect of a button jumps to one side after a refused press, and for how long (`+0x6c0`).
const SHAKE_PX: f32 = 2.0;
const SHAKE_S: f64 = 0.25;

/// How far to the side a button refused at `at` is at `now`: the client changes sides with every frame, here 60 times a
/// second whatever the frame rate.
fn shake(at: Option<f64>, now: f64) -> f32 {
    let Some(age) = at.map(|at| now - at).filter(|age| (0.0..SHAKE_S).contains(age)) else { return 0.0 };
    if (age * 60.0) as u32 % 2 == 0 { -SHAKE_PX } else { SHAKE_PX }
}

/// The content rect of [`shortcut_rects`] where a [`shake`] has it.
fn shaken_rect(w: &Window, res: &mut UiResources, now: f64) -> Rect {
    let (rect, _) = shortcut_rects(w, res);
    let by = shake(w.shortcut_state.refused_at, now);
    Rect { left: rect.left + by, right: rect.right + by, ..rect }
}

/// An ActionBarButton's content rect (`FUN_1406c5d70`) and, with `DrawShortcutBottom`, the line its hotkey is written
/// in with the hotkey's font.
///
/// The content rect is the client rect (`+0x2cc..+0x2d8`), its bottom raised by the hotkey font's line height
/// (font `+0x5c`) with `DrawShortcutBottom` (class flag bit 13): the long hotkey font (`+0xbf0`) for a hotkey text
/// (`+0x5e8`) longer than one character, else the short one (`+0xbf8`). The hotkey's line (`FUN_1406c5f80`) spans the
/// client rect's bottom, always as high as the long font's line. A form that names a font none has the constructor's
/// (`FUN_1406c3de0`), as the recall button's.
fn shortcut_rects(w: &Window, res: &mut UiResources) -> (Rect, Option<(Rect, FontDef)>) {
    let attr = |k: &str| w.attrs.get(k).map_or("", |v| v.trim());
    let long = w.shortcut_hotkey.chars().nth(1).is_some();
    let font = |k: &str| Some(attr(k)).filter(|f| !f.is_empty()).unwrap_or("CRB_Pixel_O").to_owned();
    let mut content = w.client;
    if attr("DrawShortcutBottom") != "1" {
        return (content, None);
    }
    let def = res.fonts.table.resolve(&font(if long { "LongHotkeyFontAttribute" } else { "ShortHotkeyFontAttribute" }));
    content.bottom -= res.fonts.line_metrics(&def).2;
    let mut strip = w.client;
    let long_def = res.fonts.table.resolve(&font("LongHotkeyFontAttribute"));
    strip.top = strip.bottom - res.fonts.line_metrics(&long_def).2;
    (content, Some((strip, def)))
}

/// The key of an ActionBarButton's shortcut, as [`shortcut_label`] places it: centred (text flags 1), and squeezed
/// horizontally into the line when it is wider (`FUN_1406c5f80`). A mouse button is a sprite, by itself or after the
/// text of its modifiers.
fn draw_shortcut_hotkey(w: &Window, res: &mut UiResources, opacity: f32, t: f32, clip: &Rect, out: &mut DrawList) {
    let Some((line, style)) = shortcut_label(w, res) else { return };
    if let Some(sprites) = &w.shortcut_pad {
        // The form lays a shadow over the button's lower part, in a layer of its own, so this waits for the form's end.
        let pictures = sprites.iter().cloned().zip(pad_rects(line, sprites.len())).collect();
        out.pad_keys.push(PadKey { pictures, color: style.color, opacity, clip: *clip });
        return;
    }
    let runs = [(w.shortcut_hotkey.as_str(), &style)];
    let text = if w.shortcut_hotkey.is_empty() { 0.0 } else { res.fonts.layout(&runs, None).width };
    let sprite = w.shortcut_mouse_key.map(|names| names[usize::from(style.color != Color::WHITE)]);
    let size = sprite.map(|name| res.sprites.cell_size(name).unwrap_or_default());
    let (rect, mouse) = hotkey_rects(line, text, size);
    if text > 0.0 {
        draw_hotkey_text(&runs, (rect, text), size.map_or(0.0, |s| s.0 + 1.0), res, opacity, clip, out);
    }
    if let (Some(name), Some(at)) = (sprite, mouse) {
        draw_sprite(res, name, at, Color::WHITE, opacity, t, None, clip, out);
    }
}

/// The pictures of the controller's buttons of the form that has just been drawn, over all of it.
fn draw_pad_keys(res: &UiResources, out: &mut DrawList) {
    if out.pad_keys.is_empty() {
        return;
    }
    let depth = out.depth();
    out.new_layer();
    for key in std::mem::take(&mut out.pad_keys) {
        for (name, at) in &key.pictures {
            draw_sprite(res, name, *at, key.color, key.opacity, 0.0, None, &key.clip, out);
        }
    }
    out.set_depth(depth);
}

/// Where the pictures of `n` controller buttons go in place of a text in `rect`, which is often a box for one letter: as
/// large as can be read, over the box's edges where it is smaller.
///
/// **DELIBERATE DEVIATION**: the client has no controllers (`docs/CONTROLLER.md`).
fn pad_text_rects(rect: Rect, flags: TextFlags, n: usize) -> Vec<Rect> {
    // Two are smaller, and one above the other in a box too narrow for them, as what has a key often stands beside another.
    let side: f32 = if n > 1 { 32.0 } else { 36.0 };
    // The pictures have a margin of their own.
    let step = (side * 0.85).round();
    let more = step * n.saturating_sub(1) as f32;
    if more > 0.0 && rect.width() < side + more {
        let left = ((rect.left + rect.right - side) * 0.5).round();
        // The first where one alone would be, so that it clears what is above the box.
        let top = ((rect.top + rect.bottom - side) * 0.5).round();
        return (0..n).map(|i| top + step * i as f32).map(|y| Rect::new(left, y, left + side, y + side)).collect();
    }
    let (spare_x, spare_y) = (rect.width() - side - more, rect.height() - side);
    // What does not fit goes over both edges alike.
    let left = if flags.center || spare_x < 0.0 { spare_x * 0.5 } else if flags.right { spare_x } else { 0.0 };
    let top = if flags.vcenter || spare_y < 0.0 { spare_y * 0.5 } else if flags.bottom { spare_y } else { 0.0 };
    let (left, top) = ((rect.left + left).round(), (rect.top + top).round());
    (0..n).map(|i| left + step * i as f32).map(|x| Rect::new(x, top, x + side, top + side)).collect()
}

/// Where the pictures of `n` controller buttons go: side by side in the middle of the key's `line`, higher than it and up
/// over the icon from its lower edge, as the line is too low to tell them apart in.
///
/// **DELIBERATE DEVIATION**: the client has no controllers (`docs/CONTROLLER.md`).
fn pad_rects(line: Rect, n: usize) -> impl Iterator<Item = Rect> {
    const SIDE: f32 = 20.0;
    // The pictures have a margin of their own.
    const STEP: f32 = 17.0;
    let side = SIDE.max(line.height());
    let step = STEP * side / SIDE;
    let left = ((line.left + line.right - side - step * n.saturating_sub(1) as f32) * 0.5).trunc();
    (0..n).map(move |i| {
        let left = left + step * i as f32;
        Rect::new(left, line.bottom - side, left + side, line.bottom)
    })
}

/// Where the text of a key `text` wide goes in its `line`, and the mouse sprite of `size` after it (`0x1406c63f9` to
/// `0x1406c692f`): the text is moved left by half the sprite and a pixel; the sprite starts a pixel after it, or without a
/// text is centred. It is centred over the line's height too, but reaches down to the line's end.
fn hotkey_rects(line: Rect, text: f32, size: Option<(f32, f32)>) -> (Rect, Option<Rect>) {
    let Some((width, height)) = size else { return (line, None) };
    let shift = ((width + 1.0) * 0.5).trunc();
    let rect = Rect { left: line.left - shift, right: line.right - shift, ..line };
    let top = line.top + ((line.height() - height) * 0.5).trunc();
    let at = if text > 0.0 {
        let left = (rect.left + (rect.width() - text) * 0.5 + text + 1.0).trunc();
        Rect { left, right: left + width, top, bottom: line.bottom }
    } else {
        let margin = ((line.width() - width) * 0.5).trunc();
        Rect { left: line.left + margin, right: line.right - margin, top, bottom: line.bottom }
    };
    (rect, Some(at))
}

/// A key's text, `width` wide, centred in `rect`, or with what comes after it (`more`) squeezed into it.
fn draw_hotkey_text(
    runs: &[(&str, &TextStyle)], (rect, width): (Rect, f32), more: f32, res: &mut UiResources, opacity: f32, clip: &Rect,
    out: &mut DrawList,
) {
    let flags = TextFlags { center: true, singleline: true, ..Default::default() };
    let whole = width + more;
    if whole <= rect.width() {
        draw_text(res, runs, rect, flags, opacity, clip, out);
        return;
    }
    // Drawn in the line widened to the text, then scaled back into it.
    let scale = rect.width() / whole;
    let wide = Rect::new(rect.left, rect.top, rect.left + width, rect.bottom);
    let mut text = DrawList::default();
    draw_text(res, runs, wide, flags, opacity, &Rect::new(f32::MIN, f32::MIN, f32::MAX, f32::MAX), &mut text);
    out.set_pass(Pass::Text);
    for q in squeeze(text.quads, rect.left, scale) {
        out.push_clipped(q, clip);
    }
    out.set_pass(Pass::Sprite);
}

/// `quads` scaled horizontally by `scale` about `left`.
fn squeeze(quads: Vec<Quad>, left: f32, scale: f32) -> impl Iterator<Item = Quad> {
    quads.into_iter().map(move |mut q| {
        q.dst.left = left + (q.dst.left - left) * scale;
        q.dst.right = left + (q.dst.right - left) * scale;
        q
    })
}

/// Where an ActionBarButton writes its shortcut's key, and how. `FUN_1406c6db0` has `FUN_1406c5f80` write it when the
/// button has an input action (`FUN_1406c69b0`) and class flag bit 2 or 13 (`DrawShortcutBottom`); the paint of a
/// `UseBaseButtonArt` button returns before that (`spec/rules/action-bar-button.md`).
///
/// It is written in the window's text colour, which the frame update takes from the shortcut's display: white after
/// each refresh (`FUN_1405c8ec0`), red while the shortcut cannot be used (`FUN_1405c8130`, for any failure of the cast
/// check) and on a disabled button.
///
/// **PROVISIONAL**: without `DrawShortcutBottom` the client writes the key at the content rect's top left, moved by
/// `LeftMargin` and `TopMargin` (`+0xc10`, `+0xc14`); no stock form does, so it is not drawn then, nor on a button that
/// names no hotkey font.
fn shortcut_label(w: &Window, res: &mut UiResources) -> Option<(Rect, TextStyle)> {
    const UNUSABLE: Color = Color::rgba(0.8, 0.0, 0.0, 1.0);
    let key = !w.shortcut_hotkey.is_empty() || w.shortcut_mouse_key.is_some() || w.shortcut_pad.is_some();
    if !key || uses_base_button_art(w) {
        return None;
    }
    let (strip, font) = shortcut_rects(w, res).1?;
    let red = w.shortcut_state.refused || !w.enabled;
    Some((strip, TextStyle { font, color: if red { UNUSABLE } else { Color::WHITE } }))
}

/// Where a `DrawAsCheckbox` button's box and label go: the box keeps its cell size, at the left (or right) edge,
/// vertically centred, and the label starts at its edge, before the button's text margin.
fn checkbox_rects(b: &ButtonData, rect: Rect, client: Rect, (cw, ch): (f32, f32)) -> (Rect, Rect) {
    let top = rect.top + (rect.height() - ch) / 2.0;
    if b.checkbox_right {
        let left = rect.right - cw;
        (Rect::new(left, top, rect.right, top + ch), Rect::new(client.left, client.top, left, client.bottom))
    } else {
        let right = rect.left + cw;
        (Rect::new(rect.left, top, right, top + ch), Rect::new(right, client.top, client.right, client.bottom))
    }
}

/// The colour of a window's text where the text names none (`spec/rules/ui-controls.md` §2, §5): a button's for its
/// state, but the window's `TextColor` beside a check box, and white in an MLWindow's document.
fn default_text_color(w: &Window, state: Option<ButtonState>) -> Color {
    match (&w.button, state) {
        (Some(b), Some(s)) if !b.draw_as_checkbox => b.text_colors[s as usize].unwrap_or(w.text_color),
        _ if w.ml_document => Color::WHITE,
        _ => w.text_color,
    }
}

/// The side of a `CashWindow`'s coin (`DAT_140c46108`).
pub const COIN_SIZE: f32 = 16.0;
/// What each denomination takes beside its count and coin (`FUN_140506750`).
pub const COIN_GAP: f32 = 2.0;

/// The width a `CashWindow` gives one count in `font` (`FUN_140506750`). **PROVISIONAL**: the measured width rounded
/// up plus one (the client measures a rect and takes right - left + 1).
pub fn cash_count_width(res: &mut UiResources, count: u64, font: &str) -> f32 {
    res.fonts.measure(&count.to_string(), font).0.ceil() + 1.0
}

/// A `CashWindow`'s amounts: each denomination as its count, its 16-pixel coin and a 2-pixel gap, in the client rect,
/// aligned across by `DT_RIGHT` / `DT_CENTER` and always centred vertically (the real client's Holo-Wardrobe prices
/// are, without `DT_VCENTER`).
///
/// The client's paint (`FUN_140506b20`) draws the amounts in place of the window's text: a form's `Text` (the Death
/// window's `CRB_Free`) never shows.
///
/// **PROVISIONAL**: the parts and their widths are those of `FUN_140506750`, whose drawing was not read; the order
/// within a denomination, the gap after the coin and the vertical place are from captures of the real client (its bag bar counters' coin ends 2 pixels short of the `DT_RIGHT` window). Two amounts are drawn first then second,
/// a space and a pixel apart (`FUN_140508000`'s spacer).
fn draw_cash(w: &Window, c: &CashData, res: &mut UiResources, opacity: f32, t: f32, clip: &Rect, out: &mut DrawList) {
    if c.coins.iter().all(Vec::is_empty) {
        return;
    }
    let font = res.fonts.table.resolve(&w.font);
    let spacer = res.fonts.space_width(&font).floor() + 1.0;
    let mut total = 0.0;
    let mut amounts = Vec::new();
    for coins in c.coins.iter().filter(|a| !a.is_empty()) {
        if !amounts.is_empty() {
            total += spacer;
        }
        let widths: Vec<f32> = coins.iter().map(|coin| cash_count_width(res, coin.count, &w.font)).collect();
        total += widths.iter().map(|tw| tw + COIN_SIZE + COIN_GAP).sum::<f32>();
        amounts.push((coins, widths));
    }
    let rect = w.client;
    let mut x = if w.flags.right {
        rect.right - total
    } else if w.flags.center {
        (rect.left + (rect.width() - total) / 2.0).round()
    } else {
        rect.left
    };
    let icon_top = rect.top + ((rect.height() - COIN_SIZE) / 2.0).floor();
    let style = TextStyle { font: res.fonts.table.resolve(&w.font), color: w.text_color };
    let flags = TextFlags { vcenter: true, ..Default::default() };
    for (i, (coins, widths)) in amounts.into_iter().enumerate() {
        if i > 0 {
            x += spacer;
        }
        for (coin, tw) in coins.iter().zip(widths) {
            let count = coin.count.to_string();
            draw_text(res, &[(&count, &style)], Rect::new(x, rect.top, x + tw, rect.bottom), flags, opacity, clip, out);
            x += tw;
            let icon = Rect::new(x, icon_top, x + COIN_SIZE, icon_top + COIN_SIZE);
            draw_sprite(res, &coin.sprite, icon, Color::WHITE, opacity, t, None, clip, out);
            x += COIN_SIZE + COIN_GAP;
        }
    }
}

/// A Grid's header and rows (see [`crate::grid`]).
fn draw_grid(w: &Window, g: &GridData, res: &mut UiResources, opacity: f32, t: f32, clip: &Rect, out: &mut DrawList) {
    let client = w.client;
    let scroll = w.scroll_offset();
    // FUN_140160a20: each header cell spans its column and the MergeLeft
    // columns after it; HeaderBG in its Normal state, then the column's
    // image and title, inset 4 by 2, vertically centred.
    if g.header_row {
        let header_clip = Rect::new(client.left, client.top, client.right, client.top + g.header_height).intersect(clip);
        let font = res.fonts.table.resolve(&g.header_font);
        let mut c = 0;
        while c < g.columns.len() {
            let left = g.col_left(c, client, scroll.0);
            let mut right = left + g.col_w(c, client);
            let mut next = c + 1;
            while next < g.columns.len() && g.columns[next].merge_left {
                right += g.col_w(next, client);
                next += 1;
            }
            let cell = Rect::new(left, client.top, right, client.top + g.header_height);
            if !g.header_bg.is_empty() {
                let state = Some(ButtonState::Normal);
                draw_sprite(res, &g.header_bg, cell, Color::WHITE, opacity, t, state, &header_clip, out);
            }
            let col = &g.columns[c];
            let style = TextStyle { font: font.clone(), color: col.text_color.unwrap_or(Color::WHITE) };
            let flags = TextFlags { vcenter: true, ..Default::default() };
            let mut inner = cell.inset(4.0, 2.0, 4.0, 2.0);
            if g.sort_column == Some(c) {
                let name = SORT_ARROWS[usize::from(!g.sort_ascending)];
                if let Some(arrow) = sort_arrow(inner, sprite_size(res, name), g.image_text_spacing) {
                    draw_sprite(res, name, arrow, Color::WHITE, opacity, t, None, &header_clip, out);
                    inner.right = arrow.left;
                }
            }
            grid_content(res, inner, &col.image, Color::WHITE, &col.title, &style, flags, g, opacity, t, &header_clip, out);
            c = next;
        }
    }
    // FUN_1401618e0: the rows below the header, clipped to it.
    let rows_clip = g.rows_clip(client).intersect(clip);
    if rows_clip.is_empty() {
        return;
    }
    let font = res.fonts.table.resolve(&w.font);
    let mut top = g.row_top(0, client, scroll.1);
    for (r, row) in g.rows.iter().enumerate() {
        let h = g.row_h(r);
        if top > rows_clip.bottom {
            break;
        }
        if top + h > rows_clip.top {
            // With SelectWholeRow one skin spans the row; otherwise each cell
            // has its own (FUN_1401610d0).
            if g.select_whole_row {
                let s = g.state(r, 0);
                let rect = Rect::new(client.left, top, client.right, top + h);
                let tint = g.cell_bg_colors[s as usize];
                draw_sprite(res, &g.cell_bg, rect, tint, opacity, t, Some(s), &rows_clip, out);
            }
            for (c, cell) in row.cells.iter().enumerate().take(g.columns.len()) {
                let rect = g.cell_rect(r, c, client, scroll);
                if !g.select_whole_row {
                    let s = g.state(r, c);
                    let tint = g.cell_bg_colors[s as usize];
                    draw_sprite(res, &g.cell_bg, rect, tint, opacity, t, Some(s), &rows_clip, out);
                }
                let mut inner = rect.inset(g.horz_cell_margin, g.vert_row_margin, g.horz_cell_margin, g.vert_row_margin);
                if c == 0 {
                    inner.left += g.horz_row_margin;
                }
                let col = &g.columns[c];
                let style = TextStyle { font: font.clone(), color: g.text_color(r, c) };
                let image_color = cell.image_color.unwrap_or(Color::WHITE);
                let (text, image) = (&cell.text, &cell.image);
                let left = grid_content(res, inner, image, image_color, text, &style, col.flags, g, opacity, t, &rows_clip, out);
                if !cell.doc.is_empty() {
                    cell_doc(res, left, &cell.doc, &w.font, style.color, opacity, &rows_clip, out);
                }
            }
        }
        top += h;
    }
}

/// A grid cell's image and text (FUN_1401606f0): the image fitted at the
/// left (FUN_140160560), then the text after it and `ImageTextSpacing`, in what is left of the cell's rect: the
/// client hands the text that rect and then measures whether it was cut short. So a column no wider than its image
/// shows no text (the 30 pixel status column of the Options' addon list, whose "Off" and "On" are for sorting).
#[allow(clippy::too_many_arguments)]
fn grid_content(
    res: &mut UiResources,
    rect: Rect,
    image: &str,
    image_color: Color,
    text: &str,
    style: &TextStyle,
    flags: TextFlags,
    g: &GridData,
    opacity: f32,
    t: f32,
    clip: &Rect,
    out: &mut DrawList,
) -> Rect {
    let mut text_rect = rect;
    let fitted = (!image.is_empty())
        .then(|| sprite_size(res, image))
        .and_then(|size| fit_image(rect, size, g.image_text_spacing));
    if let Some(r) = fitted {
        draw_sprite(res, image, r, image_color, opacity, t, None, clip, out);
        text_rect.left = r.right;
    }
    text_rect.left += g.image_text_spacing;
    if !text.is_empty() {
        // Cut at the cell's sides only: its margins above and below are not where a line of text ends.
        let clip = Rect::new(clip.left.max(text_rect.left), clip.top, clip.right.min(text_rect.right), clip.bottom);
        if !clip.is_empty() {
            draw_text(res, &[(text, style)], text_rect, flags, opacity, &clip, out);
        }
    }
    text_rect
}

/// A grid cell's AML in the rect its text would have, cut at the cell's sides like the text. It is centred up and
/// down whether or not the column has `DT_VCENTER`: the real client's guild news (a column with it) and roster (without)
/// both are (looked at on 2026-12-29). **PROVISIONAL**: the client's drawing of it was not read.
#[allow(clippy::too_many_arguments)]
fn cell_doc(
    res: &mut UiResources,
    rect: Rect,
    doc: &[crate::aml::Paragraph],
    font: &str,
    color: Color,
    opacity: f32,
    clip: &Rect,
    out: &mut DrawList,
) {
    let clip = Rect::new(clip.left.max(rect.left), clip.top, clip.right.min(rect.right), clip.bottom);
    if clip.is_empty() {
        return;
    }
    let rect = whole(rect);
    let layouts = layout_aml(res, doc, font, color, rect.width());
    let height: f32 = layouts.iter().map(|(l, _)| l.height).sum();
    let rect = rect.translate(0.0, ((rect.height() - height) / 2.0).floor());
    draw_lines(res, &layouts, rect, opacity, 0.0, &clip, out);
}

/// Lay out runs in `rect` with `flags` and draw them. Returns the top-left of
/// the first line (for carets), if anything was laid out.
pub fn draw_text(
    res: &mut UiResources,
    runs: &[(&str, &TextStyle)],
    rect: Rect,
    flags: TextFlags,
    opacity: f32,
    clip: &Rect,
    out: &mut DrawList,
) -> Option<(f32, f32)> {
    let rect = whole(rect);
    let wrap = (flags.wordbreak && !flags.singleline).then_some(rect.width().max(1.0));
    // With DT_SINGLELINE a `\n` breaks no line, and takes no width like any control character.
    let joined: Vec<(String, &TextStyle)> = if flags.singleline && runs.iter().any(|(t, _)| t.contains('\n')) {
        runs.iter().map(|&(t, s)| (t.replace('\n', "\r"), s)).collect()
    } else {
        Vec::new()
    };
    let joined: Vec<(&str, &TextStyle)> = joined.iter().map(|(t, s)| (t.as_str(), *s)).collect();
    let runs = if joined.is_empty() { runs } else { &joined };
    let layout = match *runs {
        [(text, style)] => res.fonts.layout_text(text, style, wrap),
        _ => std::rc::Rc::new(res.fonts.layout(runs, wrap)),
    };
    let align = if flags.center {
        Align::Center
    } else if flags.right {
        Align::Right
    } else {
        Align::Left
    };
    let top = if flags.vcenter {
        snap(rect.top + (rect.height() - layout.height) / 2.0)
    } else if flags.bottom {
        rect.bottom - layout.height
    } else {
        rect.top
    };
    emit_layout(&layout, rect, top, align, opacity, clip, out);
    let first_x = line_x(&layout, 0, rect, align);
    Some((first_x, top))
}

/// The whole pixel text placed at `v` lands on: halves go up, as measured on the real client.
fn snap(v: f32) -> f32 {
    (v + 0.5).floor()
}

/// A window's rect as its text sees it: the client keeps window rects in whole pixels, and measured on the real
/// client the fraction ours can have is cut off.
fn whole(rect: Rect) -> Rect {
    Rect::new(rect.left.floor(), rect.top.floor(), rect.right.floor(), rect.bottom.floor())
}

/// Where a line starts: the block, as wide as the widest line, is aligned in the rect, and the line in the block
/// (`FUN_1402b98b0`, `FUN_1402ba770`).
pub(crate) fn line_x(layout: &Layout, line: usize, rect: Rect, align: Align) -> f32 {
    let w = layout.line_widths.get(line).copied().unwrap_or(0.0);
    match align {
        Align::Left => rect.left,
        Align::Center => {
            let block = rect.left + (rect.width() - layout.width) / 2.0;
            snap(block + ((layout.width - w) * 0.5 + 0.5).floor())
        }
        Align::Right => rect.right - w,
    }
}

pub(crate) fn emit_layout(
    layout: &Layout,
    rect: Rect,
    top: f32,
    align: Align,
    opacity: f32,
    clip: &Rect,
    out: &mut DrawList,
) {
    for g in &layout.glyphs {
        let gw = g.glyph;
        // The texels of a scaled UI's glyphs are smaller or larger than its units.
        let (left, above, w, h) = (gw.left / gw.scale, gw.top / gw.scale, f32::from(gw.w) / gw.scale, f32::from(gw.h) / gw.scale);
        let (x, y) = (line_x(layout, g.line, rect, align) + g.x, top + g.baseline);
        let (x, y) = if gw.scale == 1.0 { ((x + left).round(), (y - above).round()) } else { (x.round() + left, y.round() - above) };
        let dst = Rect::new(x, y, x + w, y + h);
        let src = Rect::new(gw.x as f32, gw.y as f32, (gw.x + gw.w) as f32, (gw.y + gw.h) as f32);
        let a = g.color.a * opacity;
        let quad = |out: &mut DrawList, pass: Pass, dx: f32, dy: f32, color: [f32; 4]| {
            out.set_pass(pass);
            out.push_clipped(
                Quad {
                    dst: dst.translate(dx, dy),
                    src,
                    tile: None,
                    tex: TexRef::Glyphs,
                    color,
                },
                clip,
            )
        };
        if let Some((x, y)) = g.glyph.ring.filter(|_| g.outline && a >= 1.0 && out.is_plain()) {
            // The eight below at once.
            out.set_pass(Pass::Shadow);
            let (w, h) = (f32::from(gw.w) + 2.0, f32::from(gw.h) + 2.0);
            let (x, y) = (f32::from(x), f32::from(y));
            out.push_clipped(
                Quad {
                    // A texel wider and higher on each side.
                    dst: Rect::new(dst.left - 1.0 / gw.scale, dst.top - 1.0 / gw.scale, dst.right + 1.0 / gw.scale, dst.bottom + 1.0 / gw.scale),
                    src: Rect::new(x, y, x + w, y + h),
                    tile: None,
                    tex: TexRef::Glyphs,
                    color: [0.0, 0.0, 0.0, 1.0],
                },
                clip,
            );
        } else if g.outline {
            // Three of the copies lie over each other along an edge: together they are as opaque as the text, so that
            // fading text does not fade to black. **PROVISIONAL**: how the client fades an outline is not read.
            let each = 1.0 - (1.0 - a.clamp(0.0, 1.0)).cbrt();
            for (dx, dy) in [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)] {
                quad(out, Pass::Shadow, dx, dy, [0.0, 0.0, 0.0, each]);
            }
        } else if g.shadow {
            quad(out, Pass::Shadow, 1.0, 1.0, [0.0, 0.0, 0.0, a * 0.8]);
        }
        quad(out, Pass::Text, 0.0, 0.0, [g.color.r, g.color.g, g.color.b, a]);
    }
    out.set_pass(Pass::Sprite);
}

/// What an AML line takes beyond the same text in other windows, across and down. **PROVISIONAL**: measured at 13
/// pixels (18 high against 17, and a line as wide as the window wraps); the client's document layout is not read yet
/// (`spec/rules/text-layout.md` §6).
const AML_LINE_SPACING: f32 = 1.0;

/// Draw AML paragraphs from the rect's top down, each with its own alignment. The client places the document at the
/// client rect's corner (`FUN_140116a00`), whatever `DT_VCENTER` or `DT_BOTTOM` say.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_lines(
    res: &UiResources,
    layouts: &[(Layout, Align)],
    rect: Rect,
    opacity: f32,
    t: f32,
    clip: &Rect,
    out: &mut DrawList,
) {
    let mut top = rect.top;
    for (layout, align) in layouts {
        emit_layout(layout, rect, top, *align, opacity, clip, out);
        for image in &layout.images {
            // `0x14013dfd0`: from the top of the line, a sprite lower than its box in the middle of it.
            let (width, height) = image.size;
            let lower = res.sprites.largest_cell(&image.sprite).map_or(0.0, |(_, h)| ((height - h) * 0.5).max(0.0));
            let (x, y) = (line_x(layout, image.line, rect, *align) + image.x, top + image.top);
            let r = Rect::new(x, y + lower, x + width, y + height);
            draw_sprite(res, &image.sprite, r, Color::WHITE, opacity, t, None, clip, out);
        }
        top += layout.height;
    }
}

/// Leaves out of an MLWindow's lines what `BeginDoogie` has not got to when it is `width` pixels along them, one line
/// after the other (`FUN_140141820`; a run of text or an image is as long as it is wide, `0x14013d860`, `0x14013dfc0`).
/// **PROVISIONAL**: a character shows once its whole width is passed, as an image does (`0x14013dfde`); the function that
/// counts the characters up to a place in the text is not read.
fn typed_so_far(layouts: &mut [(Layout, Align)], mut width: f32) {
    for (layout, _) in layouts {
        let left: Vec<f32> = layout
            .line_widths
            .iter()
            .map(|w| {
                let left = width;
                width -= w;
                left
            })
            .collect();
        let shown = |line: usize, end: f32| left.get(line).is_some_and(|&left| end <= left);
        layout.glyphs.retain(|g| shown(g.line, g.x + g.glyph.advance));
        layout.images.retain(|i| shown(i.line, i.x + i.size.0));
    }
}

/// Lay out AML for a given width (also used for `SetHeightToContentHeight`).
pub fn layout_aml(
    res: &mut UiResources,
    doc: &[crate::aml::Paragraph],
    default_font: &str,
    default_color: Color,
    width: f32,
) -> Vec<(Layout, Align)> {
    layout_paragraphs(res, doc, default_font, width, |res, _, r| {
        r.color.as_deref().and_then(|c| res.colors.resolve(c)).unwrap_or(default_color)
    })
}

/// The text or image of `w`'s document under the point `(x, y)` of the screen (`FUN_140141b00`).
pub fn run_at(res: &mut UiResources, w: &Window, x: f32, y: f32) -> Option<Run> {
    let doc = w.ml.as_ref()?;
    if !w.client.contains(x, y) {
        return None;
    }
    let rect = whole(w.client.translate(-w.scroll_offset().0, -w.scroll_offset().1));
    // The glyphs are laid out in the number of their run for a colour, to tell whose they are.
    let layouts = layout_paragraphs(res, doc, &w.font, rect.width(), |_, run, _| Color::rgba(run as f32, 0.0, 0.0, 1.0));
    let mut top = rect.top;
    for (p, (layout, align)) in doc.iter().zip(&layouts) {
        let of_image = |i: &crate::font::PlacedImage| {
            let (left, up) = (line_x(layout, i.line, rect, *align) + i.x, top + i.top);
            Rect::new(left, up, left + i.size.0, up + i.size.1).contains(x, y)
        };
        if let Some(i) = layout.images.iter().find(|i| of_image(i)) {
            return p.runs.get(i.run).cloned();
        }
        for (run, r) in p.runs.iter().enumerate().filter(|(_, r)| r.image.is_none()) {
            let font = res.fonts.table.resolve(r.font.as_deref().unwrap_or(&w.font));
            let (ascent, _, height) = res.fonts.line_metrics(&font);
            let on_line = |line: usize| {
                let left = line_x(layout, line, rect, *align);
                let mut glyphs = layout.glyphs.iter().filter(|g| g.line == line && g.color.r == run as f32);
                let first = glyphs.next()?;
                let last = glyphs.next_back().unwrap_or(first);
                let up = top + first.baseline - ascent;
                Some(Rect::new(left + first.x, up, left + last.x + last.glyph.advance, up + height))
            };
            if (0..layout.line_widths.len()).filter_map(on_line).any(|r| r.contains(x, y)) {
                return Some(r.clone());
            }
        }
        top += layout.height;
    }
    None
}

/// [`layout_aml`] with each run in the colour `color` gives it.
fn layout_paragraphs(
    res: &mut UiResources,
    doc: &[crate::aml::Paragraph],
    default_font: &str,
    width: f32,
    color: impl Fn(&UiResources, usize, &crate::aml::Run) -> Color,
) -> Vec<(Layout, Align)> {
    doc.iter()
        .map(|p| {
            let styles: Vec<TextStyle> = p
                .runs
                .iter()
                .enumerate()
                .map(|(i, r)| TextStyle {
                    font: res.fonts.table.resolve(r.font.as_deref().unwrap_or(default_font)),
                    color: color(res, i, r),
                })
                .collect();
            let runs: Vec<(&str, &TextStyle)> = p
                .runs
                .iter()
                .zip(&styles)
                .map(|(r, s)| (r.text.as_str(), s))
                .collect();
            let images: Vec<Option<(&str, (f32, f32))>> = p
                .runs
                .iter()
                .map(|r| {
                    let image = r.image.as_ref()?;
                    let size = image.size.or_else(|| res.sprites.largest_cell(&image.sprite));
                    Some((image.sprite.as_str(), size.unwrap_or_default()))
                })
                .collect();
            let width = Some((width - AML_LINE_SPACING).max(1.0));
            let mut layout = res.fonts.layout_spaced(&runs, &images, width, AML_LINE_SPACING);
            // An empty line (`<BR/>`) is as high as one of the document's font, and what a `</P>` ends is at least as high as
            // one of the font there.
            let end = p.end.as_ref().map(|f| f.as_deref().unwrap_or(default_font));
            if let Some(font) = end.or(runs.is_empty().then_some(default_font)) {
                let def = res.fonts.table.resolve(font);
                let least = res.fonts.line_metrics(&def).2 + AML_LINE_SPACING;
                layout.height += (least - layout.last_line_height).max(0.0);
            }
            (layout, p.align)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::FormDoc;
    use crate::tree::Parent;

    #[test]
    fn a_refused_button_shakes_for_a_quarter_second() {
        assert_eq!(shake(None, 5.0), 0.0);
        assert_eq!([5.0, 5.02, 5.04].map(|now| shake(Some(5.0), now)), [-2.0, 2.0, -2.0]);
        assert_eq!([4.9, 5.25, 9.0].map(|now| shake(Some(5.0), now)), [0.0; 3]);
    }

    #[test]
    fn a_controllers_buttons_go_over_the_box_of_a_key() {
        let flags = TextFlags { center: true, vcenter: true, ..Default::default() };
        // The loot prompt's box.
        let key = Rect::new(100.0, 50.0, 119.0, 68.0);
        assert_eq!(pad_text_rects(key, flags, 1), [Rect::new(92.0, 41.0, 128.0, 77.0)]);
        let two = pad_text_rects(key, flags, 2);
        assert_eq!(two, [Rect::new(94.0, 43.0, 126.0, 75.0), Rect::new(94.0, 70.0, 126.0, 102.0)], "above each other");
        // With room it goes where the text would.
        let row = Rect::new(0.0, 0.0, 200.0, 40.0);
        assert_eq!(pad_text_rects(row, TextFlags::default(), 1), [Rect::new(0.0, 0.0, 36.0, 36.0)]);
        assert_eq!(pad_text_rects(row, TextFlags::default(), 2)[1], Rect::new(27.0, 0.0, 59.0, 32.0));
    }

    /// The Stun Breakout prompt's buttons: a letter beside the text margin, which a disabled one hides.
    #[test]
    fn a_controllers_button_is_hidden_and_placed_as_the_text_is() {
        let mut res = UiResources::empty();
        let sheet = r#"<Sprites><Sprite Name="Up"><Frame Texture="up.tga" x0="0" x1="0" x2="36" x3="36" x4="36" x5="36" y0="0" y1="0" y2="36" y3="36" y4="36" y5="36" Stretchy="1"/></Sprite></Sprites>"#;
        res.sprites.load_sheet("Pad", sheet, &res.colors.clone()).unwrap();
        res.fonts.set_symbol('\u{e000}', "pad.ttf", 'u', "Pad:Up".into());
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="P" RAnchorOffset="200" BAnchorOffset="100">
                <Control Class="Button" Name="B" Text="&#xE000;" DT_VCENTER="1" ButtonTextXMargin="17" NormalTextColor="white" DisabledTextColor="00ffffff" LAnchorOffset="50" RAnchorOffset="200" BAnchorOffset="36"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        let p = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        let b = tree.find_child(p, "B").unwrap();
        let mut shown = |enabled| {
            tree.get_mut(b).unwrap().enabled = enabled;
            let mut list = DrawList::default();
            tree.draw(&mut res, &mut list);
            list.quads.iter().filter(|q| q.color[3] > 0.0).map(|q| q.dst).collect::<Vec<_>>()
        };
        assert_eq!(shown(true), [Rect::new(54.0, 0.0, 90.0, 36.0)]);
        assert!(shown(false).is_empty());
    }

    #[test]
    fn lines_are_aligned_in_their_block() {
        let layout = Layout { line_widths: vec![31.0, 20.0], width: 31.0, ..Default::default() };
        let rect = Rect::new(10.0, 0.0, 110.0, 50.0);
        let x = |align| [line_x(&layout, 0, rect, align), line_x(&layout, 1, rect, align)];
        assert_eq!(x(Align::Left), [10.0, 10.0]);
        // The block at 44.5, rounded up; the second line 5.5, rounded to 6, further in.
        assert_eq!(x(Align::Center), [45.0, 51.0]);
        assert_eq!(x(Align::Right), [79.0, 90.0]);
    }

    /// Resources with the font `C`: 9x16 cells, `A` full and `B` empty.
    fn with_font() -> UiResources {
        let mut res = UiResources::empty();
        let fon = |file: &str| (file == crate::font::COURIER_FILE).then(|| crate::glyph::tests::fon(&[16]));
        let mut table = crate::font::FontTable::default();
        table.load_xml(r#"<Fonts><Font Name="C" Face="Courier" Size="12"/></Fonts>"#).unwrap();
        res.fonts = crate::font::Fonts::new(table, fon);
        res
    }

    #[test]
    fn a_scaled_ui_has_its_glyphs_at_the_window_s_size() {
        // Made 12 by 15 texels for a scale of 1.5: 8 by 10 units, 2 right of the pen and 8 over the baseline.
        let glyph = crate::font::GlyphEntry {
            x: 40, y: 20, w: 12, h: 15, scale: 1.5, left: 3.0, top: 12.0, advance: 9.0, ring: None,
        };
        let placed = |x| crate::font::PlacedGlyph {
            x, baseline: 13.0, glyph, color: Color::WHITE, shadow: false, outline: false, line: 0,
        };
        let layout = Layout { glyphs: vec![placed(0.0), placed(9.0)], line_widths: vec![18.0], ..Layout::default() };
        let screen = Rect::new(0.0, 0.0, 100.0, 100.0);
        let mut list = DrawList::default();
        emit_layout(&layout, Rect::new(10.0, 10.0, 90.0, 90.0), 10.0, Align::Left, 1.0, &screen, &mut list);
        let dst: Vec<_> = list.quads.iter().map(|q| q.dst).collect();
        assert_eq!(dst, [Rect::new(12.0, 15.0, 20.0, 25.0), Rect::new(21.0, 15.0, 29.0, 25.0)]);
        assert_eq!(list.quads[0].src, Rect::new(40.0, 20.0, 52.0, 35.0));
    }

    #[test]
    fn an_outline_is_one_quad_unless_it_fades() {
        let mut res = with_font();
        res.fonts.table.load_xml(r#"<Fonts><Font Name="O" Face="Courier" Size="12" GfxFont_Outline="1"/></Fonts>"#).unwrap();
        let style = TextStyle { font: res.fonts.table.resolve("O"), color: Color::WHITE };
        let screen = Rect::new(0.0, 0.0, 100.0, 100.0);
        let mut drawn = |opacity| {
            let mut list = DrawList::default();
            draw_text(&mut res, &[("A", &style)], Rect::new(10.0, 10.0, 90.0, 90.0), TextFlags::default(), opacity, &screen, &mut list);
            list.quads
        };
        let (solid, fading) = (drawn(1.0), drawn(0.5));
        assert_eq!((solid.len(), fading.len()), (2, 9));
        assert_eq!(solid[0].dst, fading[..8].iter().fold(fading[8].dst, |b, q| {
            Rect::new(b.left.min(q.dst.left), b.top.min(q.dst.top), b.right.max(q.dst.right), b.bottom.max(q.dst.bottom))
        }));
        assert_eq!(solid[0].src.width(), solid[0].dst.width());
        assert_eq!(solid[1].dst, fading[8].dst);
    }

    #[test]
    fn a_line_is_at_least_as_high_as_the_font_at_its_paragraph_s_end() {
        let mut res = with_font();
        let extra = r#"<Fonts><Font Name="C" Face="Courier" Size="12"/><Font Name="Big" Face="None" Size="30"/></Fonts>"#;
        res.fonts.table.load_xml(extra).unwrap();
        let big = res.fonts.table.resolve("Big");
        let big = res.fonts.line_metrics(&big).2 + AML_LINE_SPACING;
        let mut heights = |src: &str| -> Vec<f32> {
            let doc = crate::aml::parse(src);
            layout_aml(&mut res, &doc, "C", Color::WHITE, 500.0).iter().map(|(l, _)| l.height).collect()
        };
        let small = heights("<T>A</T>")[0];
        assert!(big > small);
        assert_eq!(heights("<P>A</P><P Font=\"Big\"> </P>"), [small, big]);
        assert_eq!(heights("<P Font=\"Big\"><T Font=\"C\">A</T></P>"), [big]);
        assert_eq!(heights("<P>A<BR/>A</P>"), [small, small]);
        // Blanks between two elements bring no font of their own into the line.
        let doc = crate::aml::parse("<T Font=\"C\">A</T> <T Font=\"C\">A</T>");
        assert_eq!(layout_aml(&mut res, &doc, "Big", Color::WHITE, 500.0)[0].0.height, small);
    }

    #[test]
    fn a_window_insets_its_text_by_its_margins() {
        let mut res = with_font();
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="W" Font="C" Text="AAAA" DT_WORDBREAK="1" WindowTextXMargin="10" WindowTextYMargin="3" RAnchorOffset="50" BAnchorOffset="90"/></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        // Thirty pixels are left: three letters.
        let at: Vec<_> = list.quads.iter().map(|q| (q.dst.left, q.dst.top)).collect();
        assert_eq!(at, [(10.0, 3.0), (19.0, 3.0), (28.0, 3.0), (10.0, 19.0)]);
    }

    #[test]
    fn a_document_line_as_wide_as_the_window_wraps() {
        let mut res = with_font();
        let doc = crate::aml::parse("<P>A A</P>");
        let mut lines = |width| layout_aml(&mut res, &doc, "C", Color::WHITE, width)[0].0.line_widths.clone();
        assert_eq!(lines(28.0), [27.0]);
        assert_eq!(lines(27.0), [9.0, 9.0]);
    }

    #[test]
    fn a_document_starts_at_the_top_whatever_its_flags() {
        let mut res = with_font();
        let doc = FormDoc::parse(
            r#"<Forms><Form Class="MLWindow" Name="M" Font="C" DT_VCENTER="1" RAnchorOffset="100" BAnchorOffset="90"/></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        let m = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.get_mut(m).unwrap().ml = Some(crate::aml::parse("<P>A</P><P>A</P>"));
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        let tops: Vec<f32> = list.quads.iter().map(|q| q.dst.top).collect();
        assert_eq!(tops, [0.0, 17.0]);
    }

    #[test]
    fn a_link_is_where_its_text_is() {
        let mut res = with_font();
        let doc = FormDoc::parse(
            r#"<Forms><Form Class="MLWindow" Name="M" Font="C" LAnchorOffset="10" RAnchorOffset="110" BAnchorOffset="90"/></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        let m = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        let text = r#"<P>AA</P><P>A<text Link="Location:7">AA</text>A</P>"#;
        tree.get_mut(m).unwrap().ml = Some(crate::aml::parse(text));
        tree.draw(&mut res, &mut DrawList::default());
        // Cells of 9 by 16: the second line's second and third, from 17 down.
        let mut at = |x, y| run_at(&mut res, tree.get(m).unwrap(), x, y).and_then(|r| r.link);
        assert_eq!(at(20.0, 25.0).as_deref(), Some("Location:7"));
        assert_eq!(at(36.0, 25.0).as_deref(), Some("Location:7"));
        assert_eq!([at(15.0, 25.0), at(40.0, 25.0), at(20.0, 5.0), at(20.0, 60.0)], [None, None, None, None]);
    }

    #[test]
    fn draws_sprites_with_clipping_and_skips_hidden() {
        let mut res = UiResources::empty();
        res.sprites
            .load_sheet(
                "S",
                r#"<Sprites><Sprite Name="Box"><Frame Texture="box.tga" x0="0" x1="0" x2="10" x3="10" x4="10" x5="10" y0="0" y1="0" y2="10" y3="10" y4="10" y5="10" Stretchy="1"/></Sprite>
                <AutoButton Name="Btn" Texture="btn.tga" x0="0" x1="0" x2="10" x3="10" x4="10" x5="10" y0="0" y1="0" y2="10" y3="10" y4="10" y5="10" StateBits="31" Direction="Across"/></Sprites>"#,
                &res.colors.clone(),
            )
            .unwrap();
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="P" Sprite="S:Box" Picture="1" RAnchorOffset="100" BAnchorOffset="100">
                <Control Name="C" Sprite="S:Box" Picture="1" LAnchorOffset="50" TAnchorOffset="50" RAnchorOffset="150" BAnchorOffset="150"/>
                <Control Name="H" Sprite="S:Box" Picture="1" Visible="0" RAnchorOffset="10" BAnchorOffset="10"/>
                <Control Class="Button" Name="B" Base="S:Btn" RAnchorOffset="10" BAnchorOffset="10"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        let p = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        let b = tree.find_child(p, "B").unwrap();
        tree.get_mut(b).unwrap().enabled = false;
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        // Parent, clipped child, disabled button (hidden child skipped).
        assert_eq!(list.quads.len(), 3, "{:#?}", list.quads);
        assert_eq!(list.quads[1].dst, Rect::new(50.0, 50.0, 100.0, 100.0));
        assert_eq!(list.quads[1].src, Rect::new(0.0, 0.0, 5.0, 5.0));
        // Disabled state is the fifth cell.
        assert_eq!(list.quads[2].src.left, 40.0);
    }

    // The stock `CRB_Basekit:kitAccent_Scanlines` (the holo panes' scanlines) and `BK3:UI_BK3_Holo_InsetDividerStripe`
    // (the Welcome window's hatch).
    #[test]
    fn frames_without_stretchy_repeat_their_pieces() {
        let mut res = UiResources::empty();
        let sheet = r#"<Sprites>
            <Sprite Name="Scanlines"><Frame Texture="scan.tga" x0="0" x1="9" x2="19" x3="19" x4="19" x5="30" y0="0" y1="10" y2="13" y3="13" y4="13" y5="30"/></Sprite>
            <Sprite Name="Stripe"><Frame Texture="stripe.tga" x0="0" x1="0" x2="0" x3="0" x4="20" x5="20" y0="0" y1="0" y2="0" y3="0" y4="0" y5="13"/></Sprite>
        </Sprites>"#;
        res.sprites.load_sheet("S", sheet, &res.colors.clone()).unwrap();
        let draw = |name: &str, dst: Rect, clip: Rect| {
            let mut list = DrawList::default();
            draw_sprite(&res, name, dst, Color::WHITE, 1.0, 0.0, None, &clip, &mut list);
            list.quads
        };
        let screen = Rect::new(0.0, 0.0, 500.0, 500.0);

        let quads = draw("Scanlines", Rect::new(0.0, 0.0, 120.0, 87.0), screen);
        assert_eq!(quads.len(), 9);
        // The corners keep their size, so nothing repeats in them.
        assert_eq!((quads[0].src, quads[0].tile), (Rect::new(0.0, 0.0, 9.0, 10.0), None));
        // The middle runs on at its own size and repeats in its 10 x 3 piece.
        let middle = &quads[4];
        assert_eq!(middle.dst, Rect::new(9.0, 10.0, 109.0, 70.0));
        assert_eq!(middle.src, Rect::new(9.0, 10.0, 109.0, 70.0));
        assert_eq!(middle.tile, Some(Rect::new(9.0, 10.0, 19.0, 13.0)));

        // 64 pixels are three tiles and a bit, whatever part of them shows.
        let quads = draw("Stripe", Rect::new(100.0, 0.0, 164.0, 13.0), Rect::new(132.0, 0.0, 500.0, 500.0));
        assert_eq!(quads.len(), 1);
        assert_eq!(quads[0].dst, Rect::new(132.0, 0.0, 164.0, 13.0));
        assert_eq!(quads[0].src, Rect::new(32.0, 0.0, 64.0, 13.0));
        assert_eq!(quads[0].tile, Some(Rect::new(0.0, 0.0, 20.0, 13.0)));

        // A place smaller than the piece cuts it rather than shrinking it.
        let quads = draw("Stripe", Rect::new(0.0, 0.0, 12.0, 6.0), screen);
        assert_eq!((quads[0].src, quads[0].tile), (Rect::new(0.0, 0.0, 12.0, 6.0), None));
    }

    #[test]
    fn a_cash_window_draws_each_count_and_coin() {
        let mut res = UiResources::empty();
        res.sprites
            .load_sheet(
                "S",
                r#"<Sprites><Sprite Name="Coin"><Frame Texture="coin.tga" x0="0" x1="0" x2="16" x3="16" x4="16" x5="16" y0="0" y1="0" y2="16" y3="16" y4="16" y5="16"/></Sprite></Sprites>"#,
                &res.colors.clone(),
            )
            .unwrap();
        let doc = FormDoc::parse(
            r#"<Forms><Form Class="CashWindow" Name="Right" DT_RIGHT="1" RAnchorOffset="100" BAnchorOffset="24"/>
                <Form Class="CashWindow" Name="Centre" DT_CENTER="1" RAnchorOffset="100" BAnchorOffset="21"/></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        let coin = |count| crate::tree::CashCoin { count, sprite: "S:Coin".into() };
        let right = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        assert!(list.quads.is_empty(), "nothing draws before an amount is set");
        tree.get_mut(right).unwrap().cash.as_mut().unwrap().coins[0] = vec![coin(0)];
        tree.draw(&mut res, &mut list);
        // The coin ends 2 pixels short of the right edge, centred in the height.
        assert_eq!(list.quads.len(), 1, "no font: only the coin");
        assert_eq!(list.quads[0].dst, Rect::new(82.0, 4.0, 98.0, 20.0));

        tree.get_mut(right).unwrap().shown = false;
        let centre = tree.create_form(&doc.forms[1], Parent::Default, None, &res);
        tree.get_mut(centre).unwrap().cash.as_mut().unwrap().coins[0] = vec![coin(1), coin(2)];
        list.quads.clear();
        tree.draw(&mut res, &mut list);
        // Two denominations of 1 + 16 + 2 (an unloaded font measures 0, plus one), centred.
        assert_eq!(list.quads[0].dst, Rect::new(32.0, 2.0, 48.0, 18.0));
        assert_eq!(list.quads[1].dst, Rect::new(51.0, 2.0, 67.0, 18.0));
    }

    #[test]
    fn action_bar_buttons_draw_their_shortcut_icon() {
        let mut res = UiResources::empty();
        res.sprites
            .load_sheet(
                "IconSprites",
                r#"<Sprites><Sprite Name="Icon"><Frame Texture="icon.tga" x0="0" x1="0" x2="10" x3="10" x4="10" x5="10" y0="0" y1="0" y2="10" y3="10" y4="10" y5="10"/></Sprite></Sprites>"#,
                &res.colors.clone(),
            )
            .unwrap();
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="P" RAnchorOffset="200" BAnchorOffset="200">
                <Control Class="ActionBarButton" Name="A" Base="S:Missing" RAnchorOffset="40" BAnchorOffset="40"/>
                <Control Class="ActionBarButton" Name="B" LAnchorOffset="50" RAnchorOffset="90" BAnchorOffset="40"
                    DrawShortcutBottom="1" ShortHotkeyFontAttribute="CRB_Pixel_O"/>
                <Control Class="ActionBarButton" Name="Empty" LAnchorOffset="100" RAnchorOffset="140" BAnchorOffset="40"/>
                <Control Class="ActionBarButton" Name="Plain" LAnchorOffset="150" RAnchorOffset="190" BAnchorOffset="40"
                    UseBaseButtonArt="1" Base="IconSprites:Icon"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        let p = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        let (a, b) = (tree.find_child(p, "A").unwrap(), tree.find_child(p, "B").unwrap());
        // The loot prompt's button: its shortcut has an icon, which the base button's art replaces.
        let plain = tree.find_child(p, "Plain").unwrap();
        for id in [a, b, plain] {
            tree.get_mut(id).unwrap().shortcut_icon = "IconSprites:Icon".into();
        }
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        // One icon each over the client rect, none for the button without a shortcut. The one with the base button's art
        // draws its `Base` (the same sprite here), once, and no shortcut icon over it.
        assert_eq!(list.quads.len(), 3, "{:#?}", list.quads);
        assert_eq!(list.quads[2].dst, Rect::new(150.0, 0.0, 190.0, 40.0));
        assert_eq!(list.quads[0].dst, Rect::new(0.0, 0.0, 40.0, 40.0));
        assert_eq!(list.quads[0].color, [1.0; 4]);
        // DrawShortcutBottom leaves the hotkey font's line below the icon.
        let line = res.fonts.line_metrics(&res.fonts.table.resolve("CRB_Pixel_O")).2;
        assert!(line > 0.0);
        assert_eq!(list.quads[1].dst, Rect::new(50.0, 0.0, 90.0, 40.0 - line));

        // A disabled button greys its icon.
        tree.get_mut(a).unwrap().enabled = false;
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        assert_eq!(list.quads[0].color, [0.4, 0.4, 0.4, 1.0]);
    }

    #[test]
    fn a_held_action_bar_button_shows_its_pressed_art() {
        let mut res = UiResources::empty();
        let sheet = |name: &str, texture: &str| {
            format!(
                r#"<Sprites><Sprite Name="{name}"><Frame Texture="{texture}" x0="0" x1="0" x2="10" x3="10" x4="10" x5="10" y0="0" y1="0" y2="10" y3="10" y4="10" y5="10"/></Sprite></Sprites>"#
            )
        };
        let colors = res.colors.clone();
        res.sprites.load_sheet("IconSprites", &sheet("Icon", "icon.tga"), &colors).unwrap();
        res.sprites.load_sheet("Bar", &sheet("sprAS_ButtonPress", "press.tga"), &colors).unwrap();
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="P" RAnchorOffset="200" BAnchorOffset="200">
                <Control Class="ActionBarButton" Name="A" Base="IconSprites:Icon" RAnchorOffset="40" BAnchorOffset="40"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let p = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let a = tree.find_child(p, "A").unwrap();
        tree.get_mut(a).unwrap().shortcut_icon = "IconSprites:Icon".into();
        let drawn = |tree: &mut WindowTree, res: &mut UiResources| {
            let mut list = DrawList::default();
            tree.draw(res, &mut list);
            let name = |t: &TexRef| match t {
                TexRef::Texture(name) => name.to_string(),
                other => format!("{other:?}"),
            };
            list.quads.iter().map(|q| name(&q.tex)).collect::<Vec<_>>()
        };
        // Its `Base` is not painted: only the icon, then the pressed art over it while held with the mouse inside.
        tree.mouse_move(20.0, 20.0);
        assert_eq!(drawn(&mut tree, &mut res), ["icon.tex"]);
        tree.mouse_button(crate::input::MouseButton::Left, true);
        assert_eq!(drawn(&mut tree, &mut res), ["icon.tex", "press.tex"]);
        tree.mouse_move(100.0, 100.0);
        assert_eq!(drawn(&mut tree, &mut res), ["icon.tex"]);
        tree.mouse_move(20.0, 20.0);
        assert_eq!(drawn(&mut tree, &mut res), ["icon.tex", "press.tex"]);
        tree.mouse_button(crate::input::MouseButton::Left, false);
        assert_eq!(drawn(&mut tree, &mut res), ["icon.tex"]);
    }

    #[test]
    fn the_global_cooldown_covers_the_part_of_the_button_that_is_left() {
        let mut res = UiResources::empty();
        let sprite = |name: &str| {
            format!(
                r#"<Sprites><Sprite Name="{name}"><Frame Texture="{name}.tga" Stretchy="1" x0="0" x1="0" x2="0" x3="0" x4="10" x5="10" y0="0" y1="0" y2="0" y3="0" y4="10" y5="10"/></Sprite></Sprites>"#
            )
        };
        let colors = res.colors.clone();
        res.sprites.load_sheet("Icons", &sprite("Icon"), &colors).unwrap();
        res.sprites.load_sheet("Bar", &sprite("sprAS_GCD_OverlayFill"), &colors).unwrap();
        let doc = FormDoc::parse(
            r#"<Forms><Form Class="ActionBarButton" Name="A" TAnchorOffset="100" RAnchorOffset="40" BAnchorOffset="140"/></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        let a = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.get_mut(a).unwrap().shortcut_icon = "Icons:Icon".into();
        let mut drawn = |gone, global| {
            tree.get_mut(a).unwrap().shortcut_cooldown = crate::tree::ShortcutCooldown { gone, global, ..Default::default() };
            let mut list = DrawList::default();
            tree.draw(&mut res, &mut list);
            list.quads
        };
        // Full at the start, its bottom rising as the cooldown goes.
        for (gone, bottom) in [(0.1, 136.0), (0.3, 128.0), (0.6, 116.0), (0.9, 104.0)] {
            let quads = drawn(gone, true);
            assert_eq!(quads.len(), 2, "the icon, then the art");
            let (over, dst) = (&quads[1], quads[1].dst);
            assert_eq!((dst.left, dst.top, dst.right), (0.0, 100.0, 40.0));
            assert!((dst.bottom - bottom).abs() < 0.01, "{gone}: {dst:?}");
            assert_eq!(over.color, [1.0; 4]);
            // Squeezed into what is left, not cut off.
            assert_eq!((over.src.top, over.src.bottom), (quads[0].src.top, quads[0].src.bottom));
        }
        // Another cooldown darkens the whole icon, however much is gone.
        for gone in [0.1, 0.9] {
            let quads = drawn(gone, false);
            assert_eq!((quads.len(), quads[1].dst), (2, Rect::new(0.0, 100.0, 40.0, 140.0)));
            assert_eq!(quads[1].color, [0.15, 0.15, 0.15, 0.75]);
        }
        // Nothing over it before any of it, or once all of it, is gone.
        for gone in [0.0, 1.0] {
            assert_eq!((drawn(gone, true).len(), drawn(gone, false).len()), (1, 1));
        }
    }

    #[test]
    fn action_bar_buttons_write_their_key_under_the_icon() {
        let mut res = UiResources::empty();
        let fonts = r#"<Fonts><Font Name="Short" Face="A" Size="8"/><Font Name="Long" Face="A" Size="16"/></Fonts>"#;
        res.fonts.table.load_xml(fonts).unwrap();
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="P" RAnchorOffset="400" BAnchorOffset="100">
                <Control Class="ActionBarButton" Name="Bottom" LAnchorOffset="50" RAnchorOffset="100" BAnchorOffset="60"
                    DrawShortcutBottom="1" ShortHotkeyFontAttribute="Short" LongHotkeyFontAttribute="Long"/>
                <Control Class="ActionBarButton" Name="Over" RAnchorOffset="50" BAnchorOffset="60"
                    ShortHotkeyFontAttribute="Short"/>
                <Control Class="ActionBarButton" Name="Base" RAnchorOffset="50" BAnchorOffset="60"
                    UseBaseButtonArt="1" DrawShortcutBottom="1" ShortHotkeyFontAttribute="Short"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        let p = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let mut label = |name: &str, hotkey: &str, unusable: bool| {
            let id = tree.find_child(p, name).unwrap();
            let w = tree.get_mut(id).unwrap();
            (w.shortcut_hotkey, w.shortcut_state.refused) = (hotkey.into(), unusable);
            shortcut_label(w, &mut res).map(|(rect, style)| (rect, style.font.name, style.color))
        };
        assert_eq!(label("Bottom", "", false), None, "no key, no label");
        // In the hotkey font's line at the bottom, which the icon leaves free; red while it cannot be used.
        let (short, font, color) = label("Bottom", "R", false).unwrap();
        assert_eq!((&*font, color), ("Short", Color::WHITE));
        assert_eq!((short.left, short.right, short.bottom), (50.0, 100.0, 60.0));
        assert_eq!(label("Bottom", "R", true).unwrap().2, Color::rgba(0.8, 0.0, 0.0, 1.0));
        // A key of more than one character takes the long font, whose line is the label's either way.
        let (long, font, _) = label("Bottom", "C-1", false).unwrap();
        assert_eq!(&*font, "Long");
        assert_eq!(long, short);
        // Without DrawShortcutBottom, or with the base button's own art, none is written.
        assert_eq!(label("Over", "R", false), None);
        assert_eq!(label("Base", "R", false), None);

        let id = tree.find_child(p, "Bottom").unwrap();
        let long_def = res.fonts.table.resolve("Long");
        assert_eq!(short.height(), res.fonts.line_metrics(&long_def).2);
        // The icon's rect leaves the line of the font the key is in.
        let mut icon_bottom = |hotkey: &str| {
            let w = tree.get_mut(id).unwrap();
            w.shortcut_hotkey = hotkey.into();
            shortcut_rects(w, &mut res).0.bottom
        };
        assert!(icon_bottom("R") > icon_bottom("C-1"));
    }

    #[test]
    fn the_tint_of_a_button_is_dark_when_refused_and_bright_under_the_mouse() {
        let v = |enabled, hovered, darkened| shortcut_tint(enabled, hovered, darkened).r;
        assert_eq!(v(true, false, false), 1.0);
        assert_eq!(v(true, true, false), 1.4);
        assert_eq!(v(true, false, true), 0.4);
        assert!((v(true, true, true) - 0.56).abs() < 1e-6);
        assert_eq!(v(false, true, false), 0.4);
    }

    #[test]
    fn a_mouse_buttons_sprite_stands_alone_or_after_its_modifiers() {
        let line = Rect::new(50.0, 40.0, 100.0, 60.0);
        assert_eq!(hotkey_rects(line, 12.0, None), (line, None));
        // Alone it is centred, and its top is where centring over the height puts it.
        let (_, at) = hotkey_rects(line, 0.0, Some((16.0, 14.0)));
        assert_eq!(at, Some(Rect::new(67.0, 43.0, 83.0, 60.0)));
        // After a text both move so that they are centred together, within a pixel.
        let (rect, at) = hotkey_rects(line, 10.0, Some((16.0, 14.0)));
        assert_eq!((rect.left, rect.right), (42.0, 92.0));
        assert_eq!(at, Some(Rect::new(73.0, 43.0, 89.0, 60.0)));
    }

    #[test]
    fn a_key_wider_than_its_button_is_squeezed_from_the_left_edge() {
        let glyph = |left: f32, right: f32| Quad {
            dst: Rect::new(left, 5.0, right, 15.0),
            src: Rect::new(0.0, 0.0, 10.0, 10.0),
            tex: TexRef::Glyphs,
            tile: None,
            color: [1.0; 4],
        };
        // Text 80 wide from 50 on, into 40.
        let quads: Vec<_> = squeeze(vec![glyph(50.0, 60.0), glyph(120.0, 130.0)], 50.0, 0.5).collect();
        assert_eq!(quads[0].dst, Rect::new(50.0, 5.0, 55.0, 15.0));
        assert_eq!(quads[1].dst, Rect::new(85.0, 5.0, 90.0, 15.0));
        assert_eq!(quads[1].src, Rect::new(0.0, 0.0, 10.0, 10.0), "the whole glyph, narrower");
    }

    // Shaped like `CRB_ActionBarIconSprites:sprAS_GCD_Fill`, with a layer from another sheet, one that does
    // not exist and one naming a composite that layers the first back.
    #[test]
    fn composites_draw_their_layers_in_order() {
        let mut res = UiResources::empty();
        let colors = res.colors.clone();
        res.sprites
            .load_sheet(
                "Other",
                r#"<Sprites><Sprite Name="Edge"><Frame Texture="edge.tga" x0="0" x1="0" x2="4" x3="4" x4="4" x5="4" y0="0" y1="0" y2="4" y3="4" y4="4" y5="4"/></Sprite>
                <Sprite Name="Base"><Frame Texture="other.tga" x0="0" x1="0" x2="4" x3="4" x4="4" x5="4" y0="0" y1="0" y2="4" y3="4" y4="4" y5="4"/></Sprite></Sprites>"#,
                &colors,
            )
            .unwrap();
        res.sprites
            .load_sheet(
                "S",
                r#"<Sprites><Sprite Name="Base"><Frame Texture="base.tga" x0="0" x1="0" x2="10" x3="10" x4="10" x5="10" y0="0" y1="0" y2="20" y3="20" y4="20" y5="20"/></Sprite>
                <Composite Name="Fill" Cycle="0"><Layer Name="Missing"/><Layer Name="Base"/><Layer Name="Fill"/><Layer Name="Edge"/></Composite>
                <Composite Name="Loop"><Layer Name="Back"/></Composite>
                <Composite Name="Back"><Layer Name="Loop"/></Composite></Sprites>"#,
                &colors,
            )
            .unwrap();
        let fill = res.sprites.get("S:Fill").unwrap();
        assert!(fill.frames.is_empty() && !fill.cycle);
        // The self-reference is dropped when the sheet loads; the missing one when drawn. A layer is the composite's
        // own sheet's first ("Base", which the sheet loaded before also names), else any sheet's ("Edge").
        assert_eq!(fill.layers, ["S:Missing", "S:Base", "S:Edge"]);
        assert_eq!(res.sprites.cell_size("S:Fill"), Some((10.0, 20.0)));
        assert_eq!(res.sprites.cell_size("Loop"), None);

        let clip = Rect::new(0.0, 0.0, 100.0, 100.0);
        let dst = Rect::new(0.0, 0.0, 40.0, 40.0);
        let mut list = DrawList::default();
        draw_sprite(&res, "S:Fill", dst, Color::WHITE, 1.0, 0.0, None, &clip, &mut list);
        let textures: Vec<_> = list
            .quads
            .iter()
            .map(|q| match &q.tex {
                TexRef::Texture(t) => t.to_string(),
                other => format!("{other:?}"),
            })
            .collect();
        assert_eq!(textures, ["base.tex", "edge.tex"]);
        assert!(list.quads.iter().all(|q| q.dst == dst));

        // A cycle of composites stops at the depth limit and draws nothing.
        let mut list = DrawList::default();
        draw_sprite(&res, "Loop", dst, Color::WHITE, 1.0, 0.0, None, &clip, &mut list);
        assert!(list.quads.is_empty());
    }

    #[test]
    fn no_clip_frees_a_window_from_its_ancestors_but_not_its_children() {
        let mut res = UiResources::empty();
        res.sprites
            .load_sheet(
                "S",
                r#"<Sprites><Sprite Name="Box"><Frame Texture="box.tga" x0="0" x1="0" x2="10" x3="10" x4="10" x5="10" y0="0" y1="0" y2="10" y3="10" y4="10" y5="10"/></Sprite></Sprites>"#,
                &res.colors.clone(),
            )
            .unwrap();
        // Shaped like the Video page: a NoClip scroll panel whose list is
        // taller than it, inside a dialog it pokes out of.
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="Dialog" RAnchorOffset="100" BAnchorOffset="100">
                <Control Name="Panel" NoClip="1" LAnchorOffset="0" TAnchorOffset="50" RAnchorOffset="100" BAnchorOffset="150">
                    <Control Name="List" Sprite="S:Box" Picture="1" RAnchorOffset="100" BAnchorOffset="300"/>
                </Control>
            </Form></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        // Clipped to the panel (past the dialog's bottom at 100), not beyond it.
        assert_eq!(list.quads.len(), 1, "{:#?}", list.quads);
        assert_eq!(list.quads[0].dst, Rect::new(0.0, 50.0, 100.0, 150.0));
    }

    /// The tops of the quads drawn, back to front, for a form of boxes told apart by their top.
    fn drawn_order(controls: &str) -> Vec<i32> {
        let mut res = UiResources::empty();
        let sheet = r#"<Sprites><Sprite Name="Box"><Frame Texture="box.tga" x0="0" x1="0" x2="10" x3="10" x4="10" x5="10" y0="0" y1="0" y2="10" y3="10" y4="10" y5="10"/></Sprite></Sprites>"#;
        res.sprites.load_sheet("S", sheet, &res.colors.clone()).unwrap();
        let xml = format!(r#"<Forms><Form Name="P" RAnchorOffset="100" BAnchorOffset="100">{controls}</Form></Forms>"#);
        let xml = xml.replace("Box=", r#"Sprite="S:Box" Picture="1" RAnchorOffset="50" BAnchorOffset="90" TAnchorOffset="#);
        let mut tree = WindowTree::default();
        tree.create_form(&FormDoc::parse(&xml).unwrap().forms[0], Parent::Default, None, &res);
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        list.quads.iter().map(|q| q.dst.top as i32).collect()
    }

    #[test]
    fn windows_are_drawn_by_depth() {
        // Plain siblings: in order.
        assert_eq!(drawn_order(r#"<Control Box="1"/><Control Box="2"/>"#), [1, 2]);
        // What is inside the first lies over the second, which starts where the first did.
        let nested = |second: &str| {
            format!(r#"<Control Box="1"><Control Box="0"/></Control><Control Box="2" {second}/>"#)
        };
        assert_eq!(drawn_order(&nested("")), [1, 2, 1]);
        assert_eq!(drawn_order(&nested(r#"NewControlDepth="1""#)), [1, 1, 2]);

        // The Codex: a divider in the page, NewWindowDepth, over the frame that follows the page.
        let codex = |divider: &str| {
            format!(r#"<Control Box="1"><Control Box="4" NoClip="1" {divider}/></Control><Control Box="2" NewControlDepth="20"/>"#)
        };
        assert_eq!(drawn_order(&codex("")), [1, 5, 2]);
        assert_eq!(drawn_order(&codex(r#"NewWindowDepth="1""#)), [1, 2, 5]);

        // Contracts: in the list, a reward track raised by 15 and then a tab raised by 1; after it the frame. The
        // raises of siblings add up, so the tab covers the track, and the track's raise puts it over the frame.
        let contracts = |track: &str| {
            format!(
                r#"<Control Box="1" NewControlDepth="2">{track}<Control Box="4" NewControlDepth="1" NoClip="1"/></Control>
                <Control Box="2" NewControlDepth="2"/>"#
            )
        };
        assert_eq!(drawn_order(&contracts(r#"<Control Box="3" NewControlDepth="15"/>"#)), [1, 2, 4, 5]);
        assert_eq!(drawn_order(&contracts("")), [1, 5, 2]);
        // The Character window: the raises before a frame carry on to the divider after it, not out of their parent.
        let character = r#"<Control Box="1"><Control Box="4" NewControlDepth="9"/></Control>
            <Control Box="2" NewControlDepth="10"/><Control Box="3" NewControlDepth="4"/>"#;
        assert_eq!(drawn_order(character), [1, 5, 2, 3]);
        // The next layer goes over the one before, whatever its depth.
        let layers = r#"<Control Box="1" NewWindowDepth="1" NewControlDepth="9"/><Control Box="2" NewWindowDepth="1"/>"#;
        assert_eq!(drawn_order(layers), [1, 2]);
    }

    /// A frame with 4-pixel corners, a `ClientFrame` box and an adornment for `Sizable` windows.
    fn templated(attrs: &str) -> (WindowTree, WindowId, DrawList) {
        let mut res = UiResources::empty();
        let sheet = r#"<Sprites>
            <Sprite Name="Ring"><Frame Texture="ring.tga" x0="0" x1="4" x2="16" x3="16" x4="16" x5="20" y0="0" y1="4" y2="16" y3="16" y4="16" y5="20"/></Sprite>
            <Sprite Name="Box"><Frame Texture="box.tga" x0="0" x1="0" x2="10" x3="10" x4="10" x5="10" y0="0" y1="0" y2="10" y3="10" y4="10" y5="10"/></Sprite>
        </Sprites>"#;
        res.sprites.load_sheet("S", sheet, &res.colors.clone()).unwrap();
        let templates = r#"<WindowTemplates>
            <WindowTemplate Name="Single" SingleBorderFrame="S:Ring">
                <Adornment Sprite="S:Box" RAnchorOffset="7" BAnchorOffset="7" Sizable="1"/>
            </WindowTemplate>
            <WindowTemplate Name="Client" SingleBorderFrame="S:Ring" ClientFrame="S:Box"/>
        </WindowTemplates>"#;
        res.templates.load_xml(templates).unwrap();
        let xml = format!(r#"<Forms><Form Name="P" {attrs} RAnchorOffset="100" BAnchorOffset="100"/></Forms>"#);
        let mut tree = WindowTree::default();
        let p = tree.create_form(&FormDoc::parse(&xml).unwrap().forms[0], Parent::Default, None, &res);
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        (tree, p, list)
    }

    // The pieces of a mirrored frame change places and are mirrored themselves.
    #[test]
    fn flipped_frames_are_drawn_mirrored() {
        let mut res = UiResources::empty();
        let axes = r#"x0="0" x1="4" x2="10" x3="10" x4="10" x5="30" y0="5" y1="5" y2="5" y3="5" y4="5" y5="15" Stretchy="1""#;
        let sheet = format!(
            r#"<Sprites><Sprite Name="X"><Frame Texture="a.tga" {axes} FlipX="1"/></Sprite>
            <Sprite Name="Y"><Frame Texture="a.tga" {axes} FlipY="1"/></Sprite></Sprites>"#
        );
        res.sprites.load_sheet("S", &sheet, &res.colors.clone()).unwrap();
        let draw = |name: &str| {
            let mut list = DrawList::default();
            let screen = Rect::new(0.0, 0.0, 500.0, 500.0);
            draw_sprite(&res, name, Rect::new(0.0, 0.0, 100.0, 10.0), Color::WHITE, 1.0, 0.0, None, &screen, &mut list);
            list.quads.iter().map(|q| (q.dst, q.src)).collect::<Vec<_>>()
        };
        let r = Rect::new;
        let plain = [(r(0.0, 0.0, 4.0, 10.0), 0.0, 4.0), (r(4.0, 0.0, 80.0, 10.0), 4.0, 10.0), (r(80.0, 0.0, 100.0, 10.0), 10.0, 30.0)];
        let upside_down: Vec<_> = plain.iter().map(|&(d, l, x)| (d, r(l, 15.0, x, 5.0))).collect();
        assert_eq!(draw("X"), upside_down);
        assert_eq!(
            draw("Y"),
            [
                (r(0.0, 0.0, 20.0, 10.0), r(30.0, 5.0, 10.0, 15.0)),
                (r(20.0, 0.0, 96.0, 10.0), r(10.0, 5.0, 4.0, 15.0)),
                (r(96.0, 0.0, 100.0, 10.0), r(4.0, 5.0, 0.0, 15.0)),
            ]
        );
    }

    // ZoneCompletion's `GrabberFrame` turns the zone map's right handle over for the left side.
    #[test]
    fn a_pixie_turns_about_its_centre() {
        let mut res = UiResources::empty();
        let sheet = r#"<Sprites><Sprite Name="G"><Frame Texture="g.tga" x1="75" x2="75" x3="75" x4="75" x5="75" y2="4" y3="96" y4="100" y5="100"/></Sprite></Sprites>"#;
        res.sprites.load_sheet("S", sheet, &res.colors.clone()).unwrap();
        let xml = r#"<Forms><Form Name="P" RAnchorOffset="200" BAnchorOffset="100">
            <Pixie RAnchorOffset="75" BAnchorPoint="1" Sprite="G" BGColor="white" Rotation="180"/></Form></Forms>"#;
        let mut tree = WindowTree::default();
        tree.create_form(&FormDoc::parse(xml).unwrap().forms[0], Parent::Default, None, &res);
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        // The top left corner of the art lands at the bottom right.
        let corners = list.corners(0).unwrap();
        let (at, texel) = (corners[0].pos, corners[0].texel);
        assert!((at.0 - 75.0).abs() < 0.01 && (at.1 - 100.0).abs() < 0.01 && texel == (0.0, 0.0), "{corners:?}");
    }

    #[test]
    fn a_line_pixie_goes_from_corner_to_corner() {
        let mut res = UiResources::empty();
        let xml = r#"<Forms><Form Name="P" RAnchorOffset="200" BAnchorOffset="100"><Pixie/></Form></Forms>"#;
        let mut tree = WindowTree::default();
        let id = tree.create_form(&FormDoc::parse(xml).unwrap().forms[0], Parent::Default, None, &res);
        // Up and to the left, 30 by 40.
        let pixie = &mut tree.get_mut(id).unwrap().pixies[0];
        (pixie.offsets, pixie.line) = ([50.0, 60.0, 20.0, 20.0], Some(2.0));
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        let corners: Vec<_> = list.corners(0).unwrap().iter().map(|c| (c.pos.0.round(), c.pos.1.round())).collect();
        assert_eq!(corners, [(49.0, 61.0), (19.0, 21.0), (21.0, 19.0), (51.0, 59.0)]);
    }

    #[test]
    fn templates_draw_their_border_and_background() {
        let count = |attrs: &str| templated(attrs).2.quads.len();
        assert_eq!(count(r#"Template="Single""#), 0);
        // Only the ring, until the template is the background too.
        assert_eq!(count(r#"Template="Single" Border="1""#), 8);
        assert_eq!(count(r#"Template="Single" Border="1" UseTemplateBG="1""#), 9);
        // An adornment needs the flags it names, not a border.
        assert_eq!(count(r#"Template="Single" Sizable="1""#), 1);
        // A client frame takes the middle's place, inside the border.
        let (_, _, list) = templated(r#"Template="Client" Border="1" UseTemplateBG="1""#);
        assert_eq!(list.quads.len(), 9);
        assert_eq!(list.quads[8].dst, Rect::new(4.0, 4.0, 96.0, 96.0));
    }

    #[test]
    fn labels_and_prompts_take_the_forms_colours_and_margins() {
        // Shaped like the Quest Log's FINISHED, the satchel's check box and an ordinary tab.
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="P" RAnchorOffset="200" BAnchorOffset="100">
                <Control Class="Button" Name="Radio" ButtonType="Check" DrawAsCheckbox="1" ButtonTextXMargin="2" TextColor="ff102030"
                    NormalTextColor="ff000001" PressedTextColor="ff000002" RAnchorOffset="100" BAnchorOffset="30"/>
                <Control Class="Button" Name="Plain" ButtonType="Check" DrawAsCheckbox="1" CheckboxRight="1" RAnchorOffset="100" BAnchorOffset="30"/>
                <Control Class="Button" Name="Tab" ButtonType="Check" TextColor="ff102030" NormalTextColor="ff000001" PressedTextColor="ff000002"/>
                <Control Class="EditBox" Name="Search" Prompt="Search" TextColor="ff102030"/>
                <Control Class="EditBox" Name="Chat" Prompt="Say" PromptColor="ff000003"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        let res = UiResources::empty();
        let p = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        let window = |name: &str| tree.get(tree.find_child(p, name).unwrap()).unwrap();
        let color = |name: &str, s| default_text_color(window(name), Some(s));
        let hex = |s: &str| res.colors.resolve(s).unwrap();
        for state in [ButtonState::Normal, ButtonState::Pressed] {
            assert_eq!(color("Radio", state), hex("ff102030"));
        }
        assert_eq!(color("Tab", ButtonState::Normal), hex("ff000001"));
        assert_eq!(color("Tab", ButtonState::Pressed), hex("ff000002"));

        let button = |name: &str| window(name).button.as_ref().unwrap();
        assert_eq!((button("Radio").text_margin, button("Plain").text_margin), ((2.0, 0.0), (5.0, 0.0)));
        let rect = Rect::new(0.0, 0.0, 100.0, 30.0);
        let left = checkbox_rects(button("Radio"), rect, rect, (20.0, 20.0));
        assert_eq!(left, (Rect::new(0.0, 5.0, 20.0, 25.0), Rect::new(20.0, 0.0, 100.0, 30.0)));
        let right = checkbox_rects(button("Plain"), rect, rect, (20.0, 20.0));
        assert_eq!(right, (Rect::new(80.0, 5.0, 100.0, 25.0), Rect::new(0.0, 0.0, 80.0, 30.0)));

        let prompt = |name: &str| window(name).edit.as_ref().unwrap().prompt_color;
        assert_eq!((prompt("Search"), prompt("Chat")), (hex("ff808080"), hex("ff000003")));
    }

    #[test]
    fn the_window_sprite_fills_the_client_rect() {
        let (tree, p, list) = templated(r#"Template="Single" Border="1" Picture="1" Sprite="S:Box""#);
        assert_eq!(tree.get(p).unwrap().client, Rect::new(4.0, 4.0, 96.0, 96.0));
        assert_eq!(list.quads.last().unwrap().dst, Rect::new(4.0, 4.0, 96.0, 96.0));
    }

    #[test]
    fn a_text_is_written_out_along_its_lines() {
        let mut res = UiResources::empty();
        let image = |w: u32| format!(r#"<IMG Image="S" Width="{w}" Height="10"/>"#);
        let doc = crate::aml::parse(&format!("<P>{}{}</P><P>{}</P>", image(30), image(20), image(10)));
        let layouts = layout_aml(&mut res, &doc, "C", Color::WHITE, 500.0);
        let shown = |width: f32| {
            let mut layouts = layouts.clone();
            typed_so_far(&mut layouts, width);
            layouts.iter().map(|(l, _)| l.images.len()).collect::<Vec<_>>()
        };
        assert_eq!([shown(29.0), shown(30.0), shown(50.0), shown(60.0)], [[0, 0], [1, 0], [2, 0], [2, 1]]);
    }
}
