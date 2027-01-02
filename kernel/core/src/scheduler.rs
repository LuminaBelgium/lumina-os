//! Scheduling policy: fixed priorities, round-robin within one priority.
//!
//! Holds no registers or stacks, so it runs and is tested on the host. Slot 0 is the
//! context that booted the kernel: it has priority 0, never sleeps and never exits,
//! so there is always something to run.

/// Slot of the boot context.
pub const IDLE: usize = 0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    Free,
    Ready,
    Running,
    /// Blocked until the clock reaches this tick.
    Sleeping(u64),
    /// Waiting for another thread to call [`Scheduler::wake`].
    Blocked,
}

#[derive(Clone, Copy)]
struct Slot {
    state: State,
    priority: u8,
}

pub struct Scheduler<const N: usize> {
    slots: [Slot; N],
    current: usize,
}

impl<const N: usize> Default for Scheduler<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Scheduler<N> {
    pub const fn new() -> Self {
        let mut slots = [Slot {
            state: State::Free,
            priority: 0,
        }; N];
        slots[IDLE].state = State::Running;
        Self {
            slots,
            current: IDLE,
        }
    }

    pub fn current(&self) -> usize {
        self.current
    }

    pub fn state(&self, id: usize) -> State {
        self.slots.get(id).map_or(State::Free, |slot| slot.state)
    }

    /// Threads other than the idle context that have not exited.
    pub fn live(&self) -> usize {
        self.slots[1..]
            .iter()
            .filter(|slot| slot.state != State::Free)
            .count()
    }

    /// Reserves a slot for a new ready thread. Priority 0 belongs to the idle context.
    pub fn spawn(&mut self, priority: u8) -> Option<usize> {
        if priority == 0 {
            return None;
        }
        let id = (1..N).find(|&id| self.slots[id].state == State::Free)?;
        self.slots[id] = Slot {
            state: State::Ready,
            priority,
        };
        Some(id)
    }

    /// Blocks the running thread until tick `until`. Ignored for the idle context.
    pub fn sleep(&mut self, until: u64) {
        if self.current != IDLE {
            self.slots[self.current].state = State::Sleeping(until);
        }
    }

    /// Blocks the running thread until it is woken. Ignored for the idle context.
    pub fn block(&mut self) {
        if self.current != IDLE {
            self.slots[self.current].state = State::Blocked;
        }
    }

    /// Makes a blocked thread ready. Other threads are left as they are.
    pub fn wake(&mut self, id: usize) {
        if let Some(slot) = self.slots.get_mut(id) {
            if slot.state == State::Blocked {
                slot.state = State::Ready;
            }
        }
    }

    /// Releases the running thread's slot. Ignored for the idle context.
    pub fn exit(&mut self) {
        if self.current != IDLE {
            self.slots[self.current].state = State::Free;
        }
    }

    /// Wakes due sleepers, then picks the highest-priority ready thread, starting
    /// after the current one so that equal priorities take turns.
    pub fn schedule(&mut self, now: u64) -> usize {
        for slot in &mut self.slots {
            if matches!(slot.state, State::Sleeping(until) if until <= now) {
                slot.state = State::Ready;
            }
        }
        if self.slots[self.current].state == State::Running {
            self.slots[self.current].state = State::Ready;
        }
        let mut best: Option<usize> = None;
        for offset in 1..=N {
            let id = (self.current + offset) % N;
            let slot = self.slots[id];
            if slot.state == State::Ready
                && best.is_none_or(|best| slot.priority > self.slots[best].priority)
            {
                best = Some(id);
            }
        }
        // The idle context is always ready or running, so `best` is always set.
        self.current = best.unwrap_or(IDLE);
        self.slots[self.current].state = State::Running;
        self.current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_runs_alone() {
        let mut scheduler = Scheduler::<4>::new();
        assert_eq!(scheduler.schedule(1), IDLE);
        scheduler.sleep(100);
        scheduler.exit();
        assert_eq!(scheduler.state(IDLE), State::Running);
    }

    #[test]
    fn equal_priorities_take_turns() {
        let mut scheduler = Scheduler::<4>::new();
        let ids = [(); 3].map(|()| scheduler.spawn(1).unwrap());
        let order: [usize; 6] = core::array::from_fn(|tick| scheduler.schedule(tick as u64));
        assert_eq!(order, [ids[0], ids[1], ids[2], ids[0], ids[1], ids[2]]);
    }

    #[test]
    fn higher_priority_runs_until_it_sleeps_and_wakes_on_time() {
        let mut scheduler = Scheduler::<4>::new();
        let low = scheduler.spawn(1).unwrap();
        let high = scheduler.spawn(2).unwrap();
        assert_eq!(scheduler.schedule(0), high);
        assert_eq!(scheduler.schedule(1), high);
        scheduler.sleep(5);
        assert_eq!(scheduler.schedule(1), low);
        assert_eq!(scheduler.schedule(4), low);
        assert_eq!(scheduler.state(high), State::Sleeping(5));
        assert_eq!(scheduler.schedule(5), high);
        assert_eq!(scheduler.state(low), State::Ready);
    }

    #[test]
    fn a_blocked_thread_waits_to_be_woken() {
        let mut scheduler = Scheduler::<3>::new();
        let id = scheduler.spawn(1).unwrap();
        assert_eq!(scheduler.schedule(0), id);
        scheduler.block();
        assert_eq!(scheduler.schedule(u64::MAX), IDLE);
        assert_eq!(scheduler.live(), 1);
        scheduler.wake(id);
        assert_eq!(scheduler.schedule(0), id);
    }

    #[test]
    fn exited_slots_are_reused_and_the_table_is_bounded() {
        let mut scheduler = Scheduler::<3>::new();
        assert_eq!(scheduler.spawn(0), None);
        let first = scheduler.spawn(1).unwrap();
        scheduler.spawn(1).unwrap();
        assert_eq!(scheduler.spawn(1), None);
        assert_eq!(scheduler.live(), 2);
        assert_eq!(scheduler.schedule(0), first);
        scheduler.exit();
        assert_ne!(scheduler.schedule(0), first);
        assert_eq!(scheduler.live(), 1);
        assert_eq!(scheduler.spawn(1), Some(first));
    }
}
