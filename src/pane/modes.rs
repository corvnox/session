// SPDX-License-Identifier: GPL-3.0-or-later

use super::state::Pane;

impl Pane {
    /// Synchronizes the input encoder's public modes from the kernel.
    pub(crate) fn sync_modes(&mut self) {
        let modes = self.terminal.modes();
        let target = self.encoder.modes_mut();
        target.application_cursor_keys = modes.application_cursor_keys();
        target.application_keypad = modes.application_keypad();
        target.bracketed_paste = modes.bracketed_paste();
        target.focus_events = modes.focus_events();
        target.mouse_sgr = modes.mouse_sgr();
        target.mouse_urxvt = modes.mouse_urxvt();
        target.mouse_utf8 = modes.mouse_utf8();
        target.mouse_pixel = modes.mouse_pixel();
        target.mouse_mode = match modes.mouse_mode() {
            corvnox_kernel::MouseMode::Off => corvnox_input::MouseMode::Off,
            corvnox_kernel::MouseMode::X10 => corvnox_input::MouseMode::X10,
            corvnox_kernel::MouseMode::Normal => corvnox_input::MouseMode::Normal,
            corvnox_kernel::MouseMode::ButtonEvent => corvnox_input::MouseMode::ButtonEvent,
            corvnox_kernel::MouseMode::AnyEvent => corvnox_input::MouseMode::AnyEvent,
        };
    }
}
