//! Sensor orientation and rotation: maps sensor deltas to pointer deltas.
//!
//! Applied in order: swap X/Y, invert X, invert Y, then rotate by
//! `rotation_deg` (positive turns the pointer's motion clockwise on screen,
//! for a mouse held turned anticlockwise). Orientation fixes how the sensor
//! is mounted (porting to other boards); rotation suits the user's grip.
//!
//! Rotation uses Q14 fixed point and carries the fractional remainder to
//! the next delta, so slow movement is neither lost nor biased.
//!
//! Separate X/Y CPI normally comes from the sensor's own resolution
//! registers, so it applies along the mouse's axes, before rotation. With
//! [`SensorConfig::screen_y`] and a rotation, it applies along the screen's
//! axes instead ([`cpi_plan`]): the sensor runs at the higher CPI and
//! [`Scale`] reduces the other screen axis after rotation, again carrying
//! the remainder. It never scales up, so motion never gets coarser than the
//! sensor measured.

/// Encoded size of [`SensorConfig`].
pub const CONFIG_LEN: usize = 3;
/// Largest rotation magnitude, degrees.
pub const MAX_ROTATION: i16 = 180;

const SWAP_XY: u8 = 1 << 0;
const INVERT_X: u8 = 1 << 1;
const INVERT_Y: u8 = 1 << 2;
const SCREEN_Y: u8 = 1 << 3;

/// Device-wide sensor orientation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SensorConfig {
    pub swap_xy: bool,
    pub invert_x: bool,
    pub invert_y: bool,
    /// −180..=180 degrees.
    pub rotation_deg: i16,
    /// Separate Y CPI is along the screen's vertical rather than the
    /// mouse's forward/back axis (only differs with a rotation).
    pub screen_y: bool,
}

impl SensorConfig {
    /// `[flags (bit 0 swap, 1 invert X, 2 invert Y, 3 screen Y),
    /// rotation (i16 LE)]`.
    pub fn encode(&self) -> [u8; CONFIG_LEN] {
        let flags = (self.swap_xy as u8 * SWAP_XY)
            | (self.invert_x as u8 * INVERT_X)
            | (self.invert_y as u8 * INVERT_Y)
            | (self.screen_y as u8 * SCREEN_Y);
        let r = self.rotation_deg.to_le_bytes();
        [flags, r[0], r[1]]
    }

    pub fn decode(b: &[u8]) -> Option<Self> {
        if b.len() != CONFIG_LEN || b[0] & !(SWAP_XY | INVERT_X | INVERT_Y | SCREEN_Y) != 0 {
            return None;
        }
        let rotation_deg = i16::from_le_bytes([b[1], b[2]]);
        if !(-MAX_ROTATION..=MAX_ROTATION).contains(&rotation_deg) {
            return None;
        }
        Some(Self {
            swap_xy: b[0] & SWAP_XY != 0,
            invert_x: b[0] & INVERT_X != 0,
            invert_y: b[0] & INVERT_Y != 0,
            rotation_deg,
            screen_y: b[0] & SCREEN_Y != 0,
        })
    }
}

/// sin(0°..=90°) × 2^14.
#[rustfmt::skip]
const SIN_Q14: [i32; 91] = [
    0, 286, 572, 857, 1143, 1428, 1713, 1997, 2280, 2563, 2845, 3126, 3406, 3686, 3964, 4240,
    4516, 4790, 5063, 5334, 5604, 5872, 6138, 6402, 6664, 6924, 7182, 7438, 7692, 7943, 8192,
    8438, 8682, 8923, 9162, 9397, 9630, 9860, 10087, 10311, 10531, 10749, 10963, 11174, 11381,
    11585, 11786, 11982, 12176, 12365, 12551, 12733, 12911, 13085, 13255, 13421, 13583, 13741,
    13894, 14044, 14189, 14330, 14466, 14598, 14726, 14849, 14968, 15082, 15191, 15296, 15396,
    15491, 15582, 15668, 15749, 15826, 15897, 15964, 16026, 16083, 16135, 16182, 16225, 16262,
    16294, 16322, 16344, 16362, 16374, 16382, 16384,
];

/// sin and cos of `deg` (any value), Q14.
fn sin_cos(deg: i16) -> (i32, i32) {
    let d = i32::from(deg).rem_euclid(360);
    let sin = |d: i32| match d {
        0..=90 => SIN_Q14[d as usize],
        91..=180 => SIN_Q14[(180 - d) as usize],
        181..=270 => -SIN_Q14[(d - 180) as usize],
        _ => -SIN_Q14[(360 - d) as usize],
    };
    (sin(d), sin((d + 90) % 360))
}

