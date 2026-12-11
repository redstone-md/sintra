//! Pointer input as a sequence of steps, so a press, the moves of a drag
//! and the release reach the page as separate trusted events. Board games
//! such as chessground move a piece on pointer down, move and up, never on
//! a click.

use crate::domain::error::BrowserError;
use crate::domain::target::{Point, Target};
use std::time::Duration;

/// Fewest intermediate moves of a drag.
pub const MIN_DRAG_STEPS: u32 = 1;
/// Most intermediate moves of a drag.
pub const MAX_DRAG_STEPS: u32 = 50;
/// Intermediate moves of a drag when none are asked for.
pub const DEFAULT_DRAG_STEPS: u32 = 10;
/// Pause after the press and before the release, so pages that start a
/// drag on a timer or animate the pick-up see it.
const HOLD: Duration = Duration::from_millis(60);
/// Pause between two moves of a drag.
const STEP_PAUSE: Duration = Duration::from_millis(16);

/// One step of pointer input with the left button.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PointerStep {
    /// Moves to a viewport point, with the button held when it is down.
    Move(Point),
    /// Presses the left button where the pointer is.
    Down,
    /// Releases the left button where the pointer is.
    Up,
    /// Waits before the next step.
    Pause(Duration),
}

impl PointerStep {
    /// A click at `at`: move, press, release.
    pub fn click(at: Point) -> Vec<Self> {
        vec![Self::Move(at), Self::Down, Self::Up]
    }

    /// A drag from `from` to `to` with `steps` evenly spaced moves in
    /// between, the last of them on `to`.
    pub fn drag(from: Point, to: Point, steps: u32) -> Vec<Self> {
        let steps = steps.clamp(MIN_DRAG_STEPS, MAX_DRAG_STEPS);
        let mut path = vec![Self::Move(from), Self::Down, Self::Pause(HOLD)];
        for i in 1..=steps {
            let t = f64::from(i) / f64::from(steps);
            path.push(Self::Move(Point {
                x: from.x + (to.x - from.x) * t,
                y: from.y + (to.y - from.y) * t,
            }));
            path.push(Self::Pause(STEP_PAUSE));
        }
        path.extend([Self::Pause(HOLD), Self::Up]);
        path
    }
}

/// A drag from one target to another.
#[derive(Debug, Clone, PartialEq)]
pub struct Drag {
    /// Where the button goes down.
    pub from: Target,
    /// Where it is released.
    pub to: Target,
    /// Intermediate moves.
    pub steps: u32,
}

impl Drag {
    /// A drag with `steps` moves, the default when `None`.
    pub fn new(from: Target, to: Target, steps: Option<u32>) -> Result<Self, BrowserError> {
        let steps = steps.unwrap_or(DEFAULT_DRAG_STEPS);
        if !(MIN_DRAG_STEPS..=MAX_DRAG_STEPS).contains(&steps) {
            return Err(BrowserError::Invalid(format!(
                "steps must be from {MIN_DRAG_STEPS} to {MAX_DRAG_STEPS}"
            )));
        }
        Ok(Self { from, to, steps })
    }
}

#[cfg(test)]
mod tests {
    use super::PointerStep;
    use crate::domain::target::Point;

    #[test]
    fn a_drag_presses_moves_in_steps_and_releases_on_the_target() {
        let from = Point { x: 0.0, y: 0.0 };
        let to = Point { x: 100.0, y: 50.0 };
        let path = PointerStep::drag(from, to, 4);
        let moves: Vec<Point> = path
            .iter()
            .filter_map(|step| match step {
                PointerStep::Move(p) => Some(*p),
                _ => None,
            })
            .collect();
        assert_eq!(moves.len(), 5);
        assert_eq!(moves[2], Point { x: 50.0, y: 25.0 });
        assert_eq!(path[1], PointerStep::Down);
        assert_eq!(path.last(), Some(&PointerStep::Up));
        assert_eq!(moves.last(), Some(&to));
    }
}
