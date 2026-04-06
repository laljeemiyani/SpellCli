//! Mouse input handling

#![allow(dead_code)]

use eframe::egui;

/// Process mouse events for the terminal
pub fn handle_mouse_event(event: &egui::Event) -> Option<MouseAction> {
    match event {
        egui::Event::PointerButton {
            pos,
            button,
            pressed: true,
            modifiers,
        } => Some(MouseAction::Click {
            x: pos.x as u32,
            y: pos.y as u32,
            button: match button {
                egui::PointerButton::Primary => MouseButton::Left,
                egui::PointerButton::Secondary => MouseButton::Right,
                egui::PointerButton::Middle => MouseButton::Middle,
                _ => MouseButton::Left,  // Extra1, Extra2 treated as Left
            },
            ctrl: modifiers.ctrl,
            shift: modifiers.shift,
        }),
        egui::Event::PointerMoved(pos) => Some(MouseAction::Move {
            x: pos.x as u32,
            y: pos.y as u32,
        }),
        egui::Event::MouseWheel {
            unit: _,
            delta,
            modifiers,
        } => Some(MouseAction::Scroll {
            vertical: delta.y,
            horizontal: delta.x,
            ctrl: modifiers.ctrl,
        }),
        _ => None,
    }
}

/// Mouse action types
pub enum MouseAction {
    Click {
        x: u32,
        y: u32,
        button: MouseButton,
        ctrl: bool,
        shift: bool,
    },
    Move {
        x: u32,
        y: u32,
    },
    Scroll {
        vertical: f32,
        horizontal: f32,
        ctrl: bool,
    },
}

/// Mouse button types
pub enum MouseButton {
    Left,
    Right,
    Middle,
}
