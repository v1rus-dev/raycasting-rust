use macroquad::input::{is_key_down, is_key_pressed, is_mouse_button_down, is_mouse_button_pressed, mouse_delta_position, mouse_position, KeyCode, MouseButton};
use std::mem::swap;
use math::vec2::Vec2;

#[derive(Debug, PartialEq, Clone)]
pub struct InputSystem {
    actions: Vec<InputType>,
    mouse_position: Vec2,
    mouse_delta_position: Vec2,
    actions_buffer: Vec<InputType>,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum InputType {
    KeyDownW,
    KeyDownA,
    KeyDownS,
    KeyDownD,
    PressedW,
    PressedA,
    PressedS,
    PressedD,
    PressedLeftMouse,
    PressedRightMouse,
    HoldLeftMouse,
    HoldRightMouse,
}

impl InputSystem {
    /// Срабатывают каждый кадр, пока клавиша зажата
    const HOLD_KEYS: &'static [(KeyCode, InputType)] = &[
        (KeyCode::W, InputType::KeyDownW),
        (KeyCode::A, InputType::KeyDownA),
        (KeyCode::S, InputType::KeyDownS),
        (KeyCode::D, InputType::KeyDownD),
    ];

    /// Срабатывают один кадр в момент нажатия
    const TAP_KEYS: &'static [(KeyCode, InputType)] = &[
        (KeyCode::W, InputType::PressedW),
        (KeyCode::A, InputType::PressedA),
        (KeyCode::S, InputType::PressedS),
        (KeyCode::D, InputType::PressedD),
    ];

    const HOLD_MOUSE: &'static [(MouseButton, InputType)] = &[
        (MouseButton::Left, InputType::HoldLeftMouse),
        (MouseButton::Right, InputType::HoldRightMouse),
    ];

    const TAP_MOUSE: &'static [(MouseButton, InputType)] = &[
        (MouseButton::Left, InputType::PressedLeftMouse),
        (MouseButton::Right, InputType::PressedRightMouse),
    ];

    pub fn new() -> Self {
        Self {
            actions: Vec::with_capacity(16),
            mouse_position: Vec2::ZERO,
            mouse_delta_position: Vec2::ZERO,
            actions_buffer: Vec::with_capacity(16),
        }
    }

    pub fn read_inputs(&mut self) {
        self.read_mouse_position();
        self.read_mouse_delta_position();
        self.actions_buffer.clear();

        Self::process_keys(Self::HOLD_KEYS, is_key_down, &mut self.actions_buffer);
        Self::process_keys(Self::TAP_KEYS, is_key_pressed, &mut self.actions_buffer);
        Self::process_mouse(Self::HOLD_MOUSE, is_mouse_button_down, &mut self.actions_buffer);
        Self::process_mouse(Self::TAP_MOUSE, is_mouse_button_pressed, &mut self.actions_buffer);

        swap(&mut self.actions_buffer, &mut self.actions);
    }

    // ---------- публичный API для игрового кода ----------

    pub fn is_active(&self, action: InputType) -> bool {
        self.actions.contains(&action)
    }

    pub fn actions(&self) -> &[InputType] {
        &self.actions
    }

    pub fn mouse_position(&self) -> Vec2 {
        self.mouse_position
    }

    pub fn mouse_delta_position(&self) -> Vec2 {
        self.mouse_delta_position
    }

    // ---------- внутреннее ----------

    fn read_mouse_position(&mut self) {
        let (x, y) = mouse_position();
        self.mouse_position = Vec2::new(x, y);
    }

    fn read_mouse_delta_position(&mut self) {
        let vec2= mouse_delta_position();
        self.mouse_delta_position = Vec2::new(vec2.x, vec2.y) * -1.0;
    }

    fn process_keys(
        bindings: &[(KeyCode, InputType)],
        check: fn(KeyCode) -> bool,
        buffer: &mut Vec<InputType>,
    ) {
        for &(key, action) in bindings {
            if check(key) {
                buffer.push(action);
            }
        }
    }

    fn process_mouse(
        bindings: &[(MouseButton, InputType)],
        check: fn(MouseButton) -> bool,
        buffer: &mut Vec<InputType>,
    ) {
        for &(button, action) in bindings {
            if check(button) {
                buffer.push(action);
            }
        }
    }
}

impl Default for InputSystem {
    fn default() -> Self {
        Self::new()
    }
}