/// Applies a [`SensorConfig`] to a stream of deltas.
#[derive(Clone, Copy, Debug)]
pub struct Orientation {
    cfg: SensorConfig,
    sin: i32,
    cos: i32,
    /// Fractional remainders (Q14).
    rx: i32,
    ry: i32,
}

impl Orientation {
    pub fn new(cfg: SensorConfig) -> Self {
        let (sin, cos) = sin_cos(cfg.rotation_deg);
        Self {
            cfg,
            sin,
            cos,
            rx: 0,
            ry: 0,
        }
    }

    pub fn config(&self) -> SensorConfig {
        self.cfg
    }

    /// Sensor deltas → pointer deltas.
    pub fn apply(&mut self, dx: i16, dy: i16) -> (i16, i16) {
        let (mut x, mut y) = (i32::from(dx), i32::from(dy));
        if self.cfg.swap_xy {
            core::mem::swap(&mut x, &mut y);
        }
        if self.cfg.invert_x {
            x = -x;
        }
        if self.cfg.invert_y {
            y = -y;
        }
        if self.cfg.rotation_deg != 0 {
            // Screen coordinates have Y down, so this turns clockwise.
            let fx = x * self.cos - y * self.sin + self.rx;
            let fy = x * self.sin + y * self.cos + self.ry;
            x = fx >> 14;
            y = fy >> 14;
            self.rx = fx - (x << 14);
            self.ry = fy - (y << 14);
        }
        let sat = |v: i32| v.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        (sat(x), sat(y))
    }
}

/// Where the CPI for pointer axes `x`, `y` comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CpiPlan {
    /// CPI for the sensor's own X and Y resolution registers.
    pub sensor: (u16, u16),
    /// Software scaling after rotation: `(x, y, from)` reduces each screen
    /// axis from `from` CPI to `x` / `y` CPI ([`Scale`]).
    pub scale: (u16, u16, u16),
}

/// How to get pointer CPI `x` × `y` with orientation `cfg`.
pub fn cpi_plan(cfg: &SensorConfig, x: u16, y: u16) -> CpiPlan {
    if cfg.screen_y && cfg.rotation_deg != 0 && x != y {
        let m = x.max(y);
        CpiPlan {
            sensor: (m, m),
            scale: (x, y, m),
        }
    } else {
        // Pointer X/Y are the sensor's, swapped with them.
        let sensor = if cfg.swap_xy { (y, x) } else { (x, y) };
        CpiPlan {
            sensor,
            scale: (1, 1, 1),
        }
    }
}

/// Scales pointer deltas down by `x / from` and `y / from`, carrying the
/// remainders so no movement is lost.
#[derive(Clone, Copy, Debug)]
pub struct Scale {
    params: (u16, u16, u16),
    rx: i32,
    ry: i32,
}

impl Scale {
    /// `params` from [`CpiPlan::scale`]; `x` and `y` must not exceed `from`.
    pub fn new(params: (u16, u16, u16)) -> Self {
        Self {
            params,
            rx: 0,
            ry: 0,
        }
    }

    pub fn params(&self) -> (u16, u16, u16) {
        self.params
    }

