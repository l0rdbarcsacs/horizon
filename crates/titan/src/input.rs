use std::{
    collections::HashSet,
    f64::consts::{PI, TAU},
};

use horizon_physics::{horizon, Camera};
use winit::{
    dpi::PhysicalPosition,
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
};

pub(super) const HELP: &str = "Drag or arrows: orbit • Right drag: look • Wheel: zoom • W/S: dolly • Z/X: roll\nF: free flight (drag to look, WASD to move, Q/E down/up, Shift to boost)\nSpace: pause time • R: reset • P: save PNG • Esc: quit";

const POLE: f64 = 1.0_f64.to_radians();
const PITCH: f64 = 89.0_f64.to_radians();
const MAX_RADIUS: f64 = 4096.0;

pub(super) fn radius_range(spin: f64) -> std::ops::RangeInclusive<f64> {
    horizon(spin) + 0.05..=MAX_RADIUS
}

pub(super) enum Action {
    Idle,
    Redraw,
    Capture,
    Quit,
}

pub(super) struct Controls {
    pub camera: Camera,
    pub paused: bool,
    pub elapsed: f64,
    pub free: bool,
    launch: Camera,
    start_paused: bool,
    cursor: Option<PhysicalPosition<f64>>,
    drag: Option<MouseButton>,
    held: HashSet<KeyCode>,
    boost: bool,
}

impl Controls {
    pub fn new(camera: Camera, paused: bool) -> Self {
        Self {
            camera,
            paused,
            elapsed: 0.0,
            free: false,
            launch: camera,
            start_paused: paused,
            cursor: None,
            drag: None,
            held: HashSet::new(),
            boost: false,
        }
    }

    pub fn moving(&self) -> bool {
        !self.held.is_empty()
    }

    pub fn event(&mut self, event: &WindowEvent, height: u32) -> Action {
        match event {
            WindowEvent::Focused(false) => {
                self.held.clear();
                self.boost = false;
                self.cursor = None;
                self.drag = None;
            }
            WindowEvent::ModifiersChanged(modifiers) => self.boost = modifiers.state().shift_key(),
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } if !event.repeat => {
                let PhysicalKey::Code(key) = event.physical_key else {
                    return Action::Idle;
                };
                if event.state == ElementState::Released {
                    self.held.remove(&key);
                    return Action::Idle;
                }
                match key {
                    KeyCode::Escape => return Action::Quit,
                    KeyCode::KeyP => return Action::Capture,
                    KeyCode::Space => self.paused = !self.paused,
                    KeyCode::KeyR => *self = Self::new(self.launch, self.start_paused),
                    KeyCode::KeyF => {
                        self.free = !self.free;
                        if !self.free {
                            self.camera.yaw = 0.0;
                            self.camera.pitch = 0.0;
                        }
                    }
                    KeyCode::ArrowLeft
                    | KeyCode::ArrowRight
                    | KeyCode::ArrowUp
                    | KeyCode::ArrowDown
                    | KeyCode::KeyW
                    | KeyCode::KeyS
                    | KeyCode::KeyA
                    | KeyCode::KeyD
                    | KeyCode::KeyQ
                    | KeyCode::KeyE
                    | KeyCode::KeyZ
                    | KeyCode::KeyX => {
                        self.held.insert(key);
                    }
                    _ => return Action::Idle,
                }
                return Action::Redraw;
            }
            WindowEvent::MouseInput {
                state,
                button: button @ (MouseButton::Left | MouseButton::Right),
                ..
            } => {
                if *state == ElementState::Pressed {
                    self.drag = Some(*button);
                } else if self.drag == Some(*button) {
                    self.drag = None;
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.cursor = None;
                self.drag = None;
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let (Some(old), Some(button)) = (self.cursor.replace(*position), self.drag) {
                    let look = self.free || button == MouseButton::Right;
                    let gain = if look { self.camera.fov } else { PI } / f64::from(height.max(1));
                    turn(
                        &mut self.camera,
                        (position.x - old.x) * gain,
                        (position.y - old.y) * gain,
                        look,
                    );
                    return Action::Redraw;
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, y) => f64::from(*y),
                    MouseScrollDelta::PixelDelta(p) => p.y / 60.0,
                };
                self.camera.fov =
                    (self.camera.fov * (-0.12 * lines).exp()).clamp(POLE, 170.0_f64.to_radians());
                return Action::Redraw;
            }
            _ => {}
        }
        Action::Idle
    }

    pub fn advance(&mut self, seconds: f64) {
        if !self.moving() {
            return;
        }
        let step = seconds * if self.boost { 2.0 } else { 0.65 };
        let axis = |positive, negative| {
            (i32::from(self.held.contains(&positive)) - i32::from(self.held.contains(&negative)))
                as f64
        };
        let dx = axis(KeyCode::ArrowRight, KeyCode::ArrowLeft);
        let dy = axis(KeyCode::ArrowDown, KeyCode::ArrowUp);
        let forward = axis(KeyCode::KeyW, KeyCode::KeyS);
        let right = axis(KeyCode::KeyD, KeyCode::KeyA);
        let up = axis(KeyCode::KeyE, KeyCode::KeyQ);
        let c = &mut self.camera;
        c.roll = wrap(c.roll + step * axis(KeyCode::KeyX, KeyCode::KeyZ));
        if self.free {
            turn(c, step * dx, step * dy, true);
            let gain = step / forward.hypot(right).hypot(up).max(1.0);
            fly(c, forward * gain, right * gain, up * gain);
        } else {
            turn(c, step * (dx + right), step * (dy - up), false);
            c.radius *= (-step * forward).exp();
        }
        let range = radius_range(c.spin);
        c.radius = c.radius.clamp(*range.start(), *range.end());
    }
}

