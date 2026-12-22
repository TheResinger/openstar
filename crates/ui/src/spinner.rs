//! The `Spinner` window class (constructor 0x140173e2c, method table `0x140c58200`): a number between two limits with
//! an arrow up and one down.
//!
//! Its form attributes (`Min`, `Max`), its template and its one stock use, the Vendor addon's `AmountValue`, are data;
//! the class's code has not been read, so the rest is **PROVISIONAL**:
//! - the arrows are the template's vertical scroll bar buttons, one above the other at the right end (where the
//!   addon's `AmountBlocker` darkens them), the number is drawn in the rest;
//! - a left press on an arrow, or a notch of the wheel, steps the value by 1; holding one does not repeat
//!   (`SetIncRates`), and the number cannot be typed;
//! - a step the user makes fires `SpinnerChanged(fNewValue, fOldValue)`, as a SliderBar's change does; `SetValue` and
//!   `SetMinMax` fire nothing.

use std::cell::Cell;

use crate::geom::Rect;
use crate::input::MouseButton;
use crate::resources::UiResources;
use crate::slider::sprite_size;
use crate::tree::{EventArg, WindowId, WindowTree};

#[derive(Debug, Clone, Default)]
pub struct SpinnerData {
    pub min: f64,
    pub max: f64,
    pub value: f64,
    /// The arrows' sprites: the template's `VScroll` `DecButton` and `IncButton`.
    pub up: String,
    pub down: String,
    /// The arrow the mouse holds: up or down.
    pub(crate) held: Option<bool>,
    /// Where the arrows were last drawn, up then down.
    pub(crate) arrows: Cell<Option<[Rect; 2]>>,
}

impl SpinnerData {
    pub fn set_value(&mut self, v: f64) {
        self.value = v.min(self.max).max(self.min);
    }

    pub fn set_min_max(&mut self, min: f64, max: f64) {
        (self.min, self.max) = (min, max);
        self.set_value(self.value);
    }

    /// The number as it is drawn.
    pub fn text(&self) -> String {
        self.value.to_string()
    }

    /// The arrows' places in `client`.
    pub fn arrow_rects(&self, res: &UiResources, client: Rect) -> [Rect; 2] {
        let width = sprite_size(res, &self.up).0.max(sprite_size(res, &self.down).0);
        let (left, middle) = (client.right - width, (client.top + client.height() / 2.0).floor());
        [Rect::new(left, client.top, client.right, middle), Rect::new(left, middle, client.right, client.bottom)]
    }
}

impl WindowTree {
    /// A left press on one of a spinner's arrows.
    pub(crate) fn spinner_press(&mut self, id: WindowId, button: MouseButton) {
        let (x, y) = self.mouse();
        let Some(s) = self.get(id).and_then(|w| w.spinner.as_ref()) else { return };
        let Some([up, down]) = s.arrows.get().filter(|_| button == MouseButton::Left) else { return };
        let held = up.contains(x, y);
        if !held && !down.contains(x, y) {
            return;
        }
        self.spinner_step(id, if held { 1.0 } else { -1.0 });
        if let Some(s) = self.get_mut(id).and_then(|w| w.spinner.as_mut()) {
            s.held = Some(held);
        }
    }

    pub(crate) fn spinner_release(&mut self, id: WindowId) {
        if let Some(s) = self.get_mut(id).and_then(|w| w.spinner.as_mut()) {
            s.held = None;
        }
    }

    /// The user's change of a spinner's value; false when the window is none.
    pub(crate) fn spinner_step(&mut self, id: WindowId, by: f64) -> bool {
        let Some(s) = self.get_mut(id).and_then(|w| w.spinner.as_mut()) else { return false };
        let old = s.value;
        s.set_value(old + by);
        let new = s.value;
        if new != old {
            self.push_event("SpinnerChanged", id, vec![EventArg::Num(new), EventArg::Num(old)]);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::FormDoc;
    use crate::tree::Parent;

    #[test]
    fn arrows_step_between_the_limits() {
        let xml = r#"<Forms><Form Class="Spinner" Name="N" Min="1" Max="2" RAnchorOffset="60" BAnchorOffset="20"/></Forms>"#;
        let doc = FormDoc::parse(xml).unwrap();
        let (mut tree, res) = (WindowTree::default(), UiResources::empty());
        tree.set_screen_size(100.0, 100.0);
        let id = tree.create_form(&doc.form("N").unwrap(), Parent::Default, Some(1), &res);
        tree.layout(&res);
        let value = |t: &WindowTree| t.get(id).unwrap().spinner.as_ref().unwrap().value;
        assert_eq!(value(&tree), 1.0);
        let (up, down) = (Rect::new(40.0, 0.0, 60.0, 10.0), Rect::new(40.0, 10.0, 60.0, 20.0));
        tree.get(id).unwrap().spinner.as_ref().unwrap().arrows.set(Some([up, down]));
        let mut press = |y| {
            tree.mouse_move(50.0, y);
            tree.mouse_button(MouseButton::Left, true);
            tree.mouse_button(MouseButton::Left, false);
            let events = tree.take_events().into_iter().filter(|e| e.name == "SpinnerChanged");
            (value(&tree), events.map(|e| e.args).collect::<Vec<_>>())
        };
        assert_eq!(press(5.0), (2.0, vec![vec![EventArg::Num(2.0), EventArg::Num(1.0)]]));
        // At its limit it stays, with no event.
        assert_eq!(press(5.0), (2.0, vec![]));
        assert_eq!(press(15.0).0, 1.0);
    }
}
