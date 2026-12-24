use std::time::{Duration, Instant};

const CLOCK_HZ: u64 = 4_194_304;
const CYCLES_PER_FRAME: u64 = 70_224;
const FRAME: Duration = Duration::from_nanos(CYCLES_PER_FRAME * 1_000_000_000 / CLOCK_HZ);
const MAX_LAG: Duration = Duration::from_nanos(4 * FRAME.as_nanos() as u64);

/// Limits emulation to hardware speed (about 59.73 frames per second).
pub struct FramePacer {
    cycles: u64,
    deadline: Instant,
}

impl FramePacer {
    pub fn new() -> Self {
        FramePacer { cycles: 0, deadline: Instant::now() + FRAME }
    }

    /// Accounts for emulated cycles. Once per frame's worth, sleeps until that
    /// frame is due and returns true.
    pub fn tick(&mut self, cycles: u16) -> bool {
        if !self.add_cycles(cycles) {
            return false;
        }
        if let Some(delay) = self.advance(Instant::now()) {
            std::thread::sleep(delay);
        }
        true
    }

    fn add_cycles(&mut self, cycles: u16) -> bool {
        self.cycles += cycles as u64;
        if self.cycles < CYCLES_PER_FRAME {
            return false;
        }
        self.cycles -= CYCLES_PER_FRAME;
        true
    }

    /// Returns how long to wait for the current deadline and schedules the next.
    /// Deadlines are absolute, so a late wake-up shortens the following wait.
    fn advance(&mut self, now: Instant) -> Option<Duration> {
        let delay = self.deadline.checked_duration_since(now);
        if now > self.deadline + MAX_LAG {
            // stalled (e.g. system sleep): resync instead of racing to catch up
            self.deadline = now;
        }
        self.deadline += FRAME;
        delay
    }
}

#[cfg(test)]
mod tests {
    use super::{FramePacer, CYCLES_PER_FRAME, FRAME};
    use std::time::Duration;

    #[test]
    fn frame_completes_after_a_frame_of_cycles_and_keeps_the_remainder() {
        let mut pacer = FramePacer::new();
        let steps = CYCLES_PER_FRAME / 20;

        assert_eq!((0..steps).filter(|_| pacer.add_cycles(20)).count(), 0);
        assert!(pacer.add_cycles(20));
        assert_eq!(pacer.cycles, (steps + 1) * 20 - CYCLES_PER_FRAME);
    }

    #[test]
    fn late_wake_up_shortens_the_next_wait() {
        let mut pacer = FramePacer::new();
        let due = pacer.deadline;
        let late = Duration::from_millis(3);

        assert_eq!(pacer.advance(due - FRAME), Some(FRAME));
        assert_eq!(pacer.advance(due + late), Some(FRAME - late));
    }

    #[test]
    fn long_stall_resyncs_instead_of_catching_up() {
        let mut pacer = FramePacer::new();
        let now = pacer.deadline + Duration::from_secs(10);

        assert_eq!(pacer.advance(now), None);
        assert_eq!(pacer.advance(now), Some(FRAME));
    }
}