fn wrap(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}

fn turn(c: &mut Camera, dx: f64, dy: f64, look: bool) {
    if look {
        c.yaw = wrap(c.yaw + dx);
        c.pitch = (c.pitch - dy).clamp(-PITCH, PITCH);
    } else {
        c.azimuth = wrap(c.azimuth + dx);
        c.inclination = (c.inclination + dy).clamp(POLE, PI - POLE);
    }
}

// Move in screen axes without introducing a fictitious relativistic boost. As
// in Flight on the web, transport both sight and right to the new meridian so
// that strafing preserves world orientation rather than orbiting the hole.
fn fly(c: &mut Camera, forward: f64, right: f64, up: f64) {
    if forward == 0.0 && right == 0.0 && up == 0.0 {
        return;
    }
    let (sy, cy) = c.yaw.sin_cos();
    let (sp, cp) = c.pitch.sin_cos();
    let (sr, cr) = c.roll.sin_cos();
    let sight = [-cy * cp, -sp, sy * cp];
    let horizontal = [sy, 0.0, cy];
    let vertical = [cy * sp, -cp, -sy * sp];
    let screen_right = std::array::from_fn(|i| cr * horizontal[i] + sr * vertical[i]);
    let [dr, down, across] = std::array::from_fn(|i| {
        forward * sight[i] + right * screen_right[i] + up * (cr * vertical[i] - sr * horizontal[i])
    });
    let (st, ct) = c.inclination.sin_cos();
    let meridian = |[r, t, p]: [f64; 3]| [st * r + ct * t, p, ct * r - st * t];
    let [x, y, z] = meridian([1.0 + dr, down, across]);
    let rho = x.hypot(y);
    let delta = y.atan2(x);
    c.radius *= rho.hypot(z);
    c.azimuth = wrap(c.azimuth + delta);
    c.inclination = rho.atan2(z).clamp(POLE, PI - POLE);
    let (sd, cd) = delta.sin_cos();
    let (st, ct) = c.inclination.sin_cos();
    let transport = |axis| {
        let [x, y, z] = meridian(axis);
        let radial = cd * x + sd * y;
        [st * radial + ct * z, ct * radial - st * z, cd * y - sd * x]
    };
    let [r, t, p] = transport(sight);
    c.yaw = p.atan2(-r);
    c.pitch = (-t).atan2(r.hypot(p)).clamp(-PITCH, PITCH);
    let [r, t, p] = transport(screen_right);
    let (sy, cy) = c.yaw.sin_cos();
    let (sp, cp) = c.pitch.sin_cos();
    c.roll = (sp * (cy * r - sy * p) - cp * t).atan2(sy * r + cy * p);
}
