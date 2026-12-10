//! DPI (CPI) stage selection.

/// An RGB colour (8-bit PWM per channel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// One DPI stage: sensor CPI and the LED colour that indicates it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stage {
    pub cpi: u16,
    pub colour: Rgb,
}

/// Default stages (`sensor.md`: 800 / 1600 / 3200 / 6400).
pub const DEFAULT_STAGES: [Stage; 4] = [
    Stage {
        cpi: 800,
        colour: Rgb::new(255, 0, 0),
    },
    Stage {
        cpi: 1600,
        colour: Rgb::new(0, 255, 0),
    },
    Stage {
        cpi: 3200,
        colour: Rgb::new(0, 0, 255),
    },
    Stage {
        cpi: 6400,
        colour: Rgb::new(255, 0, 255),
    },
];

/// Index of the default stage at power-up (1600 CPI).
pub const DEFAULT_STAGE: usize = 1;

/// Stage selector. `up`/`down` saturate at the ends (like most mice);
/// `cycle` wraps around (used for the single underside button).
#[derive(Clone, Debug)]
pub struct DpiStages<const N: usize> {
    stages: [Stage; N],
    index: usize,
}

impl<const N: usize> DpiStages<N> {
    pub const fn new(stages: [Stage; N], initial: usize) -> Self {
        assert!(N > 0);
        let index = if initial < N { initial } else { N - 1 };
        Self { stages, index }
    }

    pub fn current(&self) -> Stage {
        self.stages[self.index]
    }

    pub fn index(&self) -> usize {
        self.index
    }

    /// Next stage, saturating. Returns true if the stage changed.
    pub fn up(&mut self) -> bool {
        if self.index + 1 < N {
            self.index += 1;
            true
        } else {
            false
        }
    }

    /// Previous stage, saturating. Returns true if the stage changed.
    pub fn down(&mut self) -> bool {
        if self.index > 0 {
            self.index -= 1;
            true
        } else {
            false
        }
    }

    /// Next stage, wrapping. Returns true if the stage changed (false only
    /// when there is a single stage).
    pub fn cycle(&mut self) -> bool {
        let old = self.index;
        self.index = (self.index + 1) % N;
        old != self.index
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_at_default() {
        let d = DpiStages::new(DEFAULT_STAGES, DEFAULT_STAGE);
        assert_eq!(d.current().cpi, 1600);
    }

    #[test]
    fn up_down_saturate() {
        let mut d = DpiStages::new(DEFAULT_STAGES, 0);
        assert!(!d.down());
        assert_eq!(d.current().cpi, 800);
        assert!(d.up() && d.up() && d.up());
        assert_eq!(d.current().cpi, 6400);
        assert!(!d.up());
        assert_eq!(d.current().cpi, 6400);
        assert!(d.down());
        assert_eq!(d.current().cpi, 3200);
    }

    #[test]
    fn cycle_wraps() {
        let mut d = DpiStages::new(DEFAULT_STAGES, 2);
        let seen: Vec<u16> = (0..5)
            .map(|_| {
                d.cycle();
                d.current().cpi
            })
            .collect();
        assert_eq!(seen, [6400, 800, 1600, 3200, 6400]);
    }

    #[test]
    fn single_stage_cycle_reports_no_change() {
        let mut d = DpiStages::new([DEFAULT_STAGES[0]], 0);
        assert!(!d.cycle());
    }

    #[test]
    fn out_of_range_initial_clamps() {
        let d = DpiStages::new(DEFAULT_STAGES, 99);
        assert_eq!(d.index(), 3);
    }
}