    pub fn apply(&mut self, dx: i16, dy: i16) -> (i16, i16) {
        let (x, y, from) = self.params;
        if x == from && y == from {
            return (dx, dy);
        }
        let from = i32::from(from.max(1));
        let step = |v: i16, num: u16, rem: &mut i32| {
            let t = i32::from(v) * i32::from(num) + *rem;
            let q = t.div_euclid(from);
            *rem = t - q * from;
            q.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
        };
        (step(dx, x, &mut self.rx), step(dy, y, &mut self.ry))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_round_trips_and_is_validated() {
        let c = SensorConfig {
            swap_xy: true,
            invert_x: false,
            invert_y: true,
            rotation_deg: -15,
            screen_y: true,
        };
        assert_eq!(c.encode()[0], 0b1101);
        assert_eq!(SensorConfig::decode(&c.encode()), Some(c));
        assert_eq!(SensorConfig::decode(&[16, 0, 0]), None);
        assert_eq!(SensorConfig::decode(&[0, 181, 0]), None);
        assert_eq!(SensorConfig::decode(&[0, 0]), None);
        assert_eq!(SensorConfig::default().encode(), [0, 0, 0]);
    }

    #[test]
    fn default_passes_through() {
        let mut o = Orientation::new(SensorConfig::default());
        assert_eq!(o.apply(5, -7), (5, -7));
        assert_eq!(o.apply(i16::MIN, i16::MAX), (i16::MIN, i16::MAX));
    }

    #[test]
    fn swap_and_invert() {
        let mut o = Orientation::new(SensorConfig {
            swap_xy: true,
            invert_x: true,
            ..SensorConfig::default()
        });
        assert_eq!(o.apply(3, 4), (-4, 3));
        // Inverting i16::MIN saturates.
        assert_eq!(o.apply(0, i16::MIN), (i16::MAX, 0));
    }

    #[test]
    fn right_angles_are_exact() {
        let mut o = Orientation::new(SensorConfig {
            rotation_deg: 90,
            ..SensorConfig::default()
        });
        // Right → down on screen (clockwise).
        assert_eq!(o.apply(10, 0), (0, 10));
        let mut o = Orientation::new(SensorConfig {
            rotation_deg: 180,
            ..SensorConfig::default()
        });
        assert_eq!(o.apply(10, -3), (-10, 3));
        let mut o = Orientation::new(SensorConfig {
            rotation_deg: -90,
            ..SensorConfig::default()
        });
        assert_eq!(o.apply(10, 0), (0, -10));
    }

    #[test]
    fn slow_rotated_motion_keeps_its_fractions() {
        let mut o = Orientation::new(SensorConfig {
            rotation_deg: 30,
            ..SensorConfig::default()
        });
        let (mut x, mut y) = (0i32, 0i32);
        for _ in 0..1000 {
            let (dx, dy) = o.apply(1, 0);
            x += i32::from(dx);
            y += i32::from(dy);
        }
        // 1000 × (cos 30°, sin 30°) = (866, 500), within rounding.
        assert!((865..=867).contains(&x), "{x}");
        assert!((499..=501).contains(&y), "{y}");
    }

    #[test]
    fn cpi_plan_uses_registers_unless_screen_y_with_rotation() {
        let mut c = SensorConfig::default();
        assert_eq!(cpi_plan(&c, 1600, 400).sensor, (1600, 400));
        c.swap_xy = true;
        assert_eq!(cpi_plan(&c, 1600, 400).sensor, (400, 1600));
        c.screen_y = true; // no rotation: the same as mouse-relative
        assert_eq!(cpi_plan(&c, 1600, 400).sensor, (400, 1600));
        c.rotation_deg = 20;
        let p = cpi_plan(&c, 1600, 400);
        assert_eq!(p, CpiPlan { sensor: (1600, 1600), scale: (1600, 400, 1600) });
        // Equal X and Y never need scaling.
        assert_eq!(cpi_plan(&c, 800, 800).scale, (1, 1, 1));
    }

    #[test]
    fn scale_carries_remainders_both_ways() {
        let mut s = Scale::new((1600, 400, 1600));
        let (mut x, mut y) = (0i32, 0i32);
        for i in 0..1000 {
            let d = if i % 2 == 0 { 3 } else { -1 }; // net +1000 on each axis
            let (dx, dy) = s.apply(d, d);
            x += i32::from(dx);
            y += i32::from(dy);
        }
        assert_eq!((x, y), (1000, 250));
        // Identity passes through untouched.
        let mut id = Scale::new((1, 1, 1));
        assert_eq!(id.apply(i16::MIN, 7), (i16::MIN, 7));
    }

    #[test]
    fn screen_y_slows_screen_vertical_at_any_rotation() {
        // 90° rotation, X 1600 × Y 400 on screen: the mouse's forward motion
        // becomes horizontal and stays fast; its sideways motion becomes
        // vertical and is slowed.
        let cfg = SensorConfig { rotation_deg: 90, screen_y: true, ..SensorConfig::default() };
        let plan = cpi_plan(&cfg, 1600, 400);
        let (mut o, mut s) = (Orientation::new(cfg), Scale::new(plan.scale));
        let (rx, ry) = o.apply(1600, 0); // 1 inch sideways at 1600 CPI
        assert_eq!(s.apply(rx, ry), (0, 400));
        let (rx, ry) = o.apply(0, -1600); // 1 inch forward
        assert_eq!(s.apply(rx, ry), (1600, 0));
    }

    #[test]
    fn sin_cos_quadrants() {
        assert_eq!(sin_cos(0), (0, 16384));
        assert_eq!(sin_cos(90), (16384, 0));
        assert_eq!(sin_cos(-90), (-16384, 0));
        assert_eq!(sin_cos(180), (0, -16384));
        assert_eq!(sin_cos(-30), (-8192, 14189));
    }
}